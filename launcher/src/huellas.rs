//! Huellas de la copia original (R5WEA4, Wii USA, revision 0). Son solo numeros: sirven para reconocer
//! el juego de quien usa el launcher, que no trae ningun dato suyo.

pub const DISCO: &str = "R5WEA4";
pub const REVISION: u8 = 0;
pub const TITULO: &str = "Silent Hill: Shattered Memories";

pub struct Original {
    pub ruta: &'static str,
    pub bytes: u64,
    pub sha256: &'static str,
}

/// Los dos de `sys/` identifican el programa y el contenido del disco; el resto son sus archivos.
pub const ORIGINALES: &[Original] = &[
    Original { ruta: "sys/main.dol", bytes: 4565440, sha256: "ef1a39ea96367ddc0c0070923c247c9bbe56c7c64045795a13430e1e9b00ae6f" },
    Original { ruta: "sys/fst.bin", bytes: 476, sha256: "9608ad3eda291894ecc2acfd1d93c24b0884a3769096d135372019ad0b616074" },
    Original { ruta: "files/data.arc", bytes: 1500508160, sha256: "cf60c35b1a5f24cfb53d914cf71bd2772480fcdcb8334462e401674692c624cb" },
    Original { ruta: "files/igc.arc", bytes: 1376569344, sha256: "3627439a8e045f59a740e8628f8ea4762d0f0a87069b11c31166bb3c94a2c688" },
    Original { ruta: "files/opening.bnr", bytes: 339112, sha256: "42e82186fcce042bca752d84389e7f037b56121725448b29c0bff824674d0946" },
    Original { ruta: "files/MOVIES/CREDITS", bytes: 97556352, sha256: "d63cc49f686a016ca024eb922f3d285b532356cfbc346708a64aa249f81a519a" },
    Original { ruta: "files/MOVIES/HM1PLY", bytes: 1540704, sha256: "56eb89d30f3c6c6f203ee3534b05f524a3b4262dcdc8438723dc96d727b032b3" },
    Original { ruta: "files/MOVIES/HM1RWD", bytes: 2092352, sha256: "c610074e9877f72a8296b2c5966ce2aa254e9c88b60933b527db421fb736b1c8" },
    Original { ruta: "files/MOVIES/HM2PLY", bytes: 2984704, sha256: "4bbc2a8f4890d230616234a4c56284757070494b969a1edc35951acf78787551" },
    Original { ruta: "files/MOVIES/HM2RWD", bytes: 4059872, sha256: "5262470a56df76efd38c7f20193dc22586848602fb8700ec0213f757e3c1cb73" },
    Original { ruta: "files/MOVIES/HM3PLY", bytes: 2970624, sha256: "f421397a5f8b8c36e4e10e2f0014b31781d1cb8144962a55f245a9f4b5166093" },
    Original { ruta: "files/MOVIES/HM3RWD", bytes: 2022912, sha256: "0e751a4f97f2bfe504b2ed6ef692bbbc6af876d3c1106c162706c3e58c52d6cc" },
    Original { ruta: "files/MOVIES/IGC49a", bytes: 89161664, sha256: "4408a7bb3ffbd7ce33cc734c4086ec30b2a079c9c70d6d23a47e9de57f5ad642" },
    Original { ruta: "files/MOVIES/IGC49b", bytes: 73864448, sha256: "27a1d224c9c0cdbe285d6ca19fa7609a7f4ff0c23020ef6b2c72e75a46028bd6" },
    Original { ruta: "files/MOVIES/IGC49c0", bytes: 96465056, sha256: "9455b5c46d7bc8eb7cd3d482d0cd39b82577cde090dec2f7f9cded40c4e4ea5a" },
    Original { ruta: "files/MOVIES/IGC49c1", bytes: 96217376, sha256: "43b3382a460fee001eeadc0cd7e3a9db1efae7095e17fac75e8fb9192ac304f5" },
    Original { ruta: "files/MOVIES/IGC49c2", bytes: 96406560, sha256: "f7716a69dc2b0c899b6e7fab6b0845f436d2f8417005f0b1229842bf489562c8" },
    Original { ruta: "files/MOVIES/IGC49d", bytes: 86361568, sha256: "3dd184f0492d3c213f695789da7515fc5be6a4ff664a6e13cde1b78588433fa2" },
    Original { ruta: "files/MOVIES/INTRO", bytes: 6649856, sha256: "81936246c5ebe85e6a1104e28a82a86fd0263baab00531bb9f89ef8d856dbaf5" },
    Original { ruta: "files/MOVIES/LOOP", bytes: 14282880, sha256: "1760548e8eccd60d094a26fbc5333a6eec55fccdb6f9a4cb991220fd2e454849" },
    Original { ruta: "files/MOVIES/MONTAGE", bytes: 136079840, sha256: "128bc4f3fc92f591521cf00826c39e387876a239cc9477b330fa703fbdc16001" },
    Original { ruta: "files/MOVIES/NOISE", bytes: 5082976, sha256: "c66672546389dc432719e7cc96f22ac98eb83df7a70f1d8a3ddeab453a46a646" },
    Original { ruta: "files/MOVIES/OUTRO", bytes: 7371360, sha256: "c70172e8ffe1fb82c92adc8a019c6635d2c140e1c12b6c57d561f9184ea9d79b" },
    Original { ruta: "files/MOVIES/PUBDEV", bytes: 1389888, sha256: "389954a82304dead3b96bda3e5d71361114f7b2407cca9e5de42e4e63361a80a" },
    Original { ruta: "files/MOVIES/UFO", bytes: 26370400, sha256: "a9853dee9cd864c8cc942288b89bc41747542022a8eac2af4521a0db0d695c56" },
];
