#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented,
    clippy::string_slice,
    clippy::arithmetic_side_effects,
    reason = "production panic restrictions do not apply to test fixtures and assertions"
)]
use sha2::{Digest as _, Sha384};
use sigrelay_wire::{
    Error, HybridSignatureSet, ED25519_SIGNATURE_COMPONENT_LEN, HYBRID_SIGNATURE_SET_LEN,
    ML_DSA_65_SIGNATURE_COMPONENT_LEN,
};

const ACCEPTED_SIGNATURE_COMPONENTS_HEX: &str = concat!(
    "0001d0c1438eb749a1e97a28307b97b0ddfef3d0711a64e5759e54dca46db9d7c8abe4c8ec3ede07970bd0c489c6e0ac0140a7973db29784a73335109d1b359c",
    "58080002b58029ed4b7d9198f6fb36a1c0f5ae3d92da3478449b0f727980512582ef7abe40e4b671bd19cc933d4fc699dba48a6395d2ed153ea64b8a21628780",
    "09e0a9d6e4d126cd35b74e1621d2682b5bc3839fdbbc9a3772e50cb59c8f847f1c27b6ffdbc358d2245016b178fdf53120ec246a7d83d01432951b0c6a51eff3",
    "2ab57baa13dca1b55cbf0b72e1646d5b09ad9eb394a1fb7c773bfd80567a03a06783f3a62cab102f3a7cecafa063cffdb84ca85c8263031b85fc7963a5a26495",
    "0294fb4fdc967ba4f95d8d9923b42302cec6ea325ee0d4e2e1359e6ba73f53dd9f8e01b3d0586381cc6973f1b5a655b6abf1922ae1314ce706c93d6040080966",
    "de2aca3111294ae5f95cec7b9ba84a3d2f58042eeae2d3ff24a3198dfe49cf6f06c2412bc7f50b5987df19198278d0669203cf1785e0546d322f10b157f4f30e",
    "70ba102bfc7950b621443b5a698f70bb5a64a51231c2dec855a4bc77d9aa3cb923e2427ce5e1ecd04de12ff8f786c84c06f983b3c329ba6822c79111d4c587fe",
    "8583e1a214fb24c0ee4bee37b9aa4df7272eb63edbd44313a2c47d5b7a400ae7ff8004c87b66b04643cc80a8668d97b5779633673fc4e6a3da383f9ca6cf583c",
    "9cd5d9128469db92a76c52ecbe02190863ad474d5890337c41d1c0b4d0a81f09772c23f482e9d52126ff24644228a3850a18a7c2ea181290b3caadd655f9308a",
    "7aa0a4cf3b7dc7cd7eb32f3bbf4edae45f1d2b95738d84f3f6550d3f8b6a7ee34bfc302e3f04bfef7155fe0fcc47127ac8ae84c9eec724dfdcbd00f22365f0ba",
    "a9208b77cd7dbb5f2f10010d3af60b3fa4574dd16e2a4a54990e6534eb8ab74fd0738740887d441464105dee1f711617be60120ed26c74b043fe4568488e2d11",
    "247ad0959d69aec4f979495cad35adb068607ef9f7cd7a5b3c5a27c74ecc7ae8a24a686ea9c14e4ce74a9acf199ccd8c50ddb958d53e51547c2c2a74bf64692d",
    "8dda8dd6396568224daa6c53430226196aa6f04512e591011bef318f3978a913f195f6ef6a0d39e150875b08726bd5ae5d7cca41339e3ae7c79d816e023c0357",
    "ec3b41ef95ab47cc5f9f8a47101f0b3c384f9a59433a256db05f33e1ddd88c527d92b39056dea93a0c5e2c3053d19a5e04bb0509c692e22891bb50effc2fa8c2",
    "063644df6a3beb6cc630f93fa7524746d6c7f4a2069626103460f36081e06a338a8154b0d0d9dbf1729fa3df2e77bf08a15986948f686b2c34db3631f33d420f",
    "87eab663796c1a2f42633e71021953766042bfdb525c0eed53c28762973d451d54d27a830e6af4b76e327d2c96e01abb338d2273e0297943adfba593662cabc3",
    "f293ccd3a770ba6b2887e247ff0cba70524f4c1fe7d40a0855e14505a7ad348c7eed23c349fe28da11c5cd48ed3c42bdb400c332268f6e2a906ee319f3051cba",
    "17eddf43f3a726e304f6ffe1a096c56c0070e841267d4a1150510848eb324c6fb9787f350c4f83f685c260a47b05d5f1045b27de7357855e29876bf18c187c1d",
    "c3dbe4904ade143734df39818b8da80eec80badc140bc2a97bfda7597944c66b5a1fac06441bb44f60087ad3bcb3969c5181a68d0b96a7b1b82e2dab03cd872b",
    "4d7615d054fad1d42014be4f93b10d4048e05c7d1ec0b3ac2f0eefad426817140ca10abd8f59328cc38cb55995828a5c08e24bd266128fcec22a52b7988c2418",
    "8fd01689ffe4573675c08359fc03e3ad064865858db1626084c00071980486fe354c1eede9ee73daf029fbcd04e21e635cbb734a279fc5238bfd25bde30d5164",
    "a7be5c7ae779bcea9dea1de9b4930095029b55b1e03ba57b2c4503d670e85b551e2492eb35ef2b00094676cf51a075338006ce55764039e0f7d980a2bc76da7f",
    "d9faaa987c80bff6049d20582070a6a660972604c0c359866dcb93acf045b06a7a085e58f08cec0ba85765200bb7cb7e12f9cac0792d981bc9a4c0d593caa3b4",
    "a775f5b5e58dbd7c56613996096763128d4e364539f3a74509d45f867bd213a955e9d0f2fcb4435e7f7e0ca516b83d09e2747541695689b49eba3903da6cf866",
    "3fe9067e3bf1e8542cd4995d1c25336edf2fa23039d1d160b5b9aa01d71697eccb27c04205481347d4b779f871cc963d2b3305680fdd1bd4edaed43ee730d42a",
    "f8725eaf7c89c953c4e92e2470cc234cd569a99a1d4dfc83d3d3ed5872418fa5532f6b2e8729de8a785276d0b042e31da9540cb528b204d3cb8792a0a0922fae",
    "8f908a42989298bbb923d17a29f762e8e885edb0ea046646129de446a55e872e94639a567f681ad0ffe70023cfc5f93ae6c6c650e867efaf0e0ab2b479d7f14f",
    "8c4e84fe7ae36dfd87c8b7717fde8b0e42c4d50af4c9305a5770f82b4bfbf6a5ccb141f00db05175fe66c3bafaba311ce4b68e6296d5a0a8805df4dd41573844",
    "ee3338caeab0b24f61f385541cec23e30ad102f53e914025781afb1379194ad47b4fd85592480491bdd8aeaa6091ff8f6f24d49180244aefe8a5aa01c0532662",
    "75728b51087477180adfaa7fea84673c64f54d779e22307f1541b6f017d89e1d2e05ff2954e978541a756ff90a308f458233f2912967b9fa744b8533e114c554",
    "ec25e2d32cbbbf1812623b741b74260e183beb548e3af62b056bdbb2604e72a7ecd90d1b4e6281abb4e5b9e20693d33b6a155e05719fc3cf10a40e238f4a4b0b",
    "09f8dbf02a807903ce97ed262ed09db21acdb4ef72f7c892e231a82ad3976a1bec336e412e21d4cc7fa32fb9435a753cc7d3931467dc70e029da7bd836e235c1",
    "b8847928acc9bd157c1d24df0037f03bb66b5dfdc14f140f4572aa7e230b21900b5b005403dbb9aa7b2d584378b2a31eb664685eb86f97c9da0a2972ad4fee24",
    "7dbcb67f456c651c6c1e59aac179b56255e2d38b795cc1d0da9c25836b125ceb0661de86cf86207f31585e5ecb5a489ea9a82cc92fd1930cb64720053f6287a5",
    "f9ae4d78a2ea3183d9ba68b8d1fb8812034cbfc3881abf1db5e7407bc46f2dc16d934b92527360906f3420b7ae729e7171e148a662c18b80a073dff67129af08",
    "90713589a620c10187c46b2e88d8bed9e8e15602fdc6da0062989dd046f22de95fab481477b35fa863b4c12c361b5b3a7badfd604f02fff40f1f92f57ae0b144",
    "ab494bd2c415e20c663ababa7c8c5b356015f3b676c15bb2b15fb8a9da92d80f8c9e724bff7261e2203ea235f2aea77e8929b2dee9434a53bb67cc74c146dcde",
    "ffa07c3cbb73834a695895b8075c8b94ce2cb125dd97ff9a9dedd6cbd4c89aa2ba758039b965aee02ca51a20b9aedc85cb418feb474b0c78a6d70f6c58e8fee9",
    "f14c852bace4c55eb140c4497f868822394200de33f6116b73ad13f74401f65118cda63b06028c440a650e47017adbb6a9dd6e693eb45710d61d6a547976f24a",
    "4bd205b178a8c65078ce241abaf8dd29e4b488e2fd3bfdb204639b448c6072347a004b66a43ee61786bfb230ce611c630b07ed9a8de3192e8796a69180e4997d",
    "068ddda8521ce587238de32c9bb61f7472cb4792d53c5c536806da7fa9e79c2a18d2eb7832f766266a38844fd08ff1f0356851fb0e361899b73ecc4b74c725c8",
    "1f8b52a4e12c7cec682560907c33f5d65380d96b6187b52e757a014fcd3666f33c5076f29aa2c27d19278f85539bd1cf1d7a752a19610b3bc4afc5ed70ec2a56",
    "b9cfd4eec37a33a01c4fc47c00e73672113492f3eebba5e24aadab6800a29710eeaf35ac5163dd5842e9e66b29637c887d383d5d60dd3002402213fd1a7f7905",
    "a291657799a45077cad87d58dd1b0eefccb6075031eb141669ca1f5486459eb3db348e303b97f9bfc62fb4c10367c9094980e9c84322526ddd50066e03dc4de6",
    "7b198be0a8b1a1266e3d8142f6bad437ed47036c9ecaa07396fdb336892659a2007cb85fbe29fdfb4a6a7eb1ce83de93b03b833681c3da916e5cd6fb2c953e06",
    "30b2043dd296ea951dca1292a013e1b10145a5a105cdfd8fdc24da3e3f390cc2a023159be8e217de880e44153c0727b191170b7de0658486a11a872a4813c75a",
    "6c448929b1a851628a04c3ad9aeb3708adfc64917066ca255232f71e955ad7e0e6647eb19659c44317fef428d610d39a888f1dfefbecb441a8b9742ee6493c82",
    "8adbf896652acfc346683ecf766eac742a1cb0d836c40e7f4e80029d3061382bd94bcfb890e0be5f7d23de2f36607929402697ec60620b26c2cc3aef0222b503",
    "79630236458d48b08bade5a89fb32f6d46ff2a5e008bb66184e8bb5edfbaeea0d1eaa8089676527ecaab0b16b213518f31e7f49c5c806f61c5a67fa188128328",
    "4d576664c3956c56163e44530fc814c23d49389822a537e4422f61e1f694c4cefa13249b115e5789f37caf1bf24b86b27536494f21cac0b391d323ea7a2878d9",
    "c3e89831655a25afa21323bd4bcdb1b78bf38f8e6821dbcda3a21e8d1ee76392233532f774f40ca4a98d0b49b34717fc026fe2d348afcd742f92a201be3615a7",
    "15a7e229657827f7e976b2fe4b23b5437741659e3dd770dfd60f15667614244480479d899f3b91d07588ad40b447edd5baec1dba19303454868dc4cffb256163",
    "70960223738aa0a64173ff081c1d767e88a2c90a474c5b0000000000000000000000000000000000000000090e14171f23",
);

const ACCEPTED_SHA384_HEX: &str =
    "1f547df5c122f15b6a55e9b21064c26cbaf62e24e303281b430212242a63e79a8737dab9aa04ceead2a84841bc319ffb";

fn decode_hex<const N: usize>(hex: &str) -> [u8; N] {
    assert_eq!(hex.len(), N * 2);
    let mut output = [0_u8; N];
    for (index, byte) in output.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[index * 2..index * 2 + 2], 16).unwrap();
    }
    output
}

fn accepted_bytes() -> [u8; HYBRID_SIGNATURE_SET_LEN] {
    decode_hex(ACCEPTED_SIGNATURE_COMPONENTS_HEX)
}

fn assert_noncanonical(bytes: &[u8]) {
    assert_eq!(
        HybridSignatureSet::parse_exact(bytes),
        Err(Error::NonCanonicalEncoding)
    );
}

#[test]
fn accepted_v4_bytes_hash_layout_and_round_trip_match_exactly() {
    let accepted = accepted_bytes();
    let parsed = HybridSignatureSet::parse_exact(&accepted).unwrap();

    assert_eq!(HybridSignatureSet::ENCODED_LEN, 3_377);
    assert_eq!(HYBRID_SIGNATURE_SET_LEN, 3_377);
    assert_eq!(ED25519_SIGNATURE_COMPONENT_LEN, 64);
    assert_eq!(ML_DSA_65_SIGNATURE_COMPONENT_LEN, 3_309);
    assert_eq!(&accepted[0..2], &0x0001_u16.to_be_bytes());
    assert_eq!(accepted[2..66].len(), ED25519_SIGNATURE_COMPONENT_LEN);
    assert_eq!(&accepted[66..68], &0x0002_u16.to_be_bytes());
    assert_eq!(accepted[68..3_377].len(), ML_DSA_65_SIGNATURE_COMPONENT_LEN);
    assert_eq!(parsed.encode(), accepted);
    assert_eq!(
        Sha384::digest(accepted).as_slice(),
        &decode_hex::<48>(ACCEPTED_SHA384_HEX)
    );
}

#[test]
fn exact_length_matrix_rejects_every_non_exact_input() {
    let accepted = accepted_bytes();
    let mut extended = accepted.to_vec();
    extended.push(0);
    let mut trailing = accepted.to_vec();
    trailing.extend_from_slice(&[0xaa, 0x55]);

    let cases: Vec<Vec<u8>> = vec![
        Vec::new(),
        vec![0; 3_376],
        vec![0; 3_378],
        vec![0; 2 * HYBRID_SIGNATURE_SET_LEN],
        accepted[..3_376].to_vec(),
        extended,
        trailing,
    ];

    for input in cases {
        assert_eq!(
            HybridSignatureSet::parse_exact(&input),
            Err(Error::WrongLength {
                expected: HYBRID_SIGNATURE_SET_LEN,
                actual: input.len(),
            })
        );
    }
}

#[test]
fn zero_unknown_reserved_reversed_duplicated_and_shifted_tags_reject() {
    let accepted = accepted_bytes();

    for tag_offset in [0, 66] {
        for replacement in [0x0000_u16, 0x1234, 0x8000, 0xffff] {
            let mut changed = accepted;
            changed[tag_offset..tag_offset + 2].copy_from_slice(&replacement.to_be_bytes());
            assert_noncanonical(&changed);
        }
    }

    let mut reversed = accepted;
    reversed[0..2].copy_from_slice(&0x0002_u16.to_be_bytes());
    reversed[66..68].copy_from_slice(&0x0001_u16.to_be_bytes());
    assert_noncanonical(&reversed);

    for duplicated_tag in [0x0001_u16, 0x0002] {
        let mut duplicated = accepted;
        duplicated[0..2].copy_from_slice(&duplicated_tag.to_be_bytes());
        duplicated[66..68].copy_from_slice(&duplicated_tag.to_be_bytes());
        assert_noncanonical(&duplicated);
    }

    let mut shifted = accepted;
    shifted[0] = accepted[2];
    shifted[1..3].copy_from_slice(&0x0001_u16.to_be_bytes());
    shifted[66] = accepted[68];
    shifted[67..69].copy_from_slice(&0x0002_u16.to_be_bytes());
    assert_noncanonical(&shifted);
}

#[test]
fn removed_duplicated_reordered_blocks_and_inserted_words_reject() {
    let accepted = accepted_bytes();
    let ed25519_block = &accepted[..66];
    let ml_dsa_65_block = &accepted[66..];

    let removed_ed25519 = ml_dsa_65_block.to_vec();
    let removed_ml_dsa_65 = ed25519_block.to_vec();

    let mut duplicated_ed25519 = Vec::new();
    duplicated_ed25519.extend_from_slice(ed25519_block);
    duplicated_ed25519.extend_from_slice(ed25519_block);
    duplicated_ed25519.extend_from_slice(ml_dsa_65_block);

    let mut duplicated_ml_dsa_65 = accepted.to_vec();
    duplicated_ml_dsa_65.extend_from_slice(ml_dsa_65_block);

    let mut reordered = ml_dsa_65_block.to_vec();
    reordered.extend_from_slice(ed25519_block);

    let mut count_prefixed = 2_u16.to_be_bytes().to_vec();
    count_prefixed.extend_from_slice(&accepted);

    let mut length_words = Vec::new();
    length_words.extend_from_slice(&accepted[..2]);
    length_words.extend_from_slice(&(ED25519_SIGNATURE_COMPONENT_LEN as u32).to_be_bytes());
    length_words.extend_from_slice(&accepted[2..68]);
    length_words.extend_from_slice(&(ML_DSA_65_SIGNATURE_COMPONENT_LEN as u32).to_be_bytes());
    length_words.extend_from_slice(&accepted[68..]);

    for malformed in [
        removed_ed25519,
        removed_ml_dsa_65,
        duplicated_ed25519,
        duplicated_ml_dsa_65,
        count_prefixed,
        length_words,
    ] {
        assert_eq!(
            HybridSignatureSet::parse_exact(&malformed),
            Err(Error::WrongLength {
                expected: HYBRID_SIGNATURE_SET_LEN,
                actual: malformed.len(),
            })
        );
    }

    assert_noncanonical(&reordered);
}

#[test]
fn arbitrary_payload_mutations_remain_parseable_and_byte_preserving() {
    let accepted = accepted_bytes();

    for offset in [2, 33, 65, 68, 1_777, 3_376] {
        let mut changed = accepted;
        changed[offset] ^= 0xa5;
        let parsed = HybridSignatureSet::parse_exact(&changed).unwrap();
        assert_eq!(parsed.encode(), changed);
    }
}

#[test]
fn all_zero_component_payloads_remain_structurally_parseable() {
    let accepted = accepted_bytes();

    let mut zero_ed25519 = accepted;
    zero_ed25519[2..66].fill(0);

    let mut zero_ml_dsa_65 = accepted;
    zero_ml_dsa_65[68..].fill(0);

    let mut zero_both = accepted;
    zero_both[2..66].fill(0);
    zero_both[68..].fill(0);

    for structural_bytes in [zero_ed25519, zero_ml_dsa_65, zero_both] {
        let parsed = HybridSignatureSet::parse_exact(&structural_bytes).unwrap();
        assert_eq!(parsed.encode(), structural_bytes);
    }
}
