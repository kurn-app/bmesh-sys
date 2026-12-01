//! RAII wrapper that owns a `BMesh` and frees it on drop.
//!
//! This is **not** a safe abstraction. Most methods take or return raw
//! `*mut BM*` pointers

use std::os::raw::{c_char, c_int};
use std::ptr;

use crate::{
    bms_domain_elem_count, bms_edge_create, bms_edges_read_hflag, bms_face_create_verts,
    bms_faces_read_hflag, bms_faces_read_mat_nr, bms_layer_count, bms_layer_info,
    bms_layer_read_bools, bms_layer_read_byte_colors, bms_layer_read_floats, bms_layer_read_ints,
    bms_mesh_create, bms_mesh_free, bms_snapshot, bms_totedge, bms_totface, bms_totvert,
    bms_vert_create, BMEdge, BMFace, BMVert, BMesh, BmsDomain, LayerKind, BMS_LAYER_NAME_CAP,
};

pub struct BMeshOwned {
    inner: *mut BMesh,
}

impl Default for BMeshOwned {
    fn default() -> Self {
        Self::new()
    }
}

impl BMeshOwned {
    pub fn new() -> Self {
        let inner = unsafe { bms_mesh_create() };
        assert!(!inner.is_null(), "bms_mesh_create returned null");
        Self { inner }
    }

    /// Raw pointer to the underlying mesh. Returning the pointer is safe;
    /// any use of it is unsafe.
    pub fn raw(&self) -> *mut BMesh {
        self.inner
    }

    pub fn add_vert(&self, co: [f32; 3]) -> *mut BMVert {
        unsafe { bms_vert_create(self.inner, co.as_ptr()) }
    }

    /// # Safety
    /// `v1` and `v2` must reference live verts of *this* mesh.
    pub unsafe fn add_edge(&self, v1: *mut BMVert, v2: *mut BMVert) -> *mut BMEdge {
        unsafe { bms_edge_create(self.inner, v1, v2, false) }
    }

    /// Create a face from N vertex pointers. The shim looks up or allocates
    /// the necessary edges (matching `BM_face_create_verts`).
    ///
    /// # Safety
    /// Every pointer in `verts` must reference a live vert of *this* mesh.
    pub unsafe fn add_face(&self, verts: &[*mut BMVert]) -> *mut BMFace {
        unsafe { bms_face_create_verts(self.inner, verts.as_ptr(), verts.len() as i32, false) }
    }

    pub fn totvert(&self) -> usize {
        unsafe { bms_totvert(self.inner) as usize }
    }
    pub fn totedge(&self) -> usize {
        unsafe { bms_totedge(self.inner) as usize }
    }
    pub fn totface(&self) -> usize {
        unsafe { bms_totface(self.inner) as usize }
    }

    /// Returns a flat-buffer snapshot of the current mesh state (no normals).
    pub fn snapshot(&self) -> RawSnapshot {
        self.snapshot_inner(false)
    }

    /// Snapshot that also includes face normals (one [f32;3] per face, read
    /// from bmesh's `f->no` field — caller must have called
    /// `bms_mesh_normals_update` beforehand to make them current).
    pub fn snapshot_with_normals(&self) -> RawSnapshot {
        self.snapshot_inner(true)
    }

    fn snapshot_inner(&self, with_normals: bool) -> RawSnapshot {
        let nv = self.totvert();
        let ne = self.totedge();
        let nf = self.totface();

        let mut verts: Vec<f32> = vec![0.0; nv * 3];
        let mut edges: Vec<i32> = vec![0; ne * 2];
        let mut face_offsets: Vec<i32> = vec![0; nf];
        let mut face_lens: Vec<i32> = vec![0; nf];
        let face_verts_cap = nf.max(1) * 32;
        let mut face_verts: Vec<i32> = vec![0; face_verts_cap];

        let mut face_normals_buf: Vec<f32> = if with_normals {
            vec![0.0; nf * 3]
        } else {
            Vec::new()
        };
        let (fn_ptr, fn_cap) = if with_normals {
            (face_normals_buf.as_mut_ptr(), (nf * 3) as i32)
        } else {
            (std::ptr::null_mut(), 0)
        };

        let ok = unsafe {
            bms_snapshot(
                self.inner,
                verts.as_mut_ptr(),
                (nv * 3) as i32,
                edges.as_mut_ptr(),
                (ne * 2) as i32,
                face_offsets.as_mut_ptr(),
                nf as i32,
                face_verts.as_mut_ptr(),
                face_verts_cap as i32,
                face_lens.as_mut_ptr(),
                nf as i32,
                fn_ptr,
                fn_cap,
            )
        };
        assert!(ok, "bms_snapshot returned false — buffer too small");

        let mut edge_hflags: Vec<i32> = vec![0; ne];
        let mut face_hflags: Vec<i32> = vec![0; nf];
        let mut face_mat_nr: Vec<i16> = vec![0; nf];
        unsafe {
            bms_edges_read_hflag(self.inner, edge_hflags.as_mut_ptr(), ne as i32);
            bms_faces_read_hflag(self.inner, face_hflags.as_mut_ptr(), nf as i32);
            bms_faces_read_mat_nr(self.inner, face_mat_nr.as_mut_ptr(), nf as i32);
        }

        RawSnapshot {
            layers: self.read_layers(),
            edge_hflags,
            face_hflags,
            face_mat_nr,
            verts,
            edges,
            face_offsets,
            face_lens,
            face_verts,
            face_normals: if with_normals {
                Some(face_normals_buf)
            } else {
                None
            },
        }
    }
}

impl BMeshOwned {
    /// Every named layer whose kind has a typed read, across all domains
    /// (vert, edge, loop, face), each domain in enumeration order.
    fn read_layers(&self) -> Vec<SnapshotLayer> {
        let mut layers = Vec::new();
        for domain in BmsDomain::ALL {
            let domain_code = domain as c_int;
            let layer_count = unsafe { bms_layer_count(self.inner, domain_code) };
            let elem_count =
                unsafe { bms_domain_elem_count(self.inner, domain_code) }.max(0) as usize;
            for index in 0..layer_count.max(0) {
                let mut type_code: c_int = 0;
                let mut offset: c_int = -1;
                let mut name_buf = [0 as c_char; BMS_LAYER_NAME_CAP];
                let name_len = unsafe {
                    bms_layer_info(
                        self.inner,
                        domain_code,
                        index,
                        &mut type_code,
                        &mut offset,
                        name_buf.as_mut_ptr(),
                        BMS_LAYER_NAME_CAP as c_int,
                    )
                };
                if name_len <= 0 || offset < 0 {
                    continue;
                }
                let copied_len = (name_len as usize).min(BMS_LAYER_NAME_CAP - 1);
                let name_bytes: Vec<u8> = name_buf[..copied_len]
                    .iter()
                    .map(|&byte| byte as u8)
                    .collect();
                let name = String::from_utf8_lossy(&name_bytes).into_owned();
                let kind = LayerKind::from_cd_type(type_code);
                let Some(values) = self.read_layer_values(domain_code, offset, kind, elem_count)
                else {
                    continue;
                };
                layers.push(SnapshotLayer {
                    domain,
                    name,
                    values,
                });
            }
        }
        layers
    }

    fn read_layer_values(
        &self,
        domain: c_int,
        offset: c_int,
        kind: LayerKind,
        elem_count: usize,
    ) -> Option<LayerValues> {
        let read_floats = |components: usize| -> Option<Vec<f32>> {
            let mut buf = vec![0.0f32; elem_count * components];
            let ok = unsafe {
                bms_layer_read_floats(
                    self.inner,
                    domain,
                    offset,
                    components as c_int,
                    buf.as_mut_ptr(),
                    buf.len() as c_int,
                )
            };
            ok.then_some(buf)
        };
        fn chunked<const N: usize>(flat: Vec<f32>) -> Vec<[f32; N]> {
            flat.chunks_exact(N)
                .map(|chunk| <[f32; N]>::try_from(chunk).unwrap())
                .collect()
        }
        match kind {
            LayerKind::Float => read_floats(1).map(LayerValues::Float),
            LayerKind::Float2 => read_floats(2).map(|flat| LayerValues::Float2(chunked(flat))),
            LayerKind::Float3 => read_floats(3).map(|flat| LayerValues::Float3(chunked(flat))),
            LayerKind::FloatColor => {
                read_floats(4).map(|flat| LayerValues::FloatColor(chunked(flat)))
            }
            LayerKind::Int32 => {
                let mut buf = vec![0i32; elem_count];
                let ok = unsafe {
                    bms_layer_read_ints(
                        self.inner,
                        domain,
                        offset,
                        buf.as_mut_ptr(),
                        buf.len() as c_int,
                    )
                };
                ok.then_some(LayerValues::Int32(buf))
            }
            LayerKind::Bool => {
                let mut buf = vec![0u8; elem_count];
                let ok = unsafe {
                    bms_layer_read_bools(
                        self.inner,
                        domain,
                        offset,
                        buf.as_mut_ptr(),
                        buf.len() as c_int,
                    )
                };
                ok.then(|| LayerValues::Bool(buf.into_iter().map(|byte| byte != 0).collect()))
            }
            LayerKind::ByteColor => {
                let mut buf = vec![0u8; elem_count * 4];
                let ok = unsafe {
                    bms_layer_read_byte_colors(
                        self.inner,
                        domain,
                        offset,
                        buf.as_mut_ptr(),
                        buf.len() as c_int,
                    )
                };
                ok.then(|| {
                    LayerValues::ByteColor(
                        buf.chunks_exact(4)
                            .map(|chunk| [chunk[0], chunk[1], chunk[2], chunk[3]])
                            .collect(),
                    )
                })
            }
            LayerKind::Other(_) => None,
        }
    }
}

impl Drop for BMeshOwned {
    fn drop(&mut self) {
        if !self.inner.is_null() {
            unsafe { bms_mesh_free(self.inner) };
            self.inner = ptr::null_mut();
        }
    }
}

/// Flat-buffer view of a mesh, suitable for canonicalization
///
/// Per-element data is in the snapshot's element order: vertices, edges and
/// faces in mesh iteration order, face corners in `face_verts` order (corner
/// `c` of face `f` is entry `face_offsets[f] + c`).
pub struct RawSnapshot {
    pub verts: Vec<f32>,                // 3 floats per vert
    pub edges: Vec<i32>,                // 2 vert-indices per edge
    pub face_offsets: Vec<i32>,         // offset of each face into face_verts
    pub face_lens: Vec<i32>,            // vert count of each face
    pub face_verts: Vec<i32>,           // concatenated face vertex indices
    pub face_normals: Option<Vec<f32>>, // 3 floats per face when populated
    /// Every *named* CD layer whose [`LayerKind`] is not `Other`, grouped by
    /// domain (vert, edge, loop, face) and in [`crate::bms_layer_info`]
    /// enumeration order within a domain. Unnamed layers and layers of
    /// other types are omitted.
    pub layers: Vec<SnapshotLayer>,
    /// Header flags of each edge (`BMS_ELEM_HFLAG_SEAM`, `_SMOOTH`, ...).
    pub edge_hflags: Vec<i32>,
    /// Header flags of each face (`BMS_ELEM_HFLAG_SMOOTH`, ...).
    pub face_hflags: Vec<i32>,
    /// Material-slot index of each face.
    pub face_mat_nr: Vec<i16>,
}

impl RawSnapshot {
    /// The first carried layer on `domain` called `name`.
    pub fn find_layer(&self, domain: BmsDomain, name: &str) -> Option<&SnapshotLayer> {
        self.layers
            .iter()
            .find(|layer| layer.domain == domain && layer.name == name)
    }
}

/// One CD layer captured by a [`RawSnapshot`].
#[derive(Clone, Debug, PartialEq)]
pub struct SnapshotLayer {
    pub domain: BmsDomain,
    pub name: String,
    /// One value per element of `domain`, in snapshot element order.
    pub values: LayerValues,
}

impl SnapshotLayer {
    pub fn kind(&self) -> LayerKind {
        self.values.kind()
    }
}

/// Per-element values of a captured layer, typed by its [`LayerKind`].
#[derive(Clone, Debug, PartialEq)]
pub enum LayerValues {
    Float(Vec<f32>),
    Int32(Vec<i32>),
    Bool(Vec<bool>),
    Float2(Vec<[f32; 2]>),
    Float3(Vec<[f32; 3]>),
    ByteColor(Vec<[u8; 4]>),
    FloatColor(Vec<[f32; 4]>),
}

impl LayerValues {
    pub fn kind(&self) -> LayerKind {
        match self {
            LayerValues::Float(_) => LayerKind::Float,
            LayerValues::Int32(_) => LayerKind::Int32,
            LayerValues::Bool(_) => LayerKind::Bool,
            LayerValues::Float2(_) => LayerKind::Float2,
            LayerValues::Float3(_) => LayerKind::Float3,
            LayerValues::ByteColor(_) => LayerKind::ByteColor,
            LayerValues::FloatColor(_) => LayerKind::FloatColor,
        }
    }

    /// Number of elements (not scalar components).
    pub fn len(&self) -> usize {
        match self {
            LayerValues::Float(values) => values.len(),
            LayerValues::Int32(values) => values.len(),
            LayerValues::Bool(values) => values.len(),
            LayerValues::Float2(values) => values.len(),
            LayerValues::Float3(values) => values.len(),
            LayerValues::ByteColor(values) => values.len(),
            LayerValues::FloatColor(values) => values.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
