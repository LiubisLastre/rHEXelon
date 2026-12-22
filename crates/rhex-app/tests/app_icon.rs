//! Comprobaciones de los recursos propios del icono (D‑059).
//!
//! No abren ventanas: validan el ICO multi-tamaño incrustado en el ejecutable
//! y los píxeles RGBA que iced usa como icono inicial de la ventana.

const ICON_ICO: &[u8] = include_bytes!("../../../assets/app-icon.ico");
const ICON_RGBA: &[u8] = include_bytes!("../../../assets/app-icon-32.rgba");

fn read_u16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn read_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

#[test]
fn el_ico_contiene_los_tamanos_esperados_y_datos_validos() {
    assert_eq!(read_u16(ICON_ICO, 0), 0, "reserved del ICONDIR");
    assert_eq!(read_u16(ICON_ICO, 2), 1, "tipo ICON");
    let count = usize::from(read_u16(ICON_ICO, 4));
    let expected = [16_u32, 20, 24, 32, 40, 48, 64, 96, 128, 256];
    assert_eq!(count, expected.len());
    let mut sizes = Vec::new();
    for index in 0..count {
        let entry = 6 + index * 16;
        let width = u32::from(ICON_ICO[entry]);
        let height = u32::from(ICON_ICO[entry + 1]);
        let bytes = usize::try_from(read_u32(ICON_ICO, entry + 8)).expect("tamaño del icono");
        let offset = usize::try_from(read_u32(ICON_ICO, entry + 12)).expect("desplazamiento");
        assert!(bytes > 0);
        assert!(
            offset + bytes <= ICON_ICO.len(),
            "entrada {index} fuera del ICO"
        );
        assert_eq!(width, height, "cada icono debe ser cuadrado");
        let side = if width == 0 { 256 } else { width };
        sizes.push(side);
        if side == 256 {
            assert_eq!(
                &ICON_ICO[offset..offset + 8],
                b"\x89PNG\r\n\x1a\n",
                "el tamaño grande se guarda como PNG"
            );
        } else {
            assert_eq!(
                read_u32(ICON_ICO, offset),
                40,
                "los tamaños pequeños se guardan como DIB para máxima compatibilidad"
            );
        }
    }
    assert_eq!(sizes, expected);
}

#[test]
fn los_pixeles_rgba_del_icono_de_ventana_son_validos() {
    assert_eq!(ICON_RGBA.len(), 32 * 32 * 4);
    let px = |x: usize, y: usize| {
        let at = (y * 32 + x) * 4;
        [
            ICON_RGBA[at],
            ICON_RGBA[at + 1],
            ICON_RGBA[at + 2],
            ICON_RGBA[at + 3],
        ]
    };
    assert_eq!(px(0, 0)[3], 0, "la esquina exterior debe ser transparente");
    assert_eq!(px(31, 31)[3], 0);
    assert_eq!(px(16, 16)[3], 255, "el centro debe ser opaco");
    assert!(px(16, 16) != px(16, 28), "el icono no es un color plano");
}
