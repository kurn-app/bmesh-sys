//! CD-layer enumeration (`bms_layer_count` / `bms_layer_info`) and the layer,
//! header-flag and material data carried by `RawSnapshot`.

use bmesh_sys::owned::{BMeshOwned, LayerValues};
use bmesh_sys::*;
use std::ffi::{c_void, CString};
use std::os::raw::{c_char, c_int};

const CD_MDEFORMVERT: c_int = 2;
const CD_PROP_INT8: c_int = 45;

const KINDS: [LayerKind; 7] = [
    LayerKind::Float,
    LayerKind::Int32,
    LayerKind::Bool,
    LayerKind::Float2,
    LayerKind::Float3,
    LayerKind::ByteColor,
    LayerKind::FloatColor,
];

fn domain_label(domain: BmsDomain) -> &'static str {
    match domain {
        BmsDomain::Vert => "vert",
        BmsDomain::Edge => "edge",
        BmsDomain::Loop => "loop",
        BmsDomain::Face => "face",
    }
}

fn layer_name(domain: BmsDomain, kind: LayerKind) -> String {
    format!("{}_{:?}", domain_label(domain), kind).to_lowercase()
}

/// The value written to element `index` of a `kind` layer on `domain`,
/// distinct across elements and domains.
fn expected_values(domain: BmsDomain, kind: LayerKind, count: usize) -> LayerValues {
    let base = |index: usize| (domain as i32 * 100 + index as i32) as f32;
    match kind {
        LayerKind::Float => LayerValues::Float((0..count).map(|i| base(i) + 0.25).collect()),
        LayerKind::Int32 => {
            LayerValues::Int32((0..count).map(|i| base(i) as i32 * 3 - 7).collect())
        }
        LayerKind::Bool => {
            LayerValues::Bool((0..count).map(|i| (i + domain as usize) % 3 == 0).collect())
        }
        LayerKind::Float2 => LayerValues::Float2((0..count).map(|i| [base(i), -base(i)]).collect()),
        LayerKind::Float3 => LayerValues::Float3(
            (0..count)
                .map(|i| [base(i), base(i) + 0.5, base(i) + 0.75])
                .collect(),
        ),
        LayerKind::ByteColor => LayerValues::ByteColor(
            (0..count)
                .map(|i| [i as u8, domain as u8, 255 - i as u8, 7])
                .collect(),
        ),
        LayerKind::FloatColor => {
            LayerValues::FloatColor((0..count).map(|i| [base(i), 0.125, 0.25, 1.0]).collect())
        }
        LayerKind::Other(_) => unreachable!(),
    }
}

/// Write element `index`'s value of `values` at `offset`.
unsafe fn write_value(elem: *mut c_void, offset: c_int, values: &LayerValues, index: usize) {
    unsafe {
        match values {
            LayerValues::Float(v) => bms_elem_set_float(elem, offset, v[index]),
            LayerValues::Int32(v) => bms_elem_set_int(elem, offset, v[index]),
            LayerValues::Bool(v) => bms_elem_set_bool(elem, offset, v[index] as u8),
            LayerValues::Float2(v) => bms_elem_set_float2(elem, offset, v[index].as_ptr()),
            LayerValues::Float3(v) => bms_elem_set_float3(elem, offset, v[index].as_ptr()),
            LayerValues::ByteColor(v) => bms_elem_set_byte_color(elem, offset, v[index].as_ptr()),
            LayerValues::FloatColor(v) => bms_elem_set_float4(elem, offset, v[index].as_ptr()),
        }
    }
}

/// Every layer of `domain` as reported by the enumeration shim.
fn enumerate(bm: *mut BMesh, domain: BmsDomain) -> Vec<(String, c_int, c_int)> {
    let count = unsafe { bms_layer_count(bm, domain as c_int) };
    assert!(count >= 0);
    (0..count)
        .map(|index| {
            let mut type_code: c_int = -1;
            let mut offset: c_int = -1;
            let mut buf = [0 as c_char; BMS_LAYER_NAME_CAP];
            let len = unsafe {
                bms_layer_info(
                    bm,
                    domain as c_int,
                    index,
                    &mut type_code,
                    &mut offset,
                    buf.as_mut_ptr(),
                    buf.len() as c_int,
                )
            };
            assert!(len >= 0);
            let bytes: Vec<u8> = buf[..len as usize].iter().map(|&b| b as u8).collect();
            assert_eq!(buf[len as usize], 0, "name must be NUL-terminated");
            (String::from_utf8(bytes).unwrap(), type_code, offset)
        })
        .collect()
}

#[test]
fn layers_enumerate_and_snapshot_carries_values() {
    let bm = BMeshOwned::new();
    let raw = bm.raw();
    let coords = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [2.0, 0.5, 0.0],
    ];
    let verts: Vec<*mut BMVert> = coords.iter().map(|&c| bm.add_vert(c)).collect();
    let edge_pairs = [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 2)];
    let edges: Vec<*mut BMEdge> = edge_pairs
        .iter()
        .map(|&(a, b)| unsafe { bm.add_edge(verts[a], verts[b]) })
        .collect();
    let faces: Vec<*mut BMFace> = vec![
        unsafe { bm.add_face(&[verts[0], verts[1], verts[2], verts[3]]) },
        unsafe { bm.add_face(&[verts[1], verts[4], verts[2]]) },
    ];
    assert_eq!((bm.totvert(), bm.totedge(), bm.totface()), (5, 6, 2));

    let mut loops: Vec<*mut BMLoop> = Vec::new();
    for &face in &faces {
        let first = unsafe { bms_face_first_loop(face) };
        let mut corner = first;
        loop {
            loops.push(corner);
            corner = unsafe { bms_loop_next(corner) };
            if corner == first {
                break;
            }
        }
    }
    assert_eq!(loops.len(), 7);

    let elems_of = |domain: BmsDomain| -> Vec<*mut c_void> {
        match domain {
            BmsDomain::Vert => verts.iter().map(|&p| p as *mut c_void).collect(),
            BmsDomain::Edge => edges.iter().map(|&p| p as *mut c_void).collect(),
            BmsDomain::Loop => loops.iter().map(|&p| p as *mut c_void).collect(),
            BmsDomain::Face => faces.iter().map(|&p| p as *mut c_void).collect(),
        }
    };

    for domain in BmsDomain::ALL {
        for kind in KINDS {
            let name = CString::new(layer_name(domain, kind)).unwrap();
            let offset =
                unsafe { bms_layer_add_named(raw, domain as c_int, kind.cd_type(), name.as_ptr()) };
            assert!(offset >= 0, "adding {name:?} failed");
        }
    }
    // A named layer of a type the snapshot does not interpret, and an
    // unnamed layer: both enumerated, neither carried.
    let int8_name = CString::new("vert_int8").unwrap();
    assert!(unsafe { bms_layer_add_named(raw, 0, CD_PROP_INT8, int8_name.as_ptr()) } >= 0);
    assert!(unsafe { bms_deform_layer_ensure(raw) } >= 0);

    // Offsets move as layers are added, so look them up only once all exist.
    for domain in BmsDomain::ALL {
        let elems = elems_of(domain);
        for kind in KINDS {
            let name = CString::new(layer_name(domain, kind)).unwrap();
            let offset = unsafe {
                bms_layer_find_offset_named(raw, domain as c_int, kind.cd_type(), name.as_ptr())
            };
            assert!(offset >= 0);
            let values = expected_values(domain, kind, elems.len());
            for (index, &elem) in elems.iter().enumerate() {
                unsafe { write_value(elem, offset, &values, index) };
            }
        }
    }

    unsafe {
        bms_elem_set_hflag(edges[2] as *mut c_void, BMS_ELEM_HFLAG_SEAM);
        bms_elem_clear_hflag(edges[4] as *mut c_void, BMS_ELEM_HFLAG_SEAM);
        bms_elem_clear_hflag(edges[4] as *mut c_void, BMS_ELEM_HFLAG_SMOOTH);
        bms_elem_set_hflag(edges[5] as *mut c_void, BMS_ELEM_HFLAG_SMOOTH);
        bms_elem_clear_hflag(faces[0] as *mut c_void, BMS_ELEM_HFLAG_SMOOTH);
        bms_elem_set_hflag(faces[1] as *mut c_void, BMS_ELEM_HFLAG_SMOOTH);
        bms_face_set_mat_nr(faces[0], 0);
        bms_face_set_mat_nr(faces[1], 3);
    }

    // ---- Enumeration ----
    for domain in BmsDomain::ALL {
        let listed = enumerate(raw, domain);
        let extra = if domain == BmsDomain::Vert { 2 } else { 0 };
        assert_eq!(listed.len(), KINDS.len() + extra, "{domain:?}: {listed:?}");
        for kind in KINDS {
            let name = layer_name(domain, kind);
            let (_, type_code, offset) = listed
                .iter()
                .find(|(listed_name, _, _)| *listed_name == name)
                .unwrap_or_else(|| panic!("{name} not enumerated: {listed:?}"));
            assert_eq!(LayerKind::from_cd_type(*type_code), kind);
            let cname = CString::new(name).unwrap();
            let found = unsafe {
                bms_layer_find_offset_named(raw, domain as c_int, kind.cd_type(), cname.as_ptr())
            };
            assert_eq!(*offset, found);
        }
        if domain == BmsDomain::Vert {
            assert!(listed.iter().any(|(name, type_code, _)| name == "vert_int8"
                && LayerKind::from_cd_type(*type_code) == LayerKind::Other(CD_PROP_INT8)));
            assert!(listed
                .iter()
                .any(|(name, type_code, _)| name.is_empty() && *type_code == CD_MDEFORMVERT));
        }
    }

    // Truncation, bad index, bad domain.
    let (index, _) = enumerate(raw, BmsDomain::Vert)
        .iter()
        .enumerate()
        .find(|(_, (name, _, _))| name == "vert_float")
        .map(|(index, entry)| (index as c_int, entry.clone()))
        .unwrap();
    let mut short_buf = [0x55 as c_char; 4];
    let len = unsafe {
        bms_layer_info(
            raw,
            0,
            index,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            short_buf.as_mut_ptr(),
            short_buf.len() as c_int,
        )
    };
    assert_eq!(len, "vert_float".len() as c_int);
    assert_eq!(short_buf.map(|b| b as u8), *b"ver\0");
    let null_name = unsafe {
        bms_layer_info(
            raw,
            0,
            index,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            0,
        )
    };
    assert_eq!(null_name, len);
    let vert_count = unsafe { bms_layer_count(raw, 0) };
    let none = std::ptr::null_mut();
    assert_eq!(
        unsafe { bms_layer_info(raw, 0, vert_count, none, none, std::ptr::null_mut(), 0) },
        -1
    );
    assert_eq!(
        unsafe { bms_layer_info(raw, 0, -1, none, none, std::ptr::null_mut(), 0) },
        -1
    );
    assert_eq!(
        unsafe { bms_layer_info(raw, 4, 0, none, none, std::ptr::null_mut(), 0) },
        -1
    );
    assert_eq!(unsafe { bms_layer_count(raw, 4) }, -1);

    // ---- Snapshot ----
    for snap in [bm.snapshot(), bm.snapshot_with_normals()] {
        assert_eq!(snap.layers.len(), 4 * KINDS.len());
        for domain in BmsDomain::ALL {
            let count = elems_of(domain).len();
            for kind in KINDS {
                let name = layer_name(domain, kind);
                let layer = snap
                    .find_layer(domain, &name)
                    .unwrap_or_else(|| panic!("{name} not carried"));
                assert_eq!(layer.kind(), kind);
                assert_eq!(layer.values, expected_values(domain, kind, count), "{name}");
            }
        }
        assert!(snap.find_layer(BmsDomain::Vert, "vert_int8").is_none());
        assert!(snap.layers.iter().all(|layer| !layer.name.is_empty()));

        // Loop values follow face_verts order: corner c of face f is entry
        // face_offsets[f] + c, and its vertex is face_verts at that entry.
        for (face_index, &offset) in snap.face_offsets.iter().enumerate() {
            for corner in 0..snap.face_lens[face_index] as usize {
                let entry = offset as usize + corner;
                let loop_vert = unsafe { bms_loop_vert(loops[entry]) };
                let vert_index = verts.iter().position(|&v| v == loop_vert).unwrap();
                assert_eq!(snap.face_verts[entry] as usize, vert_index);
            }
        }

        assert_eq!(snap.edge_hflags.len(), 6);
        assert_ne!(snap.edge_hflags[2] & BMS_ELEM_HFLAG_SEAM, 0);
        assert_eq!(snap.edge_hflags[4] & BMS_ELEM_HFLAG_SEAM, 0);
        assert_eq!(snap.edge_hflags[4] & BMS_ELEM_HFLAG_SMOOTH, 0);
        assert_ne!(snap.edge_hflags[5] & BMS_ELEM_HFLAG_SMOOTH, 0);
        assert_eq!(snap.face_hflags.len(), 2);
        assert_eq!(snap.face_hflags[0] & BMS_ELEM_HFLAG_SMOOTH, 0);
        assert_ne!(snap.face_hflags[1] & BMS_ELEM_HFLAG_SMOOTH, 0);
        assert_eq!(snap.face_mat_nr, vec![0, 3]);
    }
}

#[test]
fn layerless_mesh_snapshot_carries_no_layers() {
    let bm = BMeshOwned::new();
    let verts: Vec<_> = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]
        .iter()
        .map(|&c| bm.add_vert(c))
        .collect();
    unsafe { bm.add_face(&verts) };
    let snap = bm.snapshot();
    let enumerated: usize = BmsDomain::ALL
        .iter()
        .map(|&domain| enumerate(bm.raw(), domain).len())
        .sum();
    let carried_possible = BmsDomain::ALL
        .iter()
        .flat_map(|&domain| enumerate(bm.raw(), domain))
        .filter(|(name, type_code, _)| {
            !name.is_empty() && !matches!(LayerKind::from_cd_type(*type_code), LayerKind::Other(_))
        })
        .count();
    assert!(enumerated >= carried_possible);
    assert_eq!(snap.layers.len(), carried_possible);
    assert_eq!(snap.edge_hflags.len(), 3);
    assert_eq!(snap.face_mat_nr, vec![0]);
}
