use super::features::LEGACY_BUCKET_SOURCE;
use super::forward::{rebuild_l1_transposed, rebuild_l2_transposed};
#[cfg(target_arch = "x86_64")]
use super::simd::has_avx2;
use super::{
    FEATURES_PER_BUCKET, HIDDEN_SIZE, L1_SIZE, L2_IN, L2_SIZE, LEGACY_NET_BYTES, LEGACY_NUM_INPUT_BUCKETS, MULTILAYER_NET_BYTES,
    MULTILAYER_PP_NET_BYTES, MULTILAYER_V2_NET_BYTES, MultilayerHead, MultilayerNet, NUM_INPUT_BUCKETS, NUM_KING_BUCKETS, NUM_OUTPUT_BUCKETS,
    Network, QA, TOTAL_THREATS, ThreatWeights,
};
use crate::alloc::{HugeBox, HugeBuffer};

pub(super) static NETWORK_BYTES: &[u8] = include_bytes!("../../resources/ruthless.bin");

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NetFormat {
    Legacy,
    Multilayer,
    MultilayerPawnPairs,
    MultilayerV2,
}

pub fn detect_format(len: usize) -> Option<NetFormat> {
    if len == MULTILAYER_V2_NET_BYTES {
        Some(NetFormat::MultilayerV2)
    } else if len == MULTILAYER_PP_NET_BYTES {
        Some(NetFormat::MultilayerPawnPairs)
    } else if len == MULTILAYER_NET_BYTES {
        Some(NetFormat::Multilayer)
    } else if (LEGACY_NET_BYTES..MULTILAYER_NET_BYTES).contains(&len) {
        Some(NetFormat::Legacy)
    } else {
        None
    }
}

#[inline(always)]
fn read_row(src: &[u8], dst: &mut [i16; HIDDEN_SIZE]) {
    debug_assert!(src.len() >= HIDDEN_SIZE * 2);
    #[cfg(target_endian = "little")]
    unsafe {
        std::ptr::copy_nonoverlapping(src.as_ptr(), dst.as_mut_ptr() as *mut u8, HIDDEN_SIZE * 2);
    }
    #[cfg(not(target_endian = "little"))]
    for (d, chunk) in dst.iter_mut().zip(src.chunks_exact(2)) {
        *d = i16::from_le_bytes([chunk[0], chunk[1]]);
    }
}

pub(super) fn load_legacy_network(bytes: &[u8], net: &mut Network) {
    assert!(bytes.len() >= LEGACY_NET_BYTES, "embedded network is truncated");

    let mut offset = 0usize;
    for feature in 0..FEATURES_PER_BUCKET * LEGACY_NUM_INPUT_BUCKETS {
        let bucket = feature / FEATURES_PER_BUCKET;
        let rest = feature % FEATURES_PER_BUCKET;
        let src = &bytes[offset..offset + HIDDEN_SIZE * 2];
        for (new_bucket, &source) in LEGACY_BUCKET_SOURCE.iter().enumerate() {
            if source == bucket {
                read_row(src, &mut net.feature_weights[new_bucket * FEATURES_PER_BUCKET + rest].vals);
            }
        }
        offset += HIDDEN_SIZE * 2;
    }

    read_row(&bytes[offset..], &mut net.feature_bias.vals);
    offset += HIDDEN_SIZE * 2;

    for bucket in net.output_weights.iter_mut() {
        for half in 0..2 {
            let row = &mut bucket[half * HIDDEN_SIZE..(half + 1) * HIDDEN_SIZE];
            read_row(&bytes[offset..], row.try_into().unwrap());
            offset += HIDDEN_SIZE * 2;
        }
    }

    for (i, bias) in net.output_bias.iter_mut().enumerate() {
        *bias = i16::from_le_bytes([bytes[offset + i * 2], bytes[offset + i * 2 + 1]]);
    }
}

pub(super) fn allocate_network() -> &'static mut Network {
    let buffer = HugeBox::<Network>::zeroed();
    let ptr = buffer.leak();
    unsafe { &mut *ptr }
}

pub(super) fn init_network() -> &'static Network {
    let net = allocate_network();

    if !load_external_network(net) {
        match detect_format(NETWORK_BYTES.len()) {
            Some(NetFormat::Multilayer) => {
                load_multilayer_bytes(NETWORK_BYTES, net).expect("failed to load embedded multilayer network");
            }
            Some(NetFormat::MultilayerPawnPairs) => {
                load_multilayer_bytes_with_pairs(NETWORK_BYTES, net, true).expect("failed to load embedded multilayer pawn-pair network");
            }
            Some(NetFormat::MultilayerV2) => {
                load_multilayer_v2_bytes(NETWORK_BYTES, net).expect("failed to load embedded multilayer v2 network");
            }
            Some(NetFormat::Legacy) => {
                load_legacy_network(NETWORK_BYTES, net);
            }
            None => {
                panic!("Embedded network has unknown size: {} bytes", NETWORK_BYTES.len());
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    {
        if has_avx2() && net.multilayer.is_none() {
            let mut max_abs = 0i32;
            for bucket in &net.output_weights {
                for &w in bucket.iter() {
                    max_abs = max_abs.max((w as i32).abs());
                }
            }
            assert!(
                max_abs * i32::from(QA) <= i32::from(i16::MAX),
                "network output weights exceed the 16-bit SIMD range"
            );
        }
    }

    net
}

struct NetBytes<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> NetBytes<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn take(&mut self, len: usize) -> Result<&'a [u8], String> {
        let end = self.pos + len;
        let slice = self.data.get(self.pos..end).ok_or_else(|| format!("network truncated at byte {}", self.pos))?;
        self.pos = end;
        Ok(slice)
    }

    fn i32(&mut self) -> Result<i32, String> {
        let raw = self.take(4)?;
        Ok(i32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]))
    }

    fn i16_row(&mut self, dst: &mut [i16; HIDDEN_SIZE]) -> Result<(), String> {
        let raw = self.take(HIDDEN_SIZE * 2)?;
        read_row(raw, dst);
        Ok(())
    }
}

struct MultilayerSpec {
    input_buckets: usize,
    has_phase_buckets: bool,
    has_pawn_pairs: bool,
    l2_size: usize,
    expected_bytes: usize,
}

pub(super) fn load_multilayer_bytes(bytes: &[u8], net: &mut Network) -> Result<(), String> {
    load_multilayer_spec(
        bytes,
        net,
        MultilayerSpec {
            input_buckets: NUM_KING_BUCKETS,
            has_phase_buckets: false,
            has_pawn_pairs: false,
            l2_size: 16,
            expected_bytes: MULTILAYER_NET_BYTES,
        },
    )
}

fn load_multilayer_bytes_with_pairs(bytes: &[u8], net: &mut Network, has_pawn_pairs: bool) -> Result<(), String> {
    load_multilayer_spec(
        bytes,
        net,
        MultilayerSpec {
            input_buckets: NUM_KING_BUCKETS,
            has_phase_buckets: false,
            has_pawn_pairs,
            l2_size: 16,
            expected_bytes: if has_pawn_pairs { MULTILAYER_PP_NET_BYTES } else { MULTILAYER_NET_BYTES },
        },
    )
}

fn load_multilayer_v2_bytes(bytes: &[u8], net: &mut Network) -> Result<(), String> {
    load_multilayer_spec(
        bytes,
        net,
        MultilayerSpec {
            input_buckets: NUM_INPUT_BUCKETS,
            has_phase_buckets: true,
            has_pawn_pairs: true,
            l2_size: L2_SIZE,
            expected_bytes: MULTILAYER_V2_NET_BYTES,
        },
    )
}

fn load_multilayer_spec(bytes: &[u8], net: &mut Network, spec: MultilayerSpec) -> Result<(), String> {
    if bytes.len() != spec.expected_bytes {
        return Err(format!("expected {} bytes, got {}", spec.expected_bytes, bytes.len()));
    }

    let mut reader = NetBytes::new(bytes);
    let psq_features = FEATURES_PER_BUCKET * spec.input_buckets;
    for feature in 0..psq_features {
        reader.i16_row(&mut net.feature_weights[feature].vals)?;
    }

    let threat_rows = TOTAL_THREATS + if spec.has_pawn_pairs { crate::pawn_pairs::PAWN_PAIR_COUNT } else { 0 };
    let raw = reader.take(threat_rows * HIDDEN_SIZE)?;
    let signed = unsafe { std::slice::from_raw_parts(raw.as_ptr() as *const i8, raw.len()) };
    let mut rows = HugeBuffer::<i8>::zeroed(threat_rows * HIDDEN_SIZE);
    rows.copy_from_slice(signed);

    reader.i16_row(&mut net.feature_bias.vals)?;

    let mut head: Box<MultilayerHead> = Box::new(unsafe { std::mem::zeroed() });
    head.l2_size = spec.l2_size;

    for input in 0..HIDDEN_SIZE {
        for bucket in 0..NUM_OUTPUT_BUCKETS {
            let chunk = reader.take(L1_SIZE)?;
            for (output, &byte) in chunk.iter().enumerate() {
                head.l1_weights[bucket][output][input] = byte as i8;
            }
        }
    }
    rebuild_l1_transposed(&mut head);
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        for output in 0..L1_SIZE {
            head.l1_bias[bucket][output] = reader.i32()?;
        }
    }
    for input in 0..L2_IN {
        for bucket in 0..NUM_OUTPUT_BUCKETS {
            for output in 0..spec.l2_size {
                let value = reader.i32()?;
                if !(-128..=127).contains(&value) {
                    return Err(format!("l2 weight out of i8 range: {value}"));
                }
                head.l2_weights[bucket][output][input] = value as i16;
            }
        }
    }
    rebuild_l2_transposed(&mut head);
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        for output in 0..spec.l2_size {
            head.l2_bias[bucket][output] = reader.i32()?;
        }
    }
    for input in 0..spec.l2_size {
        for bucket in 0..NUM_OUTPUT_BUCKETS {
            head.l3_weights[bucket][input][0] = reader.i32()?;
        }
    }
    for bucket in 0..NUM_OUTPUT_BUCKETS {
        head.l3_bias[bucket][0] = reader.i32()?;
    }

    debug_assert_eq!(reader.pos, spec.expected_bytes);

    net.has_phase_buckets = spec.has_phase_buckets;
    net.multilayer = Some(Box::new(MultilayerNet {
        head: *head,
        threat_weights: Some(Box::new(ThreatWeights {
            rows,
            has_pawn_pairs: spec.has_pawn_pairs,
        })),
    }));
    Ok(())
}

fn external_net_path() -> Option<std::path::PathBuf> {
    if let Some(path) = std::env::var_os("RUTHLESS_NET") {
        return Some(path.into());
    }
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for name in ["ruthless.bin", "resources/ruthless.bin"] {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn load_external_network(net: &mut Network) -> bool {
    let Some(path) = external_net_path() else {
        return false;
    };

    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("info string cannot read network {}: {error}", path.display());
            return false;
        }
    };

    match detect_format(bytes.len()) {
        Some(NetFormat::Multilayer) => match load_multilayer_bytes(&bytes, net) {
            Ok(()) => {
                eprintln!("info string loaded multilayer network {} ({} MiB)", path.display(), bytes.len() / (1024 * 1024));
                true
            }
            Err(error) => {
                eprintln!("info string rejected network {}: {error}", path.display());
                false
            }
        },
        Some(NetFormat::MultilayerPawnPairs) => match load_multilayer_bytes_with_pairs(&bytes, net, true) {
            Ok(()) => {
                eprintln!("info string loaded multilayer pawn-pair network {} ({} MiB)", path.display(), bytes.len() / (1024 * 1024));
                true
            }
            Err(error) => {
                eprintln!("info string rejected network {}: {error}", path.display());
                false
            }
        },
        Some(NetFormat::MultilayerV2) => match load_multilayer_v2_bytes(&bytes, net) {
            Ok(()) => {
                eprintln!("info string loaded multilayer v2 network {} ({} MiB)", path.display(), bytes.len() / (1024 * 1024));
                true
            }
            Err(error) => {
                eprintln!("info string rejected network {}: {error}", path.display());
                false
            }
        },
        Some(NetFormat::Legacy) => {
            load_legacy_network(&bytes, net);
            true
        }
        None => {
            eprintln!("info string network {} has an unsupported size ({} bytes)", path.display(), bytes.len());
            false
        }
    }
}