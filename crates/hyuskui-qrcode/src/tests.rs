//! Reference values come from two independent sources: the tables in ISO/IEC 18004 (format and
//! version information, generator polynomials, the Annex I worked example), and symbols produced by
//! libqrencode 4.1.1 (`qrencode -t ASCII -m 0`), which shares no code with this crate.

use alloc::string::String;
use alloc::vec::Vec;

use super::*;

fn render(qr: &QrCode) -> String {
    let mut out = String::new();
    for y in 0..qr.size() {
        if y > 0 {
            out.push('\n');
        }
        for x in 0..qr.size() {
            out.push(if qr.module(x, y) { '#' } else { '.' });
        }
    }
    out
}

fn options(ecc: Ecc, version: u8) -> Options {
    Options {
        min_version: version,
        max_version: version,
        ..Options::new(ecc)
    }
}

/// Generator polynomials from ISO/IEC 18004 Annex A, as exponents of α, leading term excluded.
#[test]
fn reed_solomon_generators_match_annex_a() {
    let log = |value: u8| {
        let mut x: u8 = 1;
        (0..255).find(|_| {
            let hit = x == value;
            x = gf_mul(x, 2);
            hit
        })
    };
    let cases: [(usize, &[u8]); 3] = [
        (7, &[87, 229, 146, 149, 238, 102, 21]),
        (10, &[251, 67, 46, 61, 118, 70, 64, 94, 32, 45]),
        (13, &[74, 152, 176, 100, 86, 100, 106, 104, 130, 218, 206, 140, 78]),
    ];
    for (degree, exponents) in cases {
        let generator = rs_generator(degree);
        let got: Vec<u8> = generator.iter().map(|&c| log(c).unwrap()).collect();
        assert_eq!(got, exponents, "degree {degree}");
    }
}

/// ISO/IEC 18004 Annex I: "01234567" at 1-M.
#[test]
fn annex_i_codewords() {
    let data = data_codewords_for(b"01234567", Mode::Numeric, 1, Ecc::Medium);
    assert_eq!(
        data,
        [16, 32, 12, 86, 97, 128, 236, 17, 236, 17, 236, 17, 236, 17, 236, 17]
    );
    let ecc = rs_remainder(&data, &rs_generator(10));
    assert_eq!(ecc, [165, 36, 212, 193, 237, 54, 199, 135, 44, 85]);
}

#[test]
fn gf_multiplication() {
    assert_eq!(gf_mul(0, 0x53), 0);
    assert_eq!(gf_mul(1, 0x53), 0x53);
    assert_eq!(gf_mul(2, 0x80), 0x1D);
    // α^255 = 1.
    let mut x: u8 = 1;
    for _ in 0..255 {
        x = gf_mul(x, 2);
    }
    assert_eq!(x, 1);
}

/// Format information after masking with 101010000010010, from the spec's table C.1.
#[test]
fn format_bits_match_spec_table() {
    let table: [(Ecc, [u32; 8]); 4] = [
        (
            Ecc::Low,
            [
                0b111011111000100,
                0b111001011110011,
                0b111110110101010,
                0b111100010011101,
                0b110011000101111,
                0b110001100011000,
                0b110110001000001,
                0b110100101110110,
            ],
        ),
        (
            Ecc::Medium,
            [
                0b101010000010010,
                0b101000100100101,
                0b101111001111100,
                0b101101101001011,
                0b100010111111001,
                0b100000011001110,
                0b100111110010111,
                0b100101010100000,
            ],
        ),
        (
            Ecc::Quartile,
            [
                0b011010101011111,
                0b011000001101000,
                0b011111100110001,
                0b011101000000110,
                0b010010010110100,
                0b010000110000011,
                0b010111011011010,
                0b010101111101101,
            ],
        ),
        (
            Ecc::High,
            [
                0b001011010001001,
                0b001001110111110,
                0b001110011100111,
                0b001100111010000,
                0b000011101100010,
                0b000001001010101,
                0b000110100001100,
                0b000100000111011,
            ],
        ),
    ];
    for (ecc, row) in table {
        for (mask, &expected) in row.iter().enumerate() {
            assert_eq!(format_bits(ecc, Mask::new(mask as u8)), expected, "{ecc:?} mask {mask}");
        }
    }
}

/// Version information for versions 7–40, from the spec's table D.1.
#[test]
fn version_bits_match_spec_table() {
    let table: [u32; 34] = [
        0x07C94, 0x085BC, 0x09A99, 0x0A4D3, 0x0BBF6, 0x0C762, 0x0D847, 0x0E60D, 0x0F928, 0x10B78, 0x1145D, 0x12A17,
        0x13532, 0x149A6, 0x15683, 0x168C9, 0x177EC, 0x18EC4, 0x191E1, 0x1AFAB, 0x1B08E, 0x1CC1A, 0x1D33F, 0x1ED75,
        0x1F250, 0x209D5, 0x216F0, 0x228BA, 0x2379F, 0x24B0B, 0x2542E, 0x26A64, 0x27541, 0x28C69,
    ];
    for (i, &expected) in table.iter().enumerate() {
        let version = i as u8 + 7;
        assert_eq!(version_bits(version), expected, "version {version}");
    }
}

/// Alignment pattern centers from the spec's table E.1, spot-checked.
#[test]
fn alignment_positions_match_spec_table() {
    let cases: [(u8, &[usize]); 7] = [
        (1, &[]),
        (2, &[6, 18]),
        (7, &[6, 22, 38]),
        (15, &[6, 26, 48, 70]),
        (32, &[6, 34, 60, 86, 112, 138]),
        (36, &[6, 24, 50, 76, 102, 128, 154]),
        (40, &[6, 30, 58, 86, 114, 142, 170]),
    ];
    for (version, expected) in cases {
        assert_eq!(alignment_positions(version), expected, "version {version}");
    }
}

/// Every version's codeword total matches the spec's table 1: data + ECC = raw modules / 8.
#[test]
fn codeword_totals() {
    let totals: [usize; 40] = [
        26, 44, 70, 100, 134, 172, 196, 242, 292, 346, 404, 466, 532, 581, 655, 733, 815, 901, 991, 1085, 1156, 1258,
        1364, 1474, 1588, 1706, 1828, 1921, 2051, 2185, 2323, 2465, 2611, 2761, 2876, 3034, 3196, 3362, 3532, 3706,
    ];
    for (i, &total) in totals.iter().enumerate() {
        let version = i as u8 + 1;
        assert_eq!(raw_data_modules(version) / 8, total, "version {version}");
        for ecc in Ecc::ALL {
            let v = version as usize;
            let ecc_total = ECC_PER_BLOCK[ecc.index()][v] as usize * NUM_BLOCKS[ecc.index()][v] as usize;
            assert_eq!(data_codewords(version, ecc) + ecc_total, total);
        }
    }
}

/// Characters per version, level and mode, as `[numeric, alphanumeric, byte]` each `[L, M, Q, H]`.
/// Measured with libqrencode at each fixed version; they agree with the spec's table 7.
const CAPACITY: [[[usize; 4]; 3]; 40] = [
    [[41, 34, 27, 17], [25, 20, 16, 10], [17, 14, 11, 7]],         // 1
    [[77, 63, 48, 34], [47, 38, 29, 20], [32, 26, 20, 14]],        // 2
    [[127, 101, 77, 58], [77, 61, 47, 35], [53, 42, 32, 24]],      // 3
    [[187, 149, 111, 82], [114, 90, 67, 50], [78, 62, 46, 34]],    // 4
    [[255, 202, 144, 106], [154, 122, 87, 64], [106, 84, 60, 44]], // 5
    [[322, 255, 178, 139], [195, 154, 108, 84], [134, 106, 74, 58]], // 6
    [[370, 293, 207, 154], [224, 178, 125, 93], [154, 122, 86, 64]], // 7
    [[461, 365, 259, 202], [279, 221, 157, 122], [192, 152, 108, 84]], // 8
    [[552, 432, 312, 235], [335, 262, 189, 143], [230, 180, 130, 98]], // 9
    [[652, 513, 364, 288], [395, 311, 221, 174], [271, 213, 151, 119]], // 10
    [[772, 604, 427, 331], [468, 366, 259, 200], [321, 251, 177, 137]], // 11
    [[883, 691, 489, 374], [535, 419, 296, 227], [367, 287, 203, 155]], // 12
    [[1022, 796, 580, 427], [619, 483, 352, 259], [425, 331, 241, 177]], // 13
    [[1101, 871, 621, 468], [667, 528, 376, 283], [458, 362, 258, 194]], // 14
    [[1250, 991, 703, 530], [758, 600, 426, 321], [520, 412, 292, 220]], // 15
    [[1408, 1082, 775, 602], [854, 656, 470, 365], [586, 450, 322, 250]], // 16
    [[1548, 1212, 876, 674], [938, 734, 531, 408], [644, 504, 364, 280]], // 17
    [[1725, 1346, 948, 746], [1046, 816, 574, 452], [718, 560, 394, 310]], // 18
    [[1903, 1500, 1063, 813], [1153, 909, 644, 493], [792, 624, 442, 338]], // 19
    [[2061, 1600, 1159, 919], [1249, 970, 702, 557], [858, 666, 482, 382]], // 20
    [[2232, 1708, 1224, 969], [1352, 1035, 742, 587], [929, 711, 509, 403]], // 21
    [[2409, 1872, 1358, 1056], [1460, 1134, 823, 640], [1003, 779, 565, 439]], // 22
    [[2620, 2059, 1468, 1108], [1588, 1248, 890, 672], [1091, 857, 611, 461]], // 23
    [[2812, 2188, 1588, 1228], [1704, 1326, 963, 744], [1171, 911, 661, 511]], // 24
    [[3057, 2395, 1718, 1286], [1853, 1451, 1041, 779], [1273, 997, 715, 535]], // 25
    [
        [3283, 2544, 1804, 1425],
        [1990, 1542, 1094, 864],
        [1367, 1059, 751, 593],
    ], // 26
    [
        [3517, 2701, 1933, 1501],
        [2132, 1637, 1172, 910],
        [1465, 1125, 805, 625],
    ], // 27
    [
        [3669, 2857, 2085, 1581],
        [2223, 1732, 1263, 958],
        [1528, 1190, 868, 658],
    ], // 28
    [
        [3909, 3035, 2181, 1677],
        [2369, 1839, 1322, 1016],
        [1628, 1264, 908, 698],
    ], // 29
    [
        [4158, 3289, 2358, 1782],
        [2520, 1994, 1429, 1080],
        [1732, 1370, 982, 742],
    ], // 30
    [
        [4417, 3486, 2473, 1897],
        [2677, 2113, 1499, 1150],
        [1840, 1452, 1030, 790],
    ], // 31
    [
        [4686, 3693, 2670, 2022],
        [2840, 2238, 1618, 1226],
        [1952, 1538, 1112, 842],
    ], // 32
    [
        [4965, 3909, 2805, 2157],
        [3009, 2369, 1700, 1307],
        [2068, 1628, 1168, 898],
    ], // 33
    [
        [5253, 4134, 2949, 2301],
        [3183, 2506, 1787, 1394],
        [2188, 1722, 1228, 958],
    ], // 34
    [
        [5529, 4343, 3081, 2361],
        [3351, 2632, 1867, 1431],
        [2303, 1809, 1283, 983],
    ], // 35
    [
        [5836, 4588, 3244, 2524],
        [3537, 2780, 1966, 1530],
        [2431, 1911, 1351, 1051],
    ], // 36
    [
        [6153, 4775, 3417, 2625],
        [3729, 2894, 2071, 1591],
        [2563, 1989, 1423, 1093],
    ], // 37
    [
        [6479, 5039, 3599, 2735],
        [3927, 3054, 2181, 1658],
        [2699, 2099, 1499, 1139],
    ], // 38
    [
        [6743, 5313, 3791, 2927],
        [4087, 3220, 2298, 1774],
        [2809, 2213, 1579, 1219],
    ], // 39
    [
        [7089, 5596, 3993, 3057],
        [4296, 3391, 2420, 1852],
        [2953, 2331, 1663, 1273],
    ], // 40
];

#[test]
fn capacity_limits_per_version_level_and_mode() {
    let fill = *b"1Aa";
    let modes = [Mode::Numeric, Mode::Alphanumeric, Mode::Byte];
    for (i, row) in CAPACITY.iter().enumerate() {
        let version = i as u8 + 1;
        for (m, limits) in row.iter().enumerate() {
            for (ecc, &limit) in Ecc::ALL.into_iter().zip(limits) {
                let data = alloc::vec![fill[m]; limit + 1];
                let fits = QrCode::encode_with(&data[..limit], options(ecc, version))
                    .unwrap_or_else(|_| panic!("{limit} chars should fit {version}-{ecc:?} {:?}", modes[m]));
                assert_eq!((fits.version(), fits.mode()), (version, modes[m]));
                assert_eq!(
                    QrCode::encode_with(&data, options(ecc, version)),
                    Err(DataTooLong),
                    "{} chars should not fit {version}-{ecc:?} {:?}",
                    limit + 1,
                    modes[m]
                );
            }
        }
    }
}

#[test]
fn too_long_for_version_40() {
    assert_eq!(QrCode::encode(&[0u8; 2954], Ecc::Low), Err(DataTooLong));
    assert_eq!(QrCode::encode(&[0u8; 2953], Ecc::Low).map(|q| q.version()), Ok(40));
}

#[test]
fn picks_densest_mode_and_smallest_version() {
    assert_eq!(Mode::for_data(b"0123"), Mode::Numeric);
    assert_eq!(Mode::for_data(b"BITCOIN:BC1Q"), Mode::Alphanumeric);
    assert_eq!(Mode::for_data(b"bitcoin:bc1q"), Mode::Byte);
    assert_eq!(Mode::for_data(b""), Mode::Numeric);
    let qr = QrCode::encode_text("", Ecc::High).unwrap();
    assert_eq!(qr.version(), 1);
    // 25 alphanumeric characters fill 1-L exactly; 26 need version 2.
    assert_eq!(QrCode::encode(&[b'A'; 25], Ecc::Low).unwrap().version(), 1);
    assert_eq!(QrCode::encode(&[b'A'; 26], Ecc::Low).unwrap().version(), 2);
}

#[test]
fn boost_ecc_only_within_the_same_version() {
    // 10 alphanumeric characters fit 1-H, so a boosted 1-L becomes 1-H.
    let boosted = Options {
        boost_ecc: true,
        ..Options::new(Ecc::Low)
    };
    let qr = QrCode::encode_with(b"HELLO1234Z", boosted).unwrap();
    assert_eq!((qr.version(), qr.ecc()), (1, Ecc::High));
    // 20 fit 1-M but not 1-Q.
    let qr = QrCode::encode_with(&[b'A'; 20], boosted).unwrap();
    assert_eq!((qr.version(), qr.ecc()), (1, Ecc::Medium));
    // Off by default.
    assert_eq!(QrCode::encode(b"HELLO1234Z", Ecc::Low).unwrap().ecc(), Ecc::Low);
}

/// Whole symbols from libqrencode 4.1.1, compared module for module with the same version, level
/// and mask. The cases cover numeric, alphanumeric and byte mode, one and several blocks, blocks of
/// unequal length (5-Q, 8-H) and version information (8-H).
const GOLDEN: &[(&str, u8, Ecc, Mask, &str)] = &[
    // qrencode 4.1.1: -t ASCII -m 0 -v 1 -l M '01234567' size 21
    (
        "01234567",
        1,
        Ecc::Medium,
        Mask::new(2),
        "\
#######..#.##.#######\n\
#.....#..####.#.....#\n\
#.###.#.#.....#.###.#\n\
#.###.#.##....#.###.#\n\
#.###.#.#.###.#.###.#\n\
#.....#.#...#.#.....#\n\
#######.#.#.#.#######\n\
........#..##........\n\
#.#####..#..#.#####..\n\
...#.#.##.#.#..#.##..\n\
..#...##.#.#.#..#####\n\
....#....#.....####..\n\
...######..#.#..#....\n\
........#.#####..##..\n\
#######..##.#.##.....\n\
#.....#.#.#####...#.#\n\
#.###.#.#...#..#.##..\n\
#.###.#.##..#..#.....\n\
#.###.#.#.##.#..#.#..\n\
#.....#........##.##.\n\
#######.####.#..#.#..",
    ),
    // qrencode 4.1.1: -t ASCII -m 0 -v 1 -l Q 'HELLO WORLD' size 21
    (
        "HELLO WORLD",
        1,
        Ecc::Quartile,
        Mask::new(0),
        "\
#######.##....#######\n\
#.....#.#..#..#.....#\n\
#.###.#.#..##.#.###.#\n\
#.###.#.#.....#.###.#\n\
#.###.#.#.#...#.###.#\n\
#.....#...#...#.....#\n\
#######.#.#.#.#######\n\
........#............\n\
.##.#.##....#.#.#####\n\
.#......####....#...#\n\
..##.###.##...#.##...\n\
.##.##.#..##.#.#.###.\n\
#...#.#.#.###.###.#.#\n\
........##.#..#...#.#\n\
#######.#.#....#.##..\n\
#.....#..#.##.##.#...\n\
#.###.#.#.#...#######\n\
#.###.#..#.#.#.#...#.\n\
#.###.#.#..#.###.#..#\n\
#.....#.#.####...#.##\n\
#######....#.###....#",
    ),
    // qrencode 4.1.1: -t ASCII -m 0 -v 1 -l M -8 'ethereum:0x0000000000000000000000000000000000000000@8453' size 33
    (
        "ethereum:0x0000000000000000000000000000000000000000@8453",
        1,
        Ecc::Medium,
        Mask::new(0),
        "\
#######..##.##.###.##..##.#######\n\
#.....#.#.#.#.##.#.#.#.#..#.....#\n\
#.###.#...#..##.#.#.#.#.#.#.###.#\n\
#.###.#..#.#.####..##..##.#.###.#\n\
#.###.#.#.##..#.#..##..##.#.###.#\n\
#.....#...#..#.###.#.#.#..#.....#\n\
#######.#.#.#.#.#.#.#.#.#.#######\n\
..........####.#.#.#.#.#.........\n\
#.#.#.#..##..##..##..##.....#..#.\n\
.......#.#.####..##..##..##.....#\n\
##.##.####.#..#.#...#.#.#.###.#.#\n\
.###...#########.#.#.#.#.#.....#.\n\
...#..##...##.#.###.###...##....#\n\
##.###.####...#########...##.#..#\n\
.#..####.#.##.###.#.#.#.##..#.###\n\
.#.#.#....##..#.##.#.#.#...#.#...\n\
....####..#..###.##..##...##.#.##\n\
#...#...#.#.##...##..##...#..##.#\n\
#.#...#.####....#...#.#.#.###.#.#\n\
..#......#####.#.###.#.#.#.....#.\n\
..#####.#...##...##..###..##....#\n\
.###....####...#.##..##...##.#.##\n\
#.#.#.##.##.##....#.#.#.#...#.###\n\
.##.##....###.##.#.#.#.#.###.#.#.\n\
#...#.###.###....##..##.######...\n\
........##..###..##..##.#...#...#\n\
#######......#..###.#.###.#.###.#\n\
#.....#..#.#.#.#.###.#..#...#..#.\n\
#.###.#.#.###.#.#.#..##.######..#\n\
#.###.#....#######...###.#.###..#\n\
#.###.#.#...#.###.#.#.#.##.##.#.#\n\
#.....#....#.##.##.#.#..##.###.#.\n\
#######.#..##.##.##..##.#.#.##.##",
    ),
    // qrencode 4.1.1: -t ASCII -m 0 -v 5 -l Q -8 'https://ui.hyuskui.com/docs/components/qr-code?ref=0123456789' size 41
    (
        "https://ui.hyuskui.com/docs/components/qr-code?ref=0123456789",
        5,
        Ecc::Quartile,
        Mask::new(7),
        "\
#######.#..##.....##....##.##..##.#######\n\
#.....#....##...###...#.####.#..#.#.....#\n\
#.###.#.#.##.#....#.#.####...#..#.#.###.#\n\
#.###.#.#..#.#.#######...##..#.#..#.###.#\n\
#.###.#...#...##...###..#####...#.#.###.#\n\
#.....#.##.###.###..##.###.#..##..#.....#\n\
#######.#.#.#.#.#.#.#.#.#.#.#.#.#.#######\n\
........##.#.###.##.##..#.######.........\n\
.#.#.####.#..##...##..#..##.....####.##.#\n\
.#.##..#..#..####.###...#.#.#...###..##.#\n\
#.#...#.###...####.#..#.#...##.#..#####..\n\
.#..#..#.#...###..#..#...#.#..#....##.#..\n\
#..######.##...#.....##.##.#.#.##.#..#.##\n\
###.##.##.##.###.#.#...##..##...###....#.\n\
...##.##..#.##..######..#......#..#..##.#\n\
..#..#.#.##...##..#...#.##.#.##.#.#.#...#\n\
##...###.#.#.##..##..#.#..#.##..#..#.#...\n\
###..#....##.##..#..##.#.#...##...##...##\n\
.#.##.##.....#..####......#.##..###.##.##\n\
.#####...#.####..###.##...#.....####.#.#.\n\
..#...####........##...#.....#..###..###.\n\
...###..###..#####..#...###.#...####...##\n\
#.#.######.......##...#.#.#.#.##....##.#.\n\
.##..#.......#.#.#####.###.##.#.#.#.###..\n\
.#....####.....###.##..###.#.##.###..#.#.\n\
..###...##.##..#....#...##...#.#.#.#.#...\n\
##..#.#####..#..##..#.##.##.#.#.##.#....#\n\
#.####.###.#.....####.####.#.##.####...#.\n\
#.#.###.....#.###..####....#.#...##....#.\n\
..##.#...##.##....#.#....####..###......#\n\
#.##.##.###.#.....####....#####....###.##\n\
...#...##.#.....#......#..#..#...#..##.##\n\
#.#.#.##.####.#...#...##.#.##...#####.###\n\
........#.####.......##...#.##.##...##.##\n\
#######.###.#....#...#..#...#.#.#.#.#.#..\n\
#.....#.###.#...####.#.#..###.#.#...#.#..\n\
#.###.#...####.###...##.#...#.#.######...\n\
#.###.#.###.##.##.##..#.##....#####.##...\n\
#.###.#..#..###.#...####.#.....##...###.#\n\
#.....#.##.##..#...#.#.####.##.##.##.#.#.\n\
#######..#...###.#.........#.#..#####..#.",
    ),
    // qrencode 4.1.1: -t ASCII -m 0 -v 1 -l H 'BITCOIN:BC1QXY2KGDYGJRSQTZQ2N0YRF2493P83KKFJHX0WLH' size 33
    (
        "BITCOIN:BC1QXY2KGDYGJRSQTZQ2N0YRF2493P83KKFJHX0WLH",
        1,
        Ecc::High,
        Mask::new(0),
        "\
#######.##...####.#..#.#..#######\n\
#.....#..####.####.####.#.#.....#\n\
#.###.#..####..#.###.##.#.#.###.#\n\
#.###.#.#...#.#.#..##...#.#.###.#\n\
#.###.#...#.####.##.#.#.#.#.###.#\n\
#.....#....#.......#.#.#..#.....#\n\
#######.#.#.#.#.#.#.#.#.#.#######\n\
.........##....#.##..###.........\n\
..#.###.#.#######.##.#.#.#...#..#\n\
.#.#.#.....#.####..#.####..#..#.#\n\
..###.#..###..#.####..#.##.#..#..\n\
.###...###...........#.....####.#\n\
##....#..#...#..#...####.#.######\n\
#..##..####.####.#.##.###....####\n\
.########..#...#.#########..##..#\n\
..##....###..#.#.....####.###....\n\
##...##...###.#....##.#...#..##..\n\
..#.##.#..#.##.######....#.#.#.#.\n\
#.#..#####.#..##..#.#.##.##.#.#.#\n\
..#.##..#.#..###.#.###.#.###.#.#.\n\
########..#....##..####..#...##..\n\
.#.#....#..#.##...##..#.##.#..#.#\n\
#.###.###......#####.##.#.##..#.#\n\
.#.#.#..#..#####.#.#.#.####..#...\n\
#...#.#.##.....#.....#########.##\n\
........#..####.#####..##...##..#\n\
#######...#...#...#.#..##.#.#..#.\n\
#.....#.##.###..#..###.##...####.\n\
#.###.#.#..###.##...###########..\n\
#.###.#....#...#.#.#.#.#####.##..\n\
#.###.#.##.####.#####......###..#\n\
#.....#......####.#..##...#######\n\
#######...#.#.#..#..#...#.#..##.#",
    ),
    // qrencode 4.1.1: -t ASCII -m 0 -v 8 -l H -8 'hyuskui-qrcode golden test with version information: 0123456789 abcdefghij ABCDEFGHIJ!!' size 53
    (
        "hyuskui-qrcode golden test with version information: 0123456789 abcdefghij ABCDEFGHIJ!!",
        8,
        Ecc::High,
        Mask::new(1),
        "\
#######..###........##.##..#...#.#....###.#...#######\n\
#.....#.#.#.###.#..#...##.#.####.##.###..###..#.....#\n\
#.###.#.##..##.#.#.#.##.###....#..###..#.#.#..#.###.#\n\
#.###.#.#.#....#.#....#..####..##.######.##.#.#.###.#\n\
#.###.#.#..##..###.##.#.########...#..#.#.#...#.###.#\n\
#.....#.##..###.#....#..#...####..######..#...#.....#\n\
#######.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#.#######\n\
..........#.#....#.###.##...#..###..#..##.###........\n\
..#..#####...###..##.##.########...###..#.#..#.#####.\n\
.#..#....#.###..#########.#.#...#...#..#.#.#.#.#...##\n\
.#.####...#.##.####.###.##..##.#####.........####...#\n\
.###....#..#.###.###...##..#.##.....##....#.#...##.#.\n\
.#....#.####..##.#.#...#..####.#.##.#.#...#.#.####..#\n\
.##.##..##..#.####.###.##....#.##.#..#..##.....#.#..#\n\
.######..###.#.#.##.##.#..#.#.#.####.#...#..#.##.##.#\n\
.....#.#.##..#....##..#..#.##.....####.......#..##.##\n\
#.#...##....####.#####...#.##..#..###...#####.#.##...\n\
....##....#.#..#.#..##..###.#####.##.#..#..#.#.###..#\n\
##.#.######.......#..#.#.....#.###..###.#...........#\n\
##.##...#...##...#.....#.###...##.##....#.......#..##\n\
##.####....###.#...#######.#..#.##.##.#.##.#.##.#...#\n\
###..#.#.##.##.##..##.#.####.###...#.....#.#.#.##.#.#\n\
#.##..##.#..#.#.##.#.#..##.#..#....##.#.##..##...#.##\n\
..###....###.##.....######.##.#..#.....###......#..#.\n\
.#..######..#..#.###..#.#####...###.#.############.##\n\
###.#...#...#.#.####..#.#...###.####.#.#.#.##...#...#\n\
...##.#.#.#...##..###.#.#.#.#....###...######.#.#.#.#\n\
#...#...#..###..#..####.#...#.###...###.###.#...#..#.\n\
###.#####...#...##....#######.#.#.#.##..##.#########.\n\
#....#.#.#.#.#....#..#.#####.#..#..##...####......###\n\
..##..##...###..#.##.#..#####...##..##..###.#.#######\n\
....#...#..#.#.##.#..###.###..#..#####..##.#####.#..#\n\
#####.#.....######..#.#.#........#.###.##.###..#....#\n\
.....#.#...##.#..#.........#..#.#....#...#....#..#.##\n\
.##...###..##....#.##....##.###.##..##.#.#.####.###.#\n\
..#.#..##.#####..###.##.##...#.#.##.#...#####.##.#.#.\n\
########.#..###.#.#.....##.##...##..##..####.....#.##\n\
#.#..#....###......##.#.###.#.#...##.#...#.##.##...##\n\
#.##.##.#...###.....##.#.#..#####....#..##.####.#...#\n\
####.#..#...#.#.###...#####..#..##.##...##.####.##..#\n\
.#..#.#...##.#.#.######..##....#..#.#..#####.####..##\n\
#.##...#.#.#.....#..#.##..........##...#.#.##..##.#.#\n\
##.#####.##..#....#...#.#.##..#.#...#..#.#.##.##..#.#\n\
.##....#..#####.##.#.#...##.##.#...###.#.####.####...\n\
...#..#....####...##.#########..#...##.###.#######..#\n\
........##...##.#.#.#...#...###..#...#.#.#.##...#.#.#\n\
#######.##.....#.#.##..##.#.#...######.###..#.#.#.#.#\n\
#.....#.#..##.#..##.##..#...###..#..#.#.....#...##.##\n\
#.###.#..#..##.#..#.##########..#.#.###.##########.##\n\
#.###.#..#.####..###..#.#.#.##...##.##.#..........##.\n\
#.###.#.##....#...##..#####.#...#######.#....#..###.#\n\
#.....#..###.#...#####.#.####....##..##.#...##.......\n\
#######....##...#.##..##.##.#.....#..#..#....####...#",
    ),
];

#[test]
fn golden_symbols_match_libqrencode() {
    for &(data, min_version, ecc, mask, expected) in GOLDEN {
        let options = Options {
            min_version,
            mask: Some(mask),
            ..Options::new(ecc)
        };
        let qr = QrCode::encode_with(data.as_bytes(), options).unwrap();
        assert_eq!(render(&qr), expected, "{data:?}");
    }
}

fn penalty_of(qr: &QrCode) -> u32 {
    let size = qr.size();
    Grid {
        size,
        modules: qr.modules.clone(),
        function: alloc::vec![false; size * size],
    }
    .penalty()
}

/// Automatic masking picks the lowest penalty of the eight. libqrencode picks a different mask
/// for half of the golden cases, so this checks our own scoring only; any mask is valid to
/// a scanner, which reads it from the format information.
#[test]
fn automatic_mask_has_lowest_penalty() {
    for &(data, min_version, ecc, _, _) in GOLDEN {
        let options = Options {
            min_version,
            ..Options::new(ecc)
        };
        let chosen = QrCode::encode_with(data.as_bytes(), options).unwrap();
        let best = penalty_of(&chosen);
        for pattern in 0..8 {
            let forced = QrCode::encode_with(
                data.as_bytes(),
                Options {
                    mask: Some(Mask::new(pattern)),
                    ..options
                },
            )
            .unwrap();
            assert!(
                penalty_of(&forced) >= best,
                "{data:?}: mask {pattern} scores lower than {:?}",
                chosen.mask()
            );
        }
    }
}

/// Reads the symbol back the way a scanner starts: both format copies decode to the level and
/// mask, timing patterns alternate, and every non-function module was written exactly once.
#[test]
fn structure_is_self_consistent() {
    for version in [1u8, 2, 6, 7, 14, 21, 27, 40] {
        for ecc in Ecc::ALL {
            let len = (data_codewords(version, ecc) - 3).min(100);
            let data: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
            let qr = QrCode::encode_with(
                &data,
                Options {
                    min_version: version,
                    ..Options::new(ecc)
                },
            )
            .unwrap();
            assert_eq!(qr.version(), version);
            let size = qr.size();
            assert_eq!(size, 17 + 4 * version as usize);

            let expected = format_bits(ecc, qr.mask());
            let mut first = 0;
            let mut second = 0;
            let first_pos = (0..6)
                .map(|i| (8, i))
                .chain([(8, 7), (8, 8), (7, 8)])
                .chain((9..15).map(|i| (14 - i, 8)));
            for (i, (x, y)) in first_pos.enumerate() {
                first |= u32::from(qr.module(x, y)) << i;
            }
            let second_pos = (0..8)
                .map(|i| (size - 1 - i, 8))
                .chain((8..15).map(|i| (8, size - 15 + i)));
            for (i, (x, y)) in second_pos.enumerate() {
                second |= u32::from(qr.module(x, y)) << i;
            }
            assert_eq!((first, second), (expected, expected));
            assert!(qr.module(8, size - 8), "dark module");

            for i in 8..size - 8 {
                assert_eq!(qr.module(i, 6), i % 2 == 0);
                assert_eq!(qr.module(6, i), i % 2 == 0);
            }

            let mut grid = Grid {
                size,
                modules: alloc::vec![false; size * size],
                function: alloc::vec![false; size * size],
            };
            grid.draw_function_patterns(version);
            let free = grid.function.iter().filter(|&&f| !f).count();
            assert_eq!(free, raw_data_modules(version));
        }
    }
}

#[test]
fn quiet_zone_reads_light() {
    let qr = QrCode::encode_text("1", Ecc::Low).unwrap();
    assert!(!qr.module(21, 0));
    assert!(!qr.module(0, 21));
    assert!(!qr.module(usize::MAX, usize::MAX));
}
