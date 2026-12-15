//! Std-only writers for the containers the stream demuxers read, plus the reference-vector loader.
//! Writers emit only the fields the demuxers consult, so tests state container facts directly.
//! Builds with a subset of the codec features use only some of them.
#![allow(dead_code)]

use std::collections::VecDeque;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;

use flight_video_codec::*;

pub(crate) struct MuxedPacket<'a> {
    pub(crate) data: &'a [u8],
    pub(crate) is_keyframe: bool,
    pub(crate) ticks: u64,
}

// Reference vectors: fetched on request into the gitignored fixture cache, verified by sha256
// before use. Nothing here is committed but the recipe and the hashes.
const VECTOR_SOURCES: &[(&str, &str)] = &[
    ("av1-1-b8-", "https://storage.googleapis.com/aom-test-data"),
    (
        "vp80-",
        "https://raw.githubusercontent.com/webmproject/vp8-test-vectors/master",
    ),
    (
        "vp9",
        "https://storage.googleapis.com/downloads.webmproject.org/test_data/libvpx",
    ),
];

const VECTOR_HASHES: &[(&str, &str)] = &[
    (
        "av1-1-b8-01-size-16x16.ivf",
        "8bb6d2c4bfdddca26815e4545c829c8d25ed11341a8d2858ada792e50e4f1ee9",
    ),
    (
        "av1-1-b8-01-size-16x16.ivf.md5",
        "895afaacb16aa4c5fab46fa66d344fdbb8c2f1befa5cce9e17919b601f89b59f",
    ),
    (
        "av1-1-b8-01-size-66x66.ivf",
        "5f9285cbc417b0457c806df9154a1898f0f9ca09066abfdfd828cb3b2ba0371b",
    ),
    (
        "av1-1-b8-01-size-66x66.ivf.md5",
        "c9e5553ef735c82723595ce9317d55e54e0a8c916902960e65a644090fbf5653",
    ),
    (
        "av1-1-b8-03-sizeup.mkv",
        "919bc6e93d1127a6bd98d413dd6c3a227bd2f4f6149ea32a2b455eec380b2b9f",
    ),
    (
        "av1-1-b8-03-sizeup.mkv.md5",
        "9f849b305c137d989512220d5701c49a67683736b19f620e76677a0d41c4016a",
    ),
    (
        "av1-1-b8-04-cdfupdate.ivf",
        "14a3dbf537b6bf15efc003182d9916d61438c93624a8bd26e6e3ae7eaf33ea82",
    ),
    (
        "av1-1-b8-04-cdfupdate.ivf.md5",
        "99779a54865629470f05e906a3a6b189b154ce6f5c2a4fb26b897811f15a788e",
    ),
    (
        "av1-1-b8-23-film_grain-50.ivf",
        "ba3edd82a58414f009e1c821b947ec8de4e0420f33803ca7bfea39af6aeea155",
    ),
    (
        "av1-1-b8-23-film_grain-50.ivf.md5",
        "8996cc98e68102e60620d28208246009601b2906f05e1d1cc0da74479c828ac9",
    ),
    (
        "vp80-00-comprehensive-001.ivf",
        "e01278ada71e61d4b6f7b7d6ec1ebf8317d12501400b0ceff639e02d3ce7ccb5",
    ),
    (
        "vp80-00-comprehensive-001.ivf.md5",
        "3507e013e1f5b0a2473cb226ef3c9993c583ace34052b356cc1a285e1adf2715",
    ),
    (
        "vp80-00-comprehensive-003.ivf",
        "d5123023dfa81c94b5c9cda86a183f0dd11e70c09344642ef0e8b7b06df5c80c",
    ),
    (
        "vp80-00-comprehensive-003.ivf.md5",
        "721dd7e64e2981374f01acfcd3afbc84a2f903e6fb2abe8fb4ca69abba81ed93",
    ),
    (
        "vp80-00-comprehensive-008.ivf",
        "553fb67d473c8b21c06d144fae05e647190dafa8fb54a790c9cf085bee74bac0",
    ),
    (
        "vp80-00-comprehensive-008.ivf.md5",
        "d61f460064d34f3a82a065fcd07f0632eb774b9375695481319b18a11d1ed3f9",
    ),
    (
        "vp80-00-comprehensive-016.ivf",
        "f1864da217b83dda5d31cf6bce15b0e1ec58138825f461c0d5aa2b66b2c53320",
    ),
    (
        "vp80-00-comprehensive-016.ivf.md5",
        "8e9cef6a30e477fac4e5a4c4e9dbfa9be1d98edaade5e3918a4e566f766f78ce",
    ),
    (
        "vp80-00-comprehensive-017.ivf",
        "1377f7be0851664f227d362b4aa09a05aff7320eda09cac75b4f1e8f573c1b53",
    ),
    (
        "vp80-00-comprehensive-017.ivf.md5",
        "1d4c07ea408f2949f923ee3a23ef1b8c8323cf4d47db9a0b87ee578a153e4ada",
    ),
    (
        "vp90-2-02-size-08x08.webm",
        "c21ae0a7f0eae0fce0879133e1d6bcd8be58bb4a06eb324571dd50d3f158115e",
    ),
    (
        "vp90-2-02-size-08x08.webm.md5",
        "f0c47947c2f5a0a3b455aeffef0ad1a3463e420bb1b9650d8408778d35806ce9",
    ),
    (
        "vp90-2-03-size-196x198.webm",
        "a48be9e125702c3aa00a4d65eb2c97bda47378c244a35d7ad3abb1f879fbec3d",
    ),
    (
        "vp90-2-03-size-196x198.webm.md5",
        "a719412d6063bf32182795901a1286cf0f27e40c01f0d00680656a506216ee3f",
    ),
    (
        "vp90-2-08-tile-4x4.webm",
        "89ce4c213d7f83f677e67a9e9906b61f1053949489b8343356034f0b9577e33e",
    ),
    (
        "vp90-2-08-tile-4x4.webm.md5",
        "7a24e9c0e883ea4fffe88cac475ec8547386b48022ae280a7a78e056aec01dba",
    ),
    (
        "vp90-2-16-intra-only.webm",
        "328abd0bbb630f76ed5e6a5ed94e8065f8dda53c8f5ad120fba515a03438512b",
    ),
    (
        "vp90-2-16-intra-only.webm.md5",
        "2e037d40bfd4b4eca40409be440e8deeaeb23e87eeb429bc0bc5825406a8cc3f",
    ),
    (
        "vp90-2-21-resize_inter_320x180_5_1-2.webm",
        "56de7662174fc1e07960ffec74e7e43a1ab77a86e382239ff62aa698568fee51",
    ),
    (
        "vp90-2-21-resize_inter_320x180_5_1-2.webm.md5",
        "ea204491ee6f70f9c73fdc71d6cf38da26817d3bb5a8d6b63708c98de106bef4",
    ),
    (
        "vp90-2-22-svc_1280x720_3.ivf",
        "41f2ac2086be31e4cf39bad75612ebfd5a3d5445b4328f064ec4f2996d286666",
    ),
    (
        "vp90-2-22-svc_1280x720_3.ivf.md5",
        "adade013ec6d91e80e1f296dc65e27f8966c384ee052939b43baffcfc6a0a30c",
    ),
    (
        "vp91-2-04-yuv444.webm",
        "00cfe11797b6b76e3217862d0a3bc7ef1244aa8481e635d8781160e84c6321a1",
    ),
    (
        "vp91-2-04-yuv444.webm.md5",
        "b5d93e845e93c33f54607910189ff8940b0278f4dc88f01b55d42901b62d3b0f",
    ),
    (
        "vp92-2-20-10bit-yuv420.webm",
        "c4b56b148d5039aa824fde3d4877dbd2604d0de7f77af96f4ba1ade537396a38",
    ),
    (
        "vp92-2-20-10bit-yuv420.webm.md5",
        "e177753ed4f53f3aef499a51f4ce022c80661887c61d8976645349918f7ce897",
    ),
];

/// Every frame payload of an IVF file with its tick, in file order.
pub(crate) fn read_ivf_packets(bytes: &[u8]) -> Vec<(u64, Vec<u8>)> {
    let header = usize::from(u16::from_le_bytes([bytes[6], bytes[7]]));
    let mut cursor = header;
    let mut packets = Vec::new();
    while cursor + 12 <= bytes.len() {
        let size = u32::from_le_bytes(bytes[cursor..cursor + 4].try_into().unwrap()) as usize;
        let ticks = u64::from_le_bytes(bytes[cursor + 4..cursor + 12].try_into().unwrap());
        cursor += 12;
        packets.push((ticks, bytes[cursor..cursor + size].to_vec()));
        cursor += size;
    }
    return packets;
}

/// The vector's bytes and the per-frame I420 md5 list beside it, or `None` (with the reason
/// printed) when it is not in the cache. `FLIGHT_VIDEO_VECTORS_FETCH=1` fetches a missing file
/// with curl; every file is checked against its recorded sha256 before it is used.
pub(crate) fn read_video_vector(name: &str) -> Option<(Vec<u8>, Vec<String>)> {
    let bytes = read_verified_vector_file(name)?;
    let md5 = read_verified_vector_file(&format!("{name}.md5"))?;
    let lines = String::from_utf8(md5)
        .expect("md5 list is text")
        .lines()
        .filter_map(|line| line.split_whitespace().next().map(str::to_string))
        .collect();
    return Some((bytes, lines));
}

fn read_verified_vector_file(name: &str) -> Option<Vec<u8>> {
    let expected = VECTOR_HASHES
        .iter()
        .find(|(file, _)| *file == name)
        .map(|(_, hash)| *hash)
        .unwrap_or_else(|| panic!("{name} has no recorded sha256"));
    let path = get_video_vector_directory().join(name);
    if !path.exists() && std::env::var_os("FLIGHT_VIDEO_VECTORS_FETCH").is_some() {
        let base = VECTOR_SOURCES
            .iter()
            .find(|(prefix, _)| name.starts_with(prefix))
            .map(|(_, base)| *base)
            .expect("a source for every vector");
        std::fs::create_dir_all(path.parent().unwrap()).expect("create the fixture cache");
        let status = Command::new("curl")
            .args(["-fsSL", "-o"])
            .arg(&path)
            .arg(format!("{base}/{name}"))
            .status();
        if !status.is_ok_and(|status| status.success()) {
            let _ = std::fs::remove_file(&path);
            eprintln!("skipping: could not fetch {name}");
            return None;
        }
    }
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!(
            "skipping: {} is absent; set FLIGHT_VIDEO_VECTORS_FETCH=1 to fetch it",
            path.display()
        );
        return None;
    };
    let actual = format_sha256(&compute_sha256(&bytes));
    assert_eq!(
        actual, expected,
        "{name} does not match its recorded sha256"
    );
    return Some(bytes);
}

/// `FLIGHT_VIDEO_VECTORS_DIR`, or the repository's gitignored `.cache/fixtures/video-vectors`.
fn get_video_vector_directory() -> PathBuf {
    if let Some(directory) = std::env::var_os("FLIGHT_VIDEO_VECTORS_DIR") {
        return PathBuf::from(directory);
    }
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.cache/fixtures/video-vectors");
}

pub(crate) fn write_ivf(
    fourcc: &[u8; 4],
    width: u16,
    height: u16,
    rate: u32,
    scale: u32,
    packets: &[MuxedPacket<'_>],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"DKIF");
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&32u16.to_le_bytes());
    bytes.extend_from_slice(fourcc);
    bytes.extend_from_slice(&width.to_le_bytes());
    bytes.extend_from_slice(&height.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&scale.to_le_bytes());
    bytes.extend_from_slice(&(packets.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    for packet in packets {
        bytes.extend_from_slice(&(packet.data.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&packet.ticks.to_le_bytes());
        bytes.extend_from_slice(packet.data);
    }
    return bytes;
}

/// A progressive MP4 with one video track: `timescale` ticks per second, one chunk, every
/// packet's `ticks` as its decode time and `composition_offsets` (when given) in `ctts`.
pub(crate) fn write_mp4(
    entry: &[u8; 4],
    width: u16,
    height: u16,
    timescale: u32,
    packets: &[MuxedPacket<'_>],
    composition_offsets: Option<&[i32]>,
) -> Vec<u8> {
    let ftyp = write_mp4_box(
        b"ftyp",
        &[b"isom".as_slice(), &0u32.to_be_bytes(), b"isom"].concat(),
    );
    let mut mdat_payload = Vec::new();
    for packet in packets {
        mdat_payload.extend_from_slice(packet.data);
    }
    let mdat = write_mp4_box(b"mdat", &mdat_payload);
    let build_moov = |chunk_offset: u32| {
        let mut visual = vec![0u8; 78];
        visual[7] = 1;
        visual[24..26].copy_from_slice(&width.to_be_bytes());
        visual[26..28].copy_from_slice(&height.to_be_bytes());
        let stsd = write_mp4_full_box(
            b"stsd",
            &[
                1u32.to_be_bytes().as_slice(),
                &write_mp4_box(entry, &visual),
            ]
            .concat(),
        );
        let mut stts = (packets.len() as u32).to_be_bytes().to_vec();
        // The last sample repeats the previous gap, or lasts one tick when it is alone.
        let mut delta = 1;
        for (index, packet) in packets.iter().enumerate() {
            if let Some(next) = packets.get(index + 1) {
                delta = next.ticks - packet.ticks;
            }
            stts.extend_from_slice(&1u32.to_be_bytes());
            stts.extend_from_slice(&(delta as u32).to_be_bytes());
        }
        let mut stsz = 0u32.to_be_bytes().to_vec();
        stsz.extend_from_slice(&(packets.len() as u32).to_be_bytes());
        for packet in packets {
            stsz.extend_from_slice(&(packet.data.len() as u32).to_be_bytes());
        }
        let stsc = [1u32, 1, packets.len() as u32, 1]
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>();
        let stco = [1u32, chunk_offset]
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>();
        let sync: Vec<u32> = packets
            .iter()
            .enumerate()
            .filter(|(_, packet)| packet.is_keyframe)
            .map(|(index, _)| index as u32 + 1)
            .collect();
        let mut stss = (sync.len() as u32).to_be_bytes().to_vec();
        for number in sync {
            stss.extend_from_slice(&number.to_be_bytes());
        }
        let mut tables = [
            stsd,
            write_mp4_full_box(b"stts", &stts),
            write_mp4_full_box(b"stsc", &stsc),
            write_mp4_full_box(b"stsz", &stsz),
            write_mp4_full_box(b"stco", &stco),
            write_mp4_full_box(b"stss", &stss),
        ]
        .concat();
        if let Some(offsets) = composition_offsets {
            let mut ctts = (offsets.len() as u32).to_be_bytes().to_vec();
            for offset in offsets {
                ctts.extend_from_slice(&1u32.to_be_bytes());
                ctts.extend_from_slice(&offset.to_be_bytes());
            }
            let mut full = vec![1, 0, 0, 0];
            full.extend_from_slice(&ctts);
            tables.extend_from_slice(&write_mp4_box(b"ctts", &full));
        }
        let mut mdhd = vec![0u8; 20];
        mdhd[8..12].copy_from_slice(&timescale.to_be_bytes());
        let mut hdlr = vec![0u8; 20];
        hdlr[4..8].copy_from_slice(b"vide");
        let minf = write_mp4_box(b"minf", &write_mp4_box(b"stbl", &tables));
        let mdia = write_mp4_box(
            b"mdia",
            &[
                write_mp4_full_box(b"mdhd", &mdhd),
                write_mp4_full_box(b"hdlr", &hdlr),
                minf,
            ]
            .concat(),
        );
        return write_mp4_box(b"moov", &write_mp4_box(b"trak", &mdia));
    };
    let moov_length = build_moov(0).len();
    let chunk_offset = (ftyp.len() + moov_length + 8) as u32;
    return [ftyp, build_moov(chunk_offset), mdat].concat();
}

#[cfg(feature = "ogg")]
/// An Ogg stream carrying VP8 in the OVP80 mapping at `frame_rate_num / frame_rate_den`.
pub(crate) fn write_ogg_vp8(
    width: u16,
    height: u16,
    frame_rate_num: u32,
    frame_rate_den: u32,
    packets: &[MuxedPacket<'_>],
) -> Vec<u8> {
    let mut header = b"OVP80\x01\x01\x00".to_vec();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[0, 0, 1, 0, 0, 1]);
    header.extend_from_slice(&frame_rate_num.to_be_bytes());
    header.extend_from_slice(&frame_rate_den.to_be_bytes());
    let mut writer = ogg::PacketWriter::new(Vec::new());
    let serial = 0x5650_3830;
    writer
        .write_packet(
            header.into_boxed_slice(),
            serial,
            ogg::PacketWriteEndInfo::EndPage,
            0,
        )
        .unwrap();
    writer
        .write_packet(
            b"OVP80\x02 ".to_vec().into_boxed_slice(),
            serial,
            ogg::PacketWriteEndInfo::EndPage,
            0,
        )
        .unwrap();
    for (index, packet) in packets.iter().enumerate() {
        let end = if index + 1 == packets.len() {
            ogg::PacketWriteEndInfo::EndStream
        } else {
            ogg::PacketWriteEndInfo::NormalPacket
        };
        writer
            .write_packet(
                packet.data.to_vec().into_boxed_slice(),
                serial,
                end,
                (index as u64 + 1) << 32,
            )
            .unwrap();
    }
    return writer.into_inner();
}

/// A WebM file with one video track at a 1 ms timestamp scale; every packet is a SimpleBlock in
/// one cluster at its `ticks` milliseconds.
pub(crate) fn write_webm(
    codec_id: &str,
    width: u16,
    height: u16,
    packets: &[MuxedPacket<'_>],
) -> Vec<u8> {
    let header = write_ebml_element(
        &[0x1a, 0x45, 0xdf, 0xa3],
        &[
            write_ebml_element(&[0x42, 0x82], b"webm"),
            write_ebml_element(&[0x42, 0x87], &[4]),
            write_ebml_element(&[0x42, 0x85], &[2]),
        ]
        .concat(),
    );
    let info = write_ebml_element(
        &[0x15, 0x49, 0xa9, 0x66],
        &[
            write_ebml_element(&[0x2a, 0xd7, 0xb1], &1_000_000u32.to_be_bytes()),
            write_ebml_element(&[0x4d, 0x80], b"flight"),
            write_ebml_element(&[0x57, 0x41], b"flight"),
        ]
        .concat(),
    );
    let video = write_ebml_element(
        &[0xe0],
        &[
            write_ebml_element(&[0xb0], &width.to_be_bytes()),
            write_ebml_element(&[0xba], &height.to_be_bytes()),
        ]
        .concat(),
    );
    let entry = write_ebml_element(
        &[0xae],
        &[
            write_ebml_element(&[0xd7], &[1]),
            write_ebml_element(&[0x73, 0xc5], &[1]),
            write_ebml_element(&[0x83], &[1]),
            write_ebml_element(&[0x86], codec_id.as_bytes()),
            video,
        ]
        .concat(),
    );
    let tracks = write_ebml_element(&[0x16, 0x54, 0xae, 0x6b], &entry);
    let mut cluster = write_ebml_element(&[0xe7], &[0]);
    for packet in packets {
        let mut block = vec![0x81];
        block.extend_from_slice(&(packet.ticks as i16).to_be_bytes());
        block.push(if packet.is_keyframe { 0x80 } else { 0 });
        block.extend_from_slice(packet.data);
        cluster.extend_from_slice(&write_ebml_element(&[0xa3], &block));
    }
    let segment = write_ebml_element(
        &[0x18, 0x53, 0x80, 0x67],
        &[
            info,
            tracks,
            write_ebml_element(&[0x1f, 0x43, 0xb6, 0x75], &cluster),
        ]
        .concat(),
    );
    return [header, segment].concat();
}

fn compute_sha256(bytes: &[u8]) -> [u8; 32] {
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut message = bytes.to_vec();
    message.push(0x80);
    while message.len() % 64 != 56 {
        message.push(0);
    }
    message.extend_from_slice(&((bytes.len() as u64) * 8).to_be_bytes());
    for block in message.chunks(64) {
        let mut words = [0u32; 64];
        for index in 0..16 {
            words[index] = u32::from_be_bytes(block[index * 4..index * 4 + 4].try_into().unwrap());
        }
        for index in 16..64 {
            let s0 = words[index - 15].rotate_right(7)
                ^ words[index - 15].rotate_right(18)
                ^ (words[index - 15] >> 3);
            let s1 = words[index - 2].rotate_right(17)
                ^ words[index - 2].rotate_right(19)
                ^ (words[index - 2] >> 10);
            words[index] = words[index - 16]
                .wrapping_add(s0)
                .wrapping_add(words[index - 7])
                .wrapping_add(s1);
        }
        let mut work = state;
        for index in 0..64 {
            let [a, b, c, d, e, f, g, h] = work;
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let choice = (e & f) ^ (!e & g);
            let first = h
                .wrapping_add(s1)
                .wrapping_add(choice)
                .wrapping_add(SHA256_ROUND_CONSTANTS[index])
                .wrapping_add(words[index]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let majority = (a & b) ^ (a & c) ^ (b & c);
            let second = s0.wrapping_add(majority);
            work = [
                first.wrapping_add(second),
                a,
                b,
                c,
                d.wrapping_add(first),
                e,
                f,
                g,
            ];
        }
        for (value, add) in state.iter_mut().zip(work) {
            *value = value.wrapping_add(add);
        }
    }
    let mut digest = [0u8; 32];
    for (index, value) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&value.to_be_bytes());
    }
    return digest;
}

fn format_sha256(digest: &[u8; 32]) -> String {
    return digest.iter().map(|byte| format!("{byte:02x}")).collect();
}

fn write_ebml_element(id: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = id.to_vec();
    bytes.push(0x01);
    bytes.extend_from_slice(&(payload.len() as u64).to_be_bytes()[1..]);
    bytes.extend_from_slice(payload);
    return bytes;
}

fn write_mp4_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
    return bytes;
}

fn write_mp4_full_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    return write_mp4_box(kind, &[[0u8; 4].as_slice(), payload].concat());
}

const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

// A pass-through codec for container tests: each packet becomes one 2x2 4:2:0 picture whose luma
// is the packet's first byte, carrying the packet's time.
pub(crate) struct EchoDecoder {
    pending: VecDeque<VideoPicture>,
}

impl VideoPacketDecoder for EchoDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return Ok(());
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return Ok(self.pending.pop_front());
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        let luma = packet.data[0];
        let marker = if packet.is_keyframe { 1 } else { 0 };
        self.pending.push_back(VideoPicture {
            chroma: VideoChromaSubsampling::Yuv420,
            color_matrix: VideoColorMatrix::Bt601,
            color_range: VideoColorRange::Limited,
            duration_us: packet.duration_us,
            height: 2,
            timestamp_us: packet.timestamp_us,
            u: Box::new([marker]),
            v: Box::new([128]),
            width: 2,
            y: Box::new([luma; 4]),
        });
        return Ok(());
    }
}

pub(crate) fn create_echo_registry(
    register: fn(&mut VideoCodecRegistry),
    codec: &str,
) -> VideoCodecRegistry {
    let mut registry = create_video_codec_registry();
    register(&mut registry);
    register_video_packet_decoder(
        &mut registry,
        codec,
        Arc::new(|_, _| {
            return Ok(Box::new(EchoDecoder {
                pending: VecDeque::new(),
            }) as Box<dyn VideoPacketDecoder>);
        }),
    );
    return registry;
}

// A registry holding exactly the demuxers and decoders a test names.
pub(crate) fn create_codec_registry(
    registers: &[fn(&mut VideoCodecRegistry)],
) -> VideoCodecRegistry {
    let mut registry = create_video_codec_registry();
    for register in registers {
        register(&mut registry);
    }
    return registry;
}

// `(timestamp, duration, luma, keyframe)` for every picture of a stream.
pub(crate) fn read_echo_timeline(
    registry: &VideoCodecRegistry,
    bytes: Vec<u8>,
    mime_type: &str,
) -> Vec<(i64, Option<u64>, u8, bool)> {
    let limits = create_video_stream_limits();
    let mut stream = open_video_stream(registry, bytes.into(), mime_type, &limits, None).unwrap();
    let mut timeline = Vec::new();
    while let Some(picture) = read_video_stream_picture(&mut stream, None).unwrap() {
        timeline.push((
            picture.timestamp_us,
            picture.duration_us,
            picture.y[0],
            picture.u[0] == 1,
        ));
    }
    return timeline;
}

pub(crate) fn read_picture_md5s(
    registry: &VideoCodecRegistry,
    bytes: Vec<u8>,
    mime_type: &str,
) -> Result<Vec<String>, VideoStreamFailure> {
    let limits = create_video_stream_limits();
    let mut stream = open_video_stream(registry, bytes.into(), mime_type, &limits, None)?;
    let mut md5s = Vec::new();
    while let Some(picture) = read_video_stream_picture(&mut stream, None)? {
        let mut context = md5::Context::new();
        context.consume(&picture.y);
        context.consume(&picture.u);
        context.consume(&picture.v);
        md5s.push(format!("{:x}", context.finalize()));
    }
    return Ok(md5s);
}

pub(crate) fn get_vector_mime_type(name: &str) -> &'static str {
    if name.ends_with(".ivf") {
        return "video/x-ivf";
    }
    if name.ends_with(".mkv") {
        return "video/x-matroska";
    }
    return "video/webm";
}

pub(crate) fn verify_vectors(registry: &VideoCodecRegistry, names: &[&str]) {
    for name in names {
        let Some((bytes, expected)) = read_video_vector(name) else {
            continue;
        };
        let actual = read_picture_md5s(registry, bytes, get_vector_mime_type(name))
            .unwrap_or_else(|failure| panic!("{name}: {failure:?}"));
        assert_eq!(actual.len(), expected.len(), "{name}: picture count");
        let first_mismatch = actual.iter().zip(&expected).position(|(a, e)| a != e);
        assert_eq!(first_mismatch, None, "{name}: first mismatched picture");
    }
}

pub(crate) fn mux_ivf_packets(packets: &[(u64, Vec<u8>)]) -> Vec<MuxedPacket<'_>> {
    return packets
        .iter()
        .enumerate()
        .map(|(index, (ticks, data))| MuxedPacket {
            data,
            is_keyframe: index == 0,
            ticks: *ticks,
        })
        .collect();
}
