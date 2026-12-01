//! Low-level FFI bindings to Blender's BMesh.
//!
//! All symbols here are `extern "C"` wrappers exported from `shim/shim.cc`.
//! The wrappers are deliberately prefixed `bms_*` (BMesh-Shim) so the FFI
//! surface is decoupled from Blender's own (C++ name-mangled) symbol names.

#![allow(non_camel_case_types, non_snake_case)]

use std::os::raw::{c_int, c_uint};

// ---- Opaque element types ----
//
// All struct fields live behind the FFI boundary; consumers only ever
// hold raw pointers.

#[repr(C)]
pub struct BMesh {
    _private: [u8; 0],
}
#[repr(C)]
pub struct BMVert {
    _private: [u8; 0],
}
#[repr(C)]
pub struct BMEdge {
    _private: [u8; 0],
}
#[repr(C)]
pub struct BMLoop {
    _private: [u8; 0],
}
#[repr(C)]
pub struct BMFace {
    _private: [u8; 0],
}
/// Common header shared by every BM element. Any element pointer can be
/// cast to `*mut BMHeader` for use in type-erased, mixed-element buffers.
#[repr(C)]
pub struct BMHeader {
    _private: [u8; 0],
}
/// A 2D control-point curve profile. Built by the `bms_curveprofile_*`
/// constructors and consumed by [`bms_bevel_custom_profile`]. Held only as a
/// raw pointer; release it with [`bms_curveprofile_free`].
#[repr(C)]
pub struct CurveProfile {
    _private: [u8; 0],
}

// ---- Mesh lifecycle ----

unsafe extern "C" {
    pub fn bms_mesh_create() -> *mut BMesh;
    pub fn bms_mesh_free(bm: *mut BMesh);
}

// ---- Element creation ----

unsafe extern "C" {
    pub fn bms_vert_create(bm: *mut BMesh, co: *const f32) -> *mut BMVert;
    /// Like [`bms_vert_create`], but copies customdata (not flags) from `example`.
    pub fn bms_vert_create_example(
        bm: *mut BMesh,
        co: *const f32,
        example: *mut BMVert,
    ) -> *mut BMVert;
    pub fn bms_edge_create(
        bm: *mut BMesh,
        v1: *mut BMVert,
        v2: *mut BMVert,
        no_double: bool,
    ) -> *mut BMEdge;
    pub fn bms_face_create_verts(
        bm: *mut BMesh,
        verts: *const *mut BMVert,
        len: c_int,
        no_double: bool,
    ) -> *mut BMFace;
}

// ---- Element deletion ----

unsafe extern "C" {
    pub fn bms_vert_kill(bm: *mut BMesh, v: *mut BMVert);
    pub fn bms_edge_kill(bm: *mut BMesh, e: *mut BMEdge);
    pub fn bms_face_kill(bm: *mut BMesh, f: *mut BMFace);
}

// ---- Selection + read-only element field accessors ----

unsafe extern "C" {
    pub fn bms_vert_select_set(bm: *mut BMesh, v: *mut BMVert, select: bool);
    /// Copy the vertex coordinate into `out` (3 floats).
    pub fn bms_vert_co(v: *const BMVert, out: *mut f32);
    /// Overwrite the vertex coordinate from `co` (3 floats). `v` must be a
    /// live vert and `co` must point to 3 readable floats. Only the vert
    /// moves: no normals are recomputed, so cached vert and face normals
    /// are stale afterwards until the caller recalculates them.
    pub fn bms_vert_co_set(v: *mut BMVert, co: *const f32);
    /// Copy the vertex normal into `out` (3 floats).
    pub fn bms_vert_no(v: *const BMVert, out: *mut f32);
    /// Read an edge's two endpoint verts into `out_v1` / `out_v2`. Both
    /// out-pointers must be non-null and writable; each receives the
    /// corresponding endpoint (`e->v1`, `e->v2`).
    pub fn bms_edge_verts(e: *mut BMEdge, out_v1: *mut *mut BMVert, out_v2: *mut *mut BMVert);
    /// `head.htype` — element geometric type (`BM_VERT=1`, `BM_EDGE=2`, …).
    pub fn bms_elem_htype(elem: *const std::ffi::c_void) -> c_int;
    /// `head.hflag` — public element flags (e.g. `BM_ELEM_SELECT = 1<<0`).
    pub fn bms_elem_hflag(elem: *const std::ffi::c_void) -> c_int;
    /// `head.api_flag` — transient operator-scratch flags.
    pub fn bms_elem_api_flag(elem: *const std::ffi::c_void) -> c_int;

    /// OR `hflag_bit` into `head.hflag` on any BM element.
    pub fn bms_elem_set_hflag(elem: *mut std::ffi::c_void, hflag_bit: c_int);
    /// AND-out `hflag_bit` from `head.hflag` on any BM element.
    pub fn bms_elem_clear_hflag(elem: *mut std::ffi::c_void, hflag_bit: c_int);
    /// XOR `hflag_bit` into `head.hflag` on any BM element.
    pub fn bms_elem_toggle_hflag(elem: *mut std::ffi::c_void, hflag_bit: c_int);
}

/// `head.htype` value for a vertex (mirrors BMesh's `BM_VERT`).
pub const BM_VERT: c_int = 1;
/// `head.hflag` select bit (mirrors BMesh's `BM_ELEM_SELECT`).
pub const BM_ELEM_SELECT: c_int = 1 << 0;

// ---- Element hflag bits ----
//
// These mirror BMesh's `BMHeader.hflag` bits. Combine with `|`. Note the
// `HIDE` name matches Blender's `BM_ELEM_HIDDEN` bit (the name `HIDE` is
// the conventional shorthand and what the FFI exposes).

/// `BM_ELEM_SELECT` — element-is-selected bit.
pub const BMS_ELEM_HFLAG_SELECT: c_int = 1 << 0;
/// `BM_ELEM_HIDDEN` — element-is-hidden bit.
pub const BMS_ELEM_HFLAG_HIDE: c_int = 1 << 1;
/// `BM_ELEM_SEAM` — edge-is-a-UV-seam bit (also reused as
/// `BM_ELEM_SELECT_UV_EDGE` for loops).
pub const BMS_ELEM_HFLAG_SEAM: c_int = 1 << 2;
/// `BM_ELEM_SMOOTH` — face/edge smooth-shaded bit (cleared = sharp).
pub const BMS_ELEM_HFLAG_SMOOTH: c_int = 1 << 3;
/// `BM_ELEM_TAG` — general-purpose scratch bit (assume dirty; clear before use).
pub const BMS_ELEM_HFLAG_TAG: c_int = 1 << 4;
/// `BM_ELEM_SELECT_UV` — loop-vertex UV selection / face selection bit.
pub const BMS_ELEM_HFLAG_SELECT_UV: c_int = 1 << 5;
/// `BM_ELEM_TAG_ALT` — secondary scratch bit (assume dirty; clear before use).
pub const BMS_ELEM_HFLAG_TAG_ALT: c_int = 1 << 6;
/// `BM_ELEM_INTERNAL_TAG` — reserved for low-level internal tagging
/// (callers should leave cleared).
pub const BMS_ELEM_HFLAG_INTERNAL_TAG: c_int = 1 << 7;

// ---- Splice / merge ----

unsafe extern "C" {
    pub fn bms_vert_splice(bm: *mut BMesh, v_dst: *mut BMVert, v_src: *mut BMVert) -> bool;
    pub fn bms_edge_splice(bm: *mut BMesh, e_dst: *mut BMEdge, e_src: *mut BMEdge) -> bool;
}

// ---- Kernel Euler operators ----

unsafe extern "C" {
    /// SFME — Split Face, Make Edge.
    /// bmesh: `bmesh_kernel_split_face_make_edge`
    pub fn bms_sfme(
        bm: *mut BMesh,
        f: *mut BMFace,
        l_v1: *mut BMLoop,
        l_v2: *mut BMLoop,
    ) -> *mut BMFace;

    /// SEMV — Split Edge, Make Vert.
    /// bmesh: `bmesh_kernel_split_edge_make_vert`
    pub fn bms_semv(
        bm: *mut BMesh,
        tv: *mut BMVert,
        e: *mut BMEdge,
        r_e: *mut *mut BMEdge,
    ) -> *mut BMVert;

    /// JEKV — Join Edge, Kill Vert (collapse degree-2 vertex).
    /// bmesh: `bmesh_kernel_join_edge_kill_vert`
    pub fn bms_jekv(bm: *mut BMesh, e_kill: *mut BMEdge, v_kill: *mut BMVert) -> *mut BMEdge;

    /// JVKE — Join Vert, Kill Edge (general edge collapse).
    /// bmesh: `bmesh_kernel_join_vert_kill_edge`
    pub fn bms_jvke(bm: *mut BMesh, e_kill: *mut BMEdge, v_kill: *mut BMVert) -> *mut BMVert;

    /// JFKE — Join Face, Kill Edge.
    /// bmesh: `bmesh_kernel_join_face_kill_edge`
    pub fn bms_jfke(
        bm: *mut BMesh,
        f1: *mut BMFace,
        f2: *mut BMFace,
        e: *mut BMEdge,
    ) -> *mut BMFace;

    /// bmesh: `bmesh_kernel_loop_reverse`
    pub fn bms_loop_reverse(bm: *mut BMesh, f: *mut BMFace);

    /// bmesh: `bmesh_kernel_edge_separate`
    pub fn bms_edge_separate(bm: *mut BMesh, e: *mut BMEdge, l_sep: *mut BMLoop) -> *mut BMEdge;

    // Query helpers — for the A/B harness.

    /// bmesh: `BM_edge_exists`. Null if no edge connects the two verts.
    pub fn bms_edge_exists(v1: *mut BMVert, v2: *mut BMVert) -> *mut BMEdge;

    /// bmesh: `BM_face_vert_share_loop`. The loop in `f`'s cycle whose vertex is `v`.
    pub fn bms_face_vert_share_loop(f: *mut BMFace, v: *mut BMVert) -> *mut BMLoop;

    /// bmesh: `BM_face_edge_share_loop`. The loop in `f`'s cycle whose edge is `e`.
    pub fn bms_face_edge_share_loop(f: *mut BMFace, e: *mut BMEdge) -> *mut BMLoop;

    /// bmesh: `f->l_first`. One loop of the face's loop cycle — caller walks
    /// the cycle via `bms_loop_next`. Returns null if the face has no loops.
    pub fn bms_face_first_loop(f: *mut BMFace) -> *mut BMLoop;

    /// bmesh: `l->next`. The next loop around `l`'s face cycle.
    pub fn bms_loop_next(l: *mut BMLoop) -> *mut BMLoop;

    /// bmesh: `l->v`. Returns the loop's vertex.
    pub fn bms_loop_vert(l: *mut BMLoop) -> *mut BMVert;

    /// bmesh: `l->f`. Returns the face the loop is a corner of.
    pub fn bms_loop_face(l: *mut BMLoop) -> *mut BMFace;

    /// bmesh: `l->e`. Returns the edge whose radial cycle the loop is in.
    pub fn bms_loop_edge(l: *mut BMLoop) -> *mut BMEdge;

    /// bmesh: `l->radial_next` / `l->radial_prev`. The neighbours of `l` in the
    /// radial cycle of `l->e`.
    pub fn bms_loop_radial_next(l: *mut BMLoop) -> *mut BMLoop;
    pub fn bms_loop_radial_prev(l: *mut BMLoop) -> *mut BMLoop;

    /// bmesh: `e->l`. The edge's stored **radial entry** loop — the pointer left
    /// behind by BMesh's two local rules (an appended loop splices in after the
    /// current entry and the entry moves onto it; a removed loop re-seats the
    /// entry forward onto its radial successor, and only when the removed loop
    /// *was* the entry). On a cycle that has only ever been appended to, that
    /// coincides with the last-attached loop; after any removal it does not, so
    /// read this rather than re-deriving it from attachment order. Null for a
    /// wire edge.
    pub fn bms_edge_radial_entry(e: *mut BMEdge) -> *mut BMLoop;

    /// Walk `e`'s radial cycle forward from its entry (`e->l`), writing the
    /// loops in visit order into `out_loops` (up to `out_cap` of them).
    ///
    /// Returns the true radial length so callers detect truncation; `out_loops`
    /// may be null when `out_cap` is 0 to obtain just the length. Returns 0 for
    /// a wire edge.
    ///
    /// Both the start point and the order are observable properties of the
    /// cycle: BMesh splices each newly attached loop in immediately after the
    /// current entry and re-seats the entry onto it, and a removal re-seats the
    /// entry forward onto the removed loop's radial successor exactly when the
    /// removed loop was the entry. Neither survives a topology-only comparison
    /// of the mesh, so an order-sensitive caller has to read them directly.
    pub fn bms_edge_radial_loops(
        e: *mut BMEdge,
        out_loops: *mut *mut BMLoop,
        out_cap: c_int,
    ) -> c_int;

    /// As [`bms_edge_radial_loops`], but writes each visited loop's face.
    pub fn bms_edge_radial_faces(
        e: *mut BMEdge,
        out_faces: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// bmesh: `v->e`. The vertex's stored **disk anchor** edge — the entry into
    /// its disk cycle. Seated on the first edge attached to the vertex and left
    /// alone by later attachments (which splice in behind it); re-seated forward
    /// onto its disk successor when the anchor edge itself is removed. It is
    /// therefore always the earliest-attached *surviving* incident edge. Null for
    /// an isolated vertex.
    pub fn bms_vert_disk_anchor(v: *mut BMVert) -> *mut BMEdge;

    /// Walk `v`'s disk cycle forward from its anchor (`v->e`), writing the edges
    /// in visit order into `out_edges` (up to `out_cap` of them).
    ///
    /// Returns the true vertex degree so callers detect truncation; `out_edges`
    /// may be null when `out_cap` is 0 to obtain just the degree. Returns 0 for an
    /// isolated vertex.
    ///
    /// Both the start point and the order are observable properties of the cycle:
    /// the walk enumerates the incident edges in attachment order (restricted to
    /// the survivors of any removals), and BMesh operators that resolve a choice
    /// by "the first face around this vertex" read it back. Neither survives a
    /// topology-only comparison of the mesh, so an order-sensitive caller has to
    /// read them directly.
    pub fn bms_vert_disk_edges(
        v: *mut BMVert,
        out_edges: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// bmesh: `f->mat_nr`. Returns the face's material-slot index.
    pub fn bms_face_get_mat_nr(f: *const BMFace) -> std::os::raw::c_short;

    /// bmesh: `f->mat_nr = mat_nr`. Writes the face's material-slot index.
    pub fn bms_face_set_mat_nr(f: *mut BMFace, mat_nr: std::os::raw::c_short);

    // High-level wrappers.

    /// bmesh: `BM_edge_rotate` with `check_flag = 0`.
    pub fn bms_edge_rotate(bm: *mut BMesh, e: *mut BMEdge, ccw: bool) -> *mut BMEdge;

    /// bmesh: `BM_faces_join` with `do_del=true`, reporting any double but
    /// discarding it. Joins N faces into one. Equivalent to calling
    /// `bms_faces_join_ex` with `do_del = true` and a non-null `r_double`
    /// whose value is ignored.
    pub fn bms_faces_join(bm: *mut BMesh, faces: *mut *mut BMFace, totface: c_int) -> *mut BMFace;

    /// bmesh: `BM_faces_join`. Joins the `totface` faces pointed to by `faces`
    /// into one face and returns it; returns null if the region is not joinable,
    /// leaving the mesh untouched.
    ///
    /// `do_del = true` deletes the region's interior edges and buried verts (the
    /// input faces die with them); `do_del = false` kills each input face by name
    /// and leaves those edges and verts behind, as wire edges and loose verts
    /// inside the joined face.
    ///
    /// `r_double` may be null, which asks for the reuse behaviour: a pre-existing
    /// face coincident with the join is returned in place of a new one. When it is
    /// non-null it must point to a writable `*mut BMFace`, which is overwritten
    /// with the coincident face if one was found and with null otherwise —
    /// including when the join fails. A reported double is left in the mesh; it is
    /// the caller's job to resolve the two coincident faces.
    ///
    /// All pointers must be valid for the given mesh; `faces` must address at
    /// least `totface` face pointers.
    pub fn bms_faces_join_ex(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        totface: c_int,
        do_del: bool,
        r_double: *mut *mut BMFace,
    ) -> *mut BMFace;

    /// bmesh: `BM_edge_collapse`. Collapses an edge by killing one of its
    /// vertices; the other endpoint absorbs all of v_kill's other edges.
    pub fn bms_edge_collapse(
        bm: *mut BMesh,
        e_kill: *mut BMEdge,
        v_kill: *mut BMVert,
    ) -> *mut BMVert;

    /// bmesh: `bmesh_kernel_vert_separate`. Returns the number of resulting
    /// vertices (input + newly-created fans). If `out_verts` non-null and
    /// `out_verts_cap >= return-value`, fills `out_verts` with the resulting
    /// vertex pointers (first = input `v`).
    pub fn bms_vert_separate(
        bm: *mut BMesh,
        v: *mut BMVert,
        out_verts: *mut *mut BMVert,
        out_verts_cap: c_int,
    ) -> c_int;

    /// bmesh: `bmesh_kernel_unglue_region_make_vert`. Peels the corner at
    /// `l_sep` away from its vertex's fan, creating a new vertex for it.
    pub fn bms_unglue_region_make_vert(bm: *mut BMesh, l_sep: *mut BMLoop) -> *mut BMVert;

    // ---- Phase M: subdivision basics ----

    /// bmesh: `BM_edge_split`. Parameterized split — new vertex at
    /// `lerp(v.co, other_endpoint.co, fac)`. If `r_e` is non-null, writes
    /// the new edge (the half adjacent to `v`) into it.
    pub fn bms_edge_split(
        bm: *mut BMesh,
        e: *mut BMEdge,
        v: *mut BMVert,
        fac: f32,
        r_e: *mut *mut BMEdge,
    ) -> *mut BMVert;

    /// bmesh: `BM_edge_split_n`. Uniformly subdivides into `numcuts + 1`
    /// segments; writes the `numcuts` new vertex pointers into `r_varr`.
    /// Returns the count actually written.
    pub fn bms_edge_split_n(
        bm: *mut BMesh,
        e: *mut BMEdge,
        numcuts: c_int,
        r_varr: *mut *mut BMVert,
    ) -> c_int;

    /// bmesh: `BM_face_split_n` with loop lookup by vertex. `cos` is a
    /// `n * 3` float buffer (positions for intermediate vertices). Returns
    /// the new face on success, null on failure.
    pub fn bms_face_split_n(
        bm: *mut BMesh,
        face: *mut BMFace,
        v1: *mut BMVert,
        v2: *mut BMVert,
        cos: *mut f32,
        n: c_int,
    ) -> *mut BMFace;

    /// Like `BM_face_poke` with offset=0: insert a centre vertex at the
    /// face's median position and fan-triangulate. Hand-composed in the
    /// shim because the bmesh tools/ tree isn't vendored. Equivalent to
    /// `bms_face_poke_mode(bm, face, 0)`. Returns the new centre vertex, or
    /// null if the face has fewer than 3 corners (or exceeds the internal
    /// ngon capacity).
    pub fn bms_face_poke(bm: *mut BMesh, face: *mut BMFace) -> *mut BMVert;

    /// Like [`bms_face_poke`], but selects the poke centre formula via
    /// `center_mode` (ordering matches the poke BMOP's `eCenterMode`):
    /// `0` = MEAN (uniform centroid), `1` = BOUNDS (axis-aligned bbox
    /// centre), `2` = MEAN_WEIGHTED (edge-length-weighted centroid, falling
    /// back to MEAN when the total weight is non-positive). Any other value
    /// behaves as MEAN. Only the centre position differs between modes; the
    /// fan-triangulation and customdata interpolation are identical. Returns
    /// the new centre vertex, or null if the face has fewer than 3 corners
    /// (or exceeds the internal ngon capacity).
    pub fn bms_face_poke_mode(
        bm: *mut BMesh,
        face: *mut BMFace,
        center_mode: c_int,
    ) -> *mut BMVert;

    /// Like [`bms_face_poke_mode`], but additionally lifts the new centre
    /// vertex along the source face's normal. `center_mode` selects the centre
    /// formula exactly as in [`bms_face_poke_mode`]. The lift applied to the
    /// centre vertex is `face_normal * offset * scale`, where `scale` is the
    /// arithmetic mean of the corner-to-centre distances when
    /// `use_relative_offset` is `true`, and `1.0` otherwise; it is applied
    /// after customdata interpolation, so interpolation sees the un-lifted
    /// position. Returns the new centre vertex, or null if the face has fewer
    /// than 3 corners (or exceeds the internal ngon capacity).
    pub fn bms_face_poke_offset(
        bm: *mut BMesh,
        face: *mut BMFace,
        center_mode: c_int,
        offset: f32,
        use_relative_offset: bool,
    ) -> *mut BMVert;

    /// As [`bms_face_poke_offset`], with identical parameters and return
    /// value, except that the source face's normal is not recomputed before
    /// the lift reads it: [`bms_face_poke_offset`] refreshes it first, whereas
    /// this entry lifts along the normal exactly as stored on `face`. Callers
    /// wanting a meaningful lift must ensure that stored normal is up to date.
    pub fn bms_face_poke_offset_stored_normals(
        bm: *mut BMesh,
        face: *mut BMFace,
        center_mode: c_int,
        offset: f32,
        use_relative_offset: bool,
    ) -> *mut BMVert;

    /// bmesh: `BM_vert_dissolve`. Returns true on success, false if the
    /// vertex's topology is unsupported (and the mesh is left unchanged).
    pub fn bms_vert_dissolve(bm: *mut BMesh, v: *mut BMVert) -> bool;

    /// Marks each input face with `BM_ELEM_TAG`, then invokes BMesh's
    /// `extrude_face_region` operator.
    ///
    /// `use_keep_orig` is passed as `false`, but with only faces in `geom` the
    /// operator deletes nothing: it keeps the input faces, flipped, and builds
    /// the walls beside them. This wrapper then kills every input face with
    /// `BM_face_kill`, so the duplicates replace the originals. The walls keep
    /// whatever they took from the flipped originals while those existed. The
    /// pointers in `faces` dangle after a successful call. Nothing is killed
    /// when the operator rejects the input.
    ///
    /// `use_normal_flip` is forwarded to the operator; when `true` it reverses
    /// the winding of the side (wall) faces built between the original boundary
    /// and the lifted duplicate.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_face_region_ex(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_normal_flip: bool,
    ) -> bool;

    /// Convenience wrapper for [`bms_extrude_face_region_ex`] with
    /// `use_normal_flip = false`. Kills the input faces after the op the same
    /// way, so the pointers in `faces` dangle after a successful call.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_face_region(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// Extrudes a region of faces while forwarding the operator's
    /// `edges_exclude` set.
    ///
    /// `faces` points to `faces_len` `*mut BMFace`; each is passed as the
    /// operator's `geom` input. `edges_exclude` points to `edges_exclude_len`
    /// `*mut BMEdge` inserted into the operator's `edges_exclude` mapping slot;
    /// it may be null when `edges_exclude_len == 0` to request no exclusions.
    /// `use_keep_orig` and `use_normal_flip` are forwarded to the operator.
    ///
    /// Only faces are passed as `geom`, so the operator deletes nothing
    /// whatever `use_keep_orig` says: the input faces stay, flipped, beside
    /// the new walls. Unlike [`bms_extrude_face_region_ex`], this wrapper does
    /// not kill the input faces after the op.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements and `edges_exclude` valid for `edges_exclude_len` elements
    /// (or null when the length is zero). All referenced elements must belong
    /// to `bm`.
    pub fn bms_extrude_face_region_exclude(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        edges_exclude: *mut *mut BMEdge,
        edges_exclude_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
    ) -> bool;

    /// Extrudes over the operator's native mixed `geom` element buffer.
    ///
    /// `geom` is a type-erased element buffer (the `%eb` slot format): a
    /// pointer to `geom_len` [`BMHeader`] pointers that may freely mix
    /// vert / edge / face pointers in a single call (the header is the
    /// first field of every element, so each may be cast to `*mut BMHeader`).
    /// The operator routes each element kind on its own: faces drive a
    /// connected region extrude, edges build edge-only walls, and loose
    /// verts spawn a connecting wire edge to their lifted duplicate.
    ///
    /// `edges_exclude` points to `edges_exclude_len` `*mut BMEdge` inserted
    /// into the operator's `edges_exclude` mapping slot; it may be null when
    /// `edges_exclude_len == 0` to request no exclusions. `use_keep_orig`
    /// and `use_normal_flip` are forwarded verbatim.
    ///
    /// No input elements are killed after the op; deletion of
    /// selection-interior originals is left to BMesh, so loose verts and
    /// wire edges (which have no interior) are preserved.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `geom` must be valid for `geom_len`
    /// elements and `edges_exclude` valid for `edges_exclude_len` elements
    /// (or null when the length is zero). All referenced elements must
    /// belong to `bm`.
    pub fn bms_extrude_face_region_geom(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        edges_exclude: *mut *mut BMEdge,
        edges_exclude_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
    ) -> bool;

    /// Capturing variant of [`bms_extrude_face_region_geom`] that reads back
    /// the operator's `geom.out` output slot.
    ///
    /// The inputs (`bm`, `geom`, `geom_len`, `edges_exclude`,
    /// `edges_exclude_len`, `use_keep_orig`, `use_normal_flip`) behave exactly
    /// as for [`bms_extrude_face_region_geom`]. After execution, the operator's
    /// `geom.out` slot holds the full set of geometry the extrude produced: a
    /// mixed element buffer of verts, edges, and faces. Each element is
    /// returned type-erased as a `*mut BMHeader` (the header is the first field
    /// of every element, so it may be cast back to the concrete kind by reading
    /// its `htype`).
    ///
    /// Up to `out_cap` pointers are written into the caller-allocated `out_buf`.
    /// The return value is the total `geom.out` element count, which may exceed
    /// `out_cap`; in that case `out_buf` holds the first `out_cap` elements and
    /// the caller may re-query with a larger buffer. Returns `-1` if the
    /// operator rejected the input (no output is written in that case).
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `geom` must be valid for `geom_len`
    /// elements and `edges_exclude` valid for `edges_exclude_len` elements
    /// (or null when the length is zero). All referenced elements must belong
    /// to `bm`. `out_buf` must be valid for at least `out_cap` `*mut BMHeader`
    /// writes (or null when `out_cap == 0`).
    pub fn bms_extrude_face_region_geom_out(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        edges_exclude: *mut *mut BMEdge,
        edges_exclude_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Runs the `extrude_face_region` operator with every input slot except
    /// `use_select_history` exposed, and reads back its `geom.out` slot.
    ///
    /// `geom` and `edges_exclude` behave as for
    /// [`bms_extrude_face_region_geom_out`]. `use_keep_orig`,
    /// `use_normal_flip`, `use_normal_from_adjacent`,
    /// `use_dissolve_ortho_edges` and `skip_input_flip` are forwarded verbatim
    /// to the operator slots of the same names. Every face normal in `bm` is
    /// recomputed before the operator runs, because the dissolve-ortho pass
    /// reads cached face normals. Nothing is killed or edited after the
    /// operator returns.
    ///
    /// Up to `out_cap` `geom.out` pointers are written into `out_buf`; `out_buf`
    /// may be null, in which case nothing is written. Returns the total
    /// `geom.out` element count (which may exceed `out_cap`), or `-1` if the
    /// operator rejected the input (no output is written in that case).
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `geom` must be valid for `geom_len`
    /// elements and `edges_exclude` valid for `edges_exclude_len` elements
    /// (or null when the length is zero). All referenced elements must belong
    /// to `bm`. A non-null `out_buf` must be valid for at least `out_cap`
    /// `*mut BMHeader` writes.
    pub fn bms_extrude_face_region_full(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        edges_exclude: *mut *mut BMEdge,
        edges_exclude_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
        use_normal_from_adjacent: bool,
        use_dissolve_ortho_edges: bool,
        skip_input_flip: bool,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Solidifies (offsets) a marked face region.
    ///
    /// `geom` points to `geom_len` `*mut BMHeader` that may freely mix
    /// vert / edge / face pointers in one call. The operator offsets the
    /// marked face region along smoothed per-vertex normals by `thickness`
    /// and stitches a rim of wall faces between the original boundary and the
    /// offset duplicate.
    ///
    /// Returns `false` if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `geom` must be valid for `geom_len`
    /// elements. All referenced elements must belong to `bm`.
    pub fn bms_solidify(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        thickness: f32,
    ) -> bool;

    /// Capturing variant of [`bms_solidify`] that reads back the operator's
    /// `geom.out` output slot.
    ///
    /// The inputs (`bm`, `geom`, `geom_len`, `thickness`) behave exactly as for
    /// [`bms_solidify`]. After execution, the operator's `geom.out` slot holds
    /// the full set of geometry the operation produced: a mixed element buffer
    /// of verts, edges, and faces. Each element is returned type-erased as a
    /// `*mut BMHeader` (the header is the first field of every element, so it
    /// may be cast back to the concrete kind by reading its `htype`).
    ///
    /// Up to `out_cap` pointers are written into the caller-allocated `out_buf`.
    /// The return value is the total `geom.out` element count, which may exceed
    /// `out_cap`; in that case `out_buf` holds the first `out_cap` elements and
    /// the caller may re-query with a larger buffer. Returns `-1` if the
    /// operator rejected the input (no output is written in that case).
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `geom` must be valid for `geom_len`
    /// elements. All referenced elements must belong to `bm`. `out_buf` must be
    /// valid for at least `out_cap` `*mut BMHeader` writes (or null when
    /// `out_cap == 0`).
    pub fn bms_solidify_out(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        thickness: f32,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Wireframes a marked face region, replacing each face with a frame of
    /// strut faces.
    ///
    /// `faces` points to `faces_len` `*mut BMHeader` face pointers passed as
    /// the operator's `faces` input. `thickness` and `offset` control the
    /// inset distance and shift of the struts. `use_replace`, `use_boundary`,
    /// `use_even_offset`, `use_relative_offset`, and `use_crease` toggle the
    /// corresponding operator behaviours; `crease_weight` and `material_offset`
    /// are forwarded to their slots.
    ///
    /// Returns `false` if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements. All referenced elements must belong to `bm`.
    pub fn bms_wireframe(
        bm: *mut BMesh,
        faces: *mut *mut BMHeader,
        faces_len: c_int,
        thickness: f32,
        offset: f32,
        use_replace: bool,
        use_boundary: bool,
        use_even_offset: bool,
        use_relative_offset: bool,
        use_crease: bool,
        crease_weight: f32,
        material_offset: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_wireframe`] that reads back the operator's
    /// `faces.out` output slot.
    ///
    /// The inputs behave exactly as for [`bms_wireframe`]. After execution, the
    /// operator's `faces.out` slot holds the generated strut faces. Each is
    /// returned type-erased as a `*mut BMHeader` (the header is the first field
    /// of every element).
    ///
    /// Up to `out_cap` pointers are written into the caller-allocated
    /// `out_buf`. The return value is the total `faces.out` element count, which
    /// may exceed `out_cap`; in that case `out_buf` holds the first `out_cap`
    /// elements and the caller may re-query with a larger buffer. Returns `-1`
    /// if the operator rejected the input (no output is written in that case).
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements. All referenced elements must belong to `bm`. `out_buf` must be
    /// valid for at least `out_cap` `*mut BMHeader` writes (or null when
    /// `out_cap == 0`).
    pub fn bms_wireframe_out(
        bm: *mut BMesh,
        faces: *mut *mut BMHeader,
        faces_len: c_int,
        thickness: f32,
        offset: f32,
        use_replace: bool,
        use_boundary: bool,
        use_even_offset: bool,
        use_relative_offset: bool,
        use_crease: bool,
        crease_weight: f32,
        material_offset: c_int,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Extrudes a region of faces while forwarding the operator's
    /// `use_normal_from_adjacent` slot.
    ///
    /// `faces` points to `faces_len` `*mut BMFace`; each is passed as the
    /// operator's `geom` input. `use_keep_orig`, `use_normal_flip`, and
    /// `use_normal_from_adjacent` are forwarded to the operator. When
    /// `use_normal_from_adjacent` is `true`, the side (wall) faces take their
    /// orientation from geometry adjacent to the extruded region rather than
    /// from the region's own averaged normal.
    ///
    /// Only faces are passed as `geom`, so the operator deletes nothing
    /// whatever `use_keep_orig` says: the input faces stay, flipped, beside
    /// the new walls. Unlike [`bms_extrude_face_region_ex`], this wrapper does
    /// not kill the input faces after the op.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements and all referenced faces must belong to `bm`.
    pub fn bms_extrude_face_region_normal_from_adjacent(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
        use_normal_from_adjacent: bool,
    ) -> bool;

    /// Extrude a region of faces, forwarding the operator's
    /// `use_dissolve_ortho_edges` slot. Refreshes face normals, then tags the
    /// full closure of each input face -- the face plus its edges and verts --
    /// with `BM_ELEM_TAG` and passes them as the operator's `geom` input. The
    /// region's edges must be in `geom` for the dissolve pass to run: the
    /// operator only treats a region edge as a dissolve candidate after it has
    /// deleted the original it lifted off, which it does only when the region's
    /// edges are present in `geom`. When `use_dissolve_ortho_edges` is true,
    /// side (wall) faces that end up lying in the plane of the extruded region
    /// are dissolved back into the surround, and the verts left as edge-pairs by
    /// those merges are collapsed. `use_keep_orig` and `use_normal_flip` are
    /// forwarded too; the dissolve pass only has effect when originals are
    /// deleted, i.e. `use_keep_orig == false`. No originals are killed by this
    /// wrapper itself.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements and all referenced faces must belong to `bm`.
    pub fn bms_extrude_face_region_dissolve_ortho(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_keep_orig: bool,
        use_normal_flip: bool,
        use_dissolve_ortho_edges: bool,
    ) -> bool;

    /// Extrude a region of faces, forwarding the operator's `skip_input_flip`
    /// slot alongside `use_keep_orig`. Tags each input face with `BM_ELEM_TAG`
    /// and passes them as the operator's `geom` input.
    ///
    /// Only faces are passed as `geom`, so the operator deletes nothing
    /// whatever `use_keep_orig` says, and it reverses the winding of every
    /// retained input face unless `skip_input_flip` is set. The flag therefore
    /// takes effect with either `use_keep_orig` value. Both booleans are
    /// forwarded verbatim; `use_normal_flip` is left at its operator default.
    /// No input faces are killed by this wrapper.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements and all referenced faces must belong to `bm`.
    pub fn bms_extrude_face_region_skip_input_flip(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_keep_orig: bool,
        skip_input_flip: bool,
    ) -> bool;

    /// Marks each input face with `BM_ELEM_TAG`, then invokes BMesh's
    /// `extrude_discrete_faces` operator. Each face is extruded individually,
    /// so two formerly-adjacent input faces split apart along their shared
    /// edge rather than lifting as one connected region.
    ///
    /// The operator deletes the original faces internally (keeping their
    /// edges/verts as wall bottoms), so every input face is replaced by its
    /// lifted duplicate.
    ///
    /// `use_normal_flip` is forwarded to the operator; when `true` it reverses
    /// the winding of the side (wall) faces.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_discrete_faces_ex(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_normal_flip: bool,
    ) -> bool;

    /// Convenience wrapper for [`bms_extrude_discrete_faces_ex`] with
    /// `use_normal_flip = false`.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_discrete_faces(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// Marks each input edge with `BM_ELEM_TAG`, then invokes BMesh's
    /// `extrude_edge_only` operator. Each input edge gains one wall quad
    /// spanning the original edge and its lifted duplicate; a contiguous strip
    /// of input edges produces a continuous ribbon sharing vertical edges
    /// between adjacent walls.
    ///
    /// The originals are kept in place (no post-op kill), so input edges, verts
    /// and faces remain valid after the call.
    ///
    /// `use_normal_flip` is forwarded to the operator; when `true` it reverses
    /// the winding of each wall quad.
    ///
    /// `edges` must point to `edges_len` valid `*mut BMEdge` belonging to `bm`.
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_edge_only_ex(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_normal_flip: bool,
    ) -> bool;

    /// Convenience wrapper for [`bms_extrude_edge_only_ex`] with
    /// `use_normal_flip = false`.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_edge_only(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
    ) -> bool;

    /// Marks each input vert with `BM_ELEM_TAG`, then invokes BMesh's
    /// `extrude_vert_indiv` operator. For each input vert a duplicate vert is
    /// created at the same position and a fresh wire edge connects the original
    /// to the duplicate.
    ///
    /// The operation is purely additive: the original verts are never deleted
    /// (no post-op kill), so the input verts remain valid after the call. The
    /// caller is responsible for displacing the new verts after the call.
    ///
    /// `verts` must point to `verts_len` valid `*mut BMVert` belonging to `bm`.
    /// Returns false if the operator rejected the input.
    pub fn bms_extrude_vert_indiv(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
    ) -> bool;

    /// Runs BMesh's `extrude_edge_only` operator on exactly the edges in
    /// `edges`, and reads back its `geom.out` slot.
    ///
    /// Unlike [`bms_extrude_edge_only_ex`], the input slot is filled straight
    /// from the array (in array order) rather than from a tag selection, so
    /// hidden edges are extruded too. No element is tagged, killed or edited
    /// around the operator. `use_normal_flip` is forwarded verbatim.
    ///
    /// Up to `out_cap` `geom.out` pointers (the duplicated edges and verts
    /// plus the wall quads, mixed) are written into `out_buf`, which may be
    /// null. Returns the total `geom.out` count (which may exceed `out_cap`),
    /// or `-1` if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh and `edges` valid for `edges_len` elements
    /// belonging to `bm`. A non-null `out_buf` must be valid for at least
    /// `out_cap` `*mut BMHeader` writes.
    pub fn bms_extrude_edge_only_list(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_normal_flip: bool,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Runs BMesh's `extrude_discrete_faces` operator on exactly the faces in
    /// `faces`, and reads back its `faces.out` slot.
    ///
    /// Unlike [`bms_extrude_discrete_faces_ex`], the input slot is filled
    /// straight from the array (in array order) rather than from a tag
    /// selection, so hidden faces are extruded too. `use_normal_flip` is
    /// forwarded verbatim. The operator deletes every input face, so the
    /// pointers in `faces` dangle after the call.
    ///
    /// Up to `out_cap` `faces.out` pointers (one lifted duplicate per input
    /// face) are written into `out_buf`, which may be null. Returns the total
    /// `faces.out` count (which may exceed `out_cap`), or `-1` if the operator
    /// rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh and `faces` valid for `faces_len` elements
    /// belonging to `bm`. A non-null `out_buf` must be valid for at least
    /// `out_cap` `*mut BMFace` writes.
    pub fn bms_extrude_discrete_faces_list(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_normal_flip: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Runs BMesh's `extrude_vert_indiv` operator on exactly the verts in
    /// `verts`, and reads back its `verts.out` and `edges.out` slots.
    ///
    /// Unlike [`bms_extrude_vert_indiv`], the input slot is filled straight
    /// from the array (in array order) rather than from a tag selection, so
    /// hidden verts are extruded too. The operator makes one vert and one wire
    /// edge per input entry, so both slots hold the same count.
    ///
    /// Up to `out_verts_cap` new verts are written into `out_verts` and up to
    /// `out_edges_cap` new edges into `out_edges`; either buffer may be null.
    /// Returns the total `verts.out` count (which may exceed the capacities),
    /// or `-1` if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh and `verts` valid for `verts_len` elements
    /// belonging to `bm`. Non-null output buffers must be valid for their
    /// stated capacities.
    pub fn bms_extrude_vert_indiv_list(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        out_verts: *mut *mut BMVert,
        out_verts_cap: c_int,
        out_edges: *mut *mut BMEdge,
        out_edges_cap: c_int,
    ) -> c_int;

    /// Drives BMesh's `spin` operator (rotate-extrude / lathe), sweeping the
    /// mixed-element `geom` buffer through `angle` radians in `steps` slices
    /// about `axis` passing through `cent`. `dvec` adds a per-step screw
    /// translation; pass null for a pure rotation. `use_merge` welds the first
    /// and last rings on a full 360 degree sweep, `use_normal_flip` reverses
    /// the generated face winding, and `use_duplicate` copies the input per
    /// step instead of extruding it.
    ///
    /// `geom` must point to `geom_len` valid `*mut BMHeader` belonging to `bm`.
    /// `cent`, `axis` and `dvec` are each `*const f32` to 3 floats (`dvec` may
    /// be null). `space` is the coordinate-frame matrix in which `cent`, `axis`,
    /// the rotation and `dvec` are interpreted: a `*const f32` to 16 contiguous
    /// floats in Blender's `float[4][4]` column-major order
    /// (`space[col * 4 + row]`). Pass null for world/identity space, which
    /// reproduces a plain world-space spin. The operator's `geom_last.out` slot
    /// is written into `out_geom_last` up to `out_geom_last_cap` entries; the
    /// buffer is overwritten in place. Returns the total `geom_last.out` count
    /// (which may exceed the capacity), or -1 if the operator rejected the input.
    pub fn bms_spin(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        cent: *const f32,
        axis: *const f32,
        dvec: *const f32,
        angle: f32,
        steps: c_int,
        use_merge: bool,
        use_normal_flip: bool,
        use_duplicate: bool,
        space: *const f32,
        out_geom_last: *mut *mut BMHeader,
        out_geom_last_cap: c_int,
    ) -> c_int;

    /// Marks each input face with `BM_ELEM_TAG`, then invokes BMesh's
    /// `inset_region` operator. Every parameter the operator exposes is
    /// forwarded explicitly so A/B tests can pin each parameter axis.
    ///
    /// `faces_exclude` may be null with `faces_exclude_len = 0` when no
    /// exclusion list is needed; the operator itself only consults it when
    /// `use_outset` is true.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_inset_region(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        use_boundary: bool,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        use_edge_rail: bool,
        use_outset: bool,
        thickness: f32,
        depth: f32,
    ) -> bool;

    /// Capturing variant of [`bms_inset_region`]: runs the same
    /// `inset_region` operator with the same parameter list, then copies the
    /// operator's `faces.out` slot (the ring of wall faces created around the
    /// inset region) into the caller-allocated `out_buf`.
    ///
    /// `out_buf` must be valid for `out_cap` `*mut BMFace` slots; up to
    /// `min(total, out_cap)` pointers are written in the slot's emit order.
    /// The buffer is overwritten in place. `out_buf` may be null only when
    /// `out_cap == 0`, in which case the operator still runs and the count is
    /// returned for sizing.
    ///
    /// Returns the total `faces.out` count (which may exceed `out_cap` when
    /// the buffer was undersized), or `-1` if the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements and `faces_exclude` valid for `faces_exclude_len` elements
    /// (or null when that length is zero); all referenced faces must belong
    /// to `bm`. `out_buf` must be valid for `out_cap` writes (or null when
    /// `out_cap == 0`).
    pub fn bms_inset_region_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        use_boundary: bool,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        use_edge_rail: bool,
        use_outset: bool,
        thickness: f32,
        depth: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// As [`bms_inset_region_out`], with identical parameters, outputs and
    /// return value, except that no normal update precedes the operator:
    /// [`bms_inset_region_out`] recomputes every face normal first, whereas
    /// this entry runs the operator on the face and vertex normals exactly as
    /// stored on `bm`. Whatever the operator itself does to normals is
    /// unchanged. Callers wanting meaningful offsets must ensure the stored
    /// normals are up to date.
    ///
    /// # Safety
    ///
    /// Same requirements as [`bms_inset_region_out`].
    pub fn bms_inset_region_out_stored_normals(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        use_boundary: bool,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        use_edge_rail: bool,
        use_outset: bool,
        thickness: f32,
        depth: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Marks each input face with `BM_ELEM_TAG`, then invokes BMesh's
    /// `inset_individual` operator. Each face is inset in its own plane,
    /// independently of its neighbours.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_inset_individual(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        thickness: f32,
        depth: f32,
    ) -> bool;

    /// Capturing variant of [`bms_inset_individual`]: runs the same operator
    /// with the same parameters, but also copies the operator's `faces.out`
    /// slot (the newly-created inset wall faces) into `out_buf`.
    ///
    /// Returns the *total* `faces.out` count produced by the operator (which
    /// may exceed `out_cap`, indicating the buffer was undersized), or `-1` if
    /// the operator rejected the input.
    ///
    /// # Safety
    ///
    /// `bm` must be a valid mesh. `faces` must be valid for `faces_len`
    /// elements, all belonging to `bm`. `out_buf` must be valid for `out_cap`
    /// writes (or null when `out_cap == 0`).
    pub fn bms_inset_individual_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        thickness: f32,
        depth: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// As [`bms_inset_individual_out`], with identical parameters, outputs
    /// and return value, except that no normal update precedes the operator:
    /// [`bms_inset_individual_out`] recomputes every face normal first,
    /// whereas this entry runs the operator on the face and vertex normals
    /// exactly as stored on `bm`. Whatever the operator itself does to
    /// normals is unchanged. Callers wanting meaningful offsets must ensure
    /// the stored normals are up to date.
    ///
    /// # Safety
    ///
    /// Same requirements as [`bms_inset_individual_out`].
    pub fn bms_inset_individual_out_stored_normals(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_even_offset: bool,
        use_interpolate: bool,
        use_relative_offset: bool,
        thickness: f32,
        depth: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Bevel the supplied verts / edges / faces via BMesh's `bevel` BMOP.
    ///
    /// `geom` is a mixed element buffer of `*mut BMVert` / `*mut BMEdge` /
    /// `*mut BMFace` type-erased to `*mut BMHeader`, of length `geom_len`.
    /// The buffer is read but not modified; the operator flushes it into
    /// element tags internally. Only manifold edges (and the verts incident
    /// to them) are beveled — non-manifold edges in `geom` are ignored.
    ///
    /// Integer enum parameters use the operator's 0-based enum values:
    ///
    /// - `offset_type`: OFFSET=0, WIDTH=1, DEPTH=2, PERCENT=3, ABSOLUTE=4
    /// - `profile_type`: SUPERELLIPSE=0, CUSTOM=1
    /// - `affect`: VERTICES=0, EDGES=1
    /// - `face_strength_mode`: NONE=0, NEW=1, AFFECTED=2, ALL=3
    /// - `miter_outer` / `miter_inner`: SHARP=0, PATCH=1, ARC=2
    /// - `vmesh_method`: ADJ=0, CUTOFF=1
    ///
    /// `material` is a material-slot index, or `-1` to inherit from adjacent
    /// faces. The operator is a no-op when `offset <= 0.0`. Output geometry is
    /// mutated in place; re-read the mesh to observe the result.
    ///
    /// Returns false if the operator rejected the input.
    ///
    /// # Safety
    /// `bm` must be a valid mesh and `geom` must point to `geom_len` valid
    /// element pointers belonging to `bm`.
    pub fn bms_bevel(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        offset: f32,
        offset_type: c_int,
        segments: c_int,
        profile: f32,
        profile_type: c_int,
        affect: c_int,
        clamp_overlap: bool,
        material: c_int,
        loop_slide: bool,
        mark_seam: bool,
        mark_sharp: bool,
        harden_normals: bool,
        face_strength_mode: c_int,
        miter_outer: c_int,
        miter_inner: c_int,
        spread: f32,
        vmesh_method: c_int,
    ) -> bool;

    /// Bevel as [`bms_bevel`], but with the per-element bevel-weight gate
    /// enabled. The parameter surface and element-buffer semantics match
    /// [`bms_bevel`] exactly; the difference is that the named float
    /// customdata layers `"bevel_weight_vert"` (vertex domain) and
    /// `"bevel_weight_edge"` (edge domain) locally scale the resolved offset
    /// (`effective_offset = resolved_offset * weight`).
    ///
    /// The caller must create and populate those layers before calling — add
    /// them with [`bms_layer_add_named`] (domain `0`/`1`, type `CD_PROP_FLOAT`)
    /// and write per-element values with [`bms_elem_set_float`]. A domain whose
    /// layer is absent contributes a zero weight (its geometry gets no offset).
    ///
    /// Returns false only if the underlying entry could not run; the
    /// `offset <= 0.0` case returns true as a no-op. Output geometry is mutated
    /// in place.
    ///
    /// # Safety
    /// `bm` must be a valid mesh and `geom` must point to `geom_len` valid
    /// element pointers belonging to `bm`.
    pub fn bms_bevel_weighted(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        offset: f32,
        offset_type: c_int,
        segments: c_int,
        profile: f32,
        profile_type: c_int,
        affect: c_int,
        clamp_overlap: bool,
        material: c_int,
        loop_slide: bool,
        mark_seam: bool,
        mark_sharp: bool,
        harden_normals: bool,
        face_strength_mode: c_int,
        miter_outer: c_int,
        miter_inner: c_int,
        spread: f32,
        vmesh_method: c_int,
    ) -> bool;

    /// Bevel as [`bms_bevel`], but with `profile_type` forced to CUSTOM and
    /// the supplied `custom_profile` driving the segment shape.
    /// `custom_profile` must be a live pointer from one of the
    /// `bms_curveprofile_new_*` constructors; the bevel refreshes the
    /// profile's internal sample table itself, so no prior
    /// [`bms_curveprofile_init`] is required.
    ///
    /// `profile` is the superellipse shape factor and is forwarded verbatim;
    /// callers should keep it within `0.0..=1.0` (0.0 square-in, 0.5 circular,
    /// 1.0 square-out), as values outside that range are not clamped. On this
    /// path it does not shape the bevel's own segments — the curve does — but
    /// it still drives the sub-paths that read it directly, most notably the
    /// miter chain spacing when `miter_outer` / `miter_inner` are non-sharp.
    /// Pass `0.5` for a result governed purely by the custom curve.
    ///
    /// Returns false only if the underlying entry could not run; the
    /// `offset <= 0.0` case returns true as a no-op. Output geometry is mutated
    /// in place.
    ///
    /// # Safety
    /// `bm` must be a valid mesh, `geom` must point to `geom_len` valid element
    /// pointers belonging to `bm`, and `custom_profile` must be a valid,
    /// non-freed profile pointer.
    pub fn bms_bevel_custom_profile(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        offset: f32,
        offset_type: c_int,
        segments: c_int,
        profile: f32,
        custom_profile: *const CurveProfile,
        affect: c_int,
        clamp_overlap: bool,
        material: c_int,
        loop_slide: bool,
        mark_seam: bool,
        mark_sharp: bool,
        harden_normals: bool,
        face_strength_mode: c_int,
        miter_outer: c_int,
        miter_inner: c_int,
        spread: f32,
        vmesh_method: c_int,
    ) -> bool;
}

// ---- Curve profiles (custom bevel profile) ----

unsafe extern "C" {
    /// Allocate a curve profile from a built-in preset and return an owning
    /// pointer (release with [`bms_curveprofile_free`]). `preset` selects the
    /// control-point layout: LINE=0, SUPPORTS=1, CORNICE=2, CROWN=3, STEPS=4.
    /// The SUPPORTS and STEPS presets derive their point count from the segment
    /// count, so call [`bms_curveprofile_init`] before reading samples back.
    pub fn bms_curveprofile_new_preset(preset: c_int) -> *mut CurveProfile;

    /// Allocate a curve profile from `n` explicit control points and return an
    /// owning pointer (release with [`bms_curveprofile_free`]). `xy` points to
    /// `n` `(x, y)` pairs (length `2 * n`); `h1` and `h2` hold the per-point
    /// incoming / outgoing handle types (length `n` each), using the handle
    /// enum FREE=0, AUTO=1, VECT=2, ALIGN=3. Requires `n >= 2`.
    ///
    /// # Safety
    /// `xy` must be valid for `2 * n` floats and `h1` / `h2` for `n` ints each.
    pub fn bms_curveprofile_new_from_points(
        xy: *const f32,
        h1: *const c_int,
        h2: *const c_int,
        n: c_int,
    ) -> *mut CurveProfile;

    /// Build the profile's sampled segment table for `segments_len` segments.
    /// Must precede [`bms_curveprofile_segment_xy`]; the table then holds
    /// `segments_len + 1` samples.
    ///
    /// # Safety
    /// `profile` must be a valid, non-freed profile pointer.
    pub fn bms_curveprofile_init(profile: *mut CurveProfile, segments_len: c_int);

    /// Release a profile allocated by the `bms_curveprofile_new_*` helpers.
    /// A null pointer is accepted and ignored.
    ///
    /// # Safety
    /// `profile` must be a pointer from a `bms_curveprofile_new_*` constructor,
    /// not previously freed.
    pub fn bms_curveprofile_free(profile: *mut CurveProfile);

    /// Read the i-th sample of the profile's segment table into `out_x` /
    /// `out_y`. Requires a prior [`bms_curveprofile_init`]; `i` must be in
    /// `0..=segments_len`. Returns false (leaving outputs untouched) if the
    /// table is absent or `i` is out of range.
    ///
    /// # Safety
    /// `profile` must be valid; `out_x` / `out_y` must be valid for one write
    /// each (or null to skip that component).
    pub fn bms_curveprofile_segment_xy(
        profile: *const CurveProfile,
        i: c_int,
        out_x: *mut f32,
        out_y: *mut f32,
    ) -> bool;

    /// Number of control points in the profile's defining path. Presets derive
    /// this from the segment count in force when the preset was built, so it is
    /// not generally `segments_len + 1`. Returns 0 for a null profile.
    ///
    /// # Safety
    /// `profile` must be a valid, non-freed profile pointer or null.
    pub fn bms_curveprofile_point_count(profile: *const CurveProfile) -> c_int;

    /// Read back the i-th control point of the profile's defining path: its
    /// position into `out_x` / `out_y` and its incoming / outgoing handle types
    /// into `out_h1` / `out_h2` (handle enum FREE=0, AUTO=1, VECT=2, ALIGN=3).
    /// Any output pointer may be null to skip that component. `i` must be in
    /// `0..bms_curveprofile_point_count()`; returns false with the outputs left
    /// untouched otherwise.
    ///
    /// # Safety
    /// `profile` must be valid; each non-null output pointer must be valid for
    /// one write.
    pub fn bms_curveprofile_point(
        profile: *const CurveProfile,
        i: c_int,
        out_x: *mut f32,
        out_y: *mut f32,
        out_h1: *mut c_int,
        out_h2: *mut c_int,
    ) -> bool;
}

unsafe extern "C" {
    /// Invoke BMesh's `dissolve_verts` BMOP on the supplied vertex set.
    /// Both BMOP slot parameters are forwarded explicitly:
    ///
    /// - `use_face_split` — split off face corners around dissolved verts
    ///   so surrounding geometry stays well-formed.
    /// - `use_boundary_tear` — split off face corners on boundary verts
    ///   instead of merging adjacent faces.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_dissolve_verts(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        use_face_split: bool,
        use_boundary_tear: bool,
    ) -> bool;

    /// Invoke BMesh's `unsubdivide` BMOP on the supplied vertex set,
    /// coarsening grid topology by `iterations` passes. The operator emits
    /// no output slot, so this only reports whether the op ran.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_unsubdivide(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        iterations: c_int,
    ) -> bool;

    /// Invoke BMesh's `dissolve_edges` BMOP on the supplied edge set. Every
    /// BMOP slot parameter is forwarded explicitly:
    ///
    /// - `use_verts` — also dissolve any vert left between exactly two
    ///   surviving edges.
    /// - `use_face_split` — split off face corners so surrounding geometry
    ///   stays well-formed.
    /// - `angle_threshold` — when `use_verts` is true, only dissolve a vert
    ///   if the angle between its remaining two edges is at most this value
    ///   (radians). Pass `std::f32::consts::PI` to disable the limit
    ///   (matches the BMOP's own default).
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_dissolve_edges(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_verts: bool,
        use_face_split: bool,
        angle_threshold: f32,
    ) -> bool;

    /// Invoke BMesh's `offset_edgeloops` BMOP on the supplied edge set,
    /// inserting a parallel edge loop on each flanked side of the input
    /// edges. The single BMOP slot parameter is forwarded explicitly:
    ///
    /// - `use_cap_endpoint` — extend the inserted loop around open
    ///   end-points of the selection.
    ///
    /// `edges` points to a buffer of `edges_len` edge pointers; the buffer
    /// is read, not modified. The operator's `edges.out` slot is not
    /// surfaced by this binding. Returns false if the operator rejected
    /// the input.
    pub fn bms_offset_edgeloops(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_cap_endpoint: bool,
    ) -> bool;

    /// As [`bms_offset_edgeloops`], but surfaces the operator's
    /// `edges.out` slot — the rail/cap edges the operator inserted —
    /// into the caller-allocated `out_edges` buffer:
    ///
    /// - `-1` on operator init failure.
    /// - `>= 0` on success: the *total* edge count the slot produced. Up
    ///   to `min(total, out_cap)` pointers are written to `out_edges` in
    ///   the slot's emit order; if `total > out_cap` the buffer was
    ///   undersized.
    ///
    /// `out_edges` may be null only when `out_cap` is zero (size-probing
    /// mode).
    pub fn bms_offset_edgeloops_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_cap_endpoint: bool,
        out_edges: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `dissolve_faces` BMOP on the supplied face set.
    /// Partitions the set into edge-adjacent connected components and merges
    /// each component into a single face. Both BMOP slot parameters are
    /// forwarded explicitly:
    ///
    /// - `use_verts` — after merging, also dissolve any vert left between
    ///   exactly two surviving edges.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_dissolve_faces(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_verts: bool,
    ) -> bool;

    /// Capturing variant of [`bms_dissolve_faces`].
    ///
    /// Runs the same `dissolve_faces` BMOP and additionally copies the
    /// operator's `region.out` slot — one face pointer per successful
    /// per-region merge — into the caller-supplied buffer `out_buf` of
    /// capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of
    ///   the non-capturing variant).
    /// - `>= 0` on success: the *total* merged-face count produced by
    ///   the operator. Up to `min(total, out_cap)` pointers are written
    ///   to `out_buf` in the slot's emit order; if `total > out_cap`
    ///   the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing
    /// mode).
    pub fn bms_dissolve_faces_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_verts: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `triangle_fill` BMOP on the supplied edge loop.
    /// Triangulates the planar region bounded by `edges`, creating fill
    /// faces and their interior edges (no new vertices) and deleting no
    /// input edge. Both BMOP bool slots are forwarded explicitly:
    ///
    /// - `use_beauty` — run the beautify pass that rotates fill edges
    ///   toward a more equilateral triangulation.
    /// - `use_dissolve` — join the fill's interior edges back into n-gons.
    ///
    /// `normal` may be null. When non-null it must point to 3 `f32`
    /// giving the fill plane normal; a null pointer (or an all-zero
    /// vector) lets the operator derive the normal from the edge loop.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging
    /// to `bm`. Returns false if the operator rejected the input.
    pub fn bms_triangle_fill(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_beauty: bool,
        use_dissolve: bool,
        normal: *const f32,
    ) -> bool;

    /// Capturing variant of [`bms_triangle_fill`].
    ///
    /// Runs the same `triangle_fill` BMOP and additionally copies the
    /// operator's `geom.out` slot — the newly-created fill edges and
    /// faces — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots. Each written pointer is a `*mut BMHeader`; inspect
    /// the element's `htype` to distinguish edges from faces.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of
    ///   the non-capturing variant).
    /// - `>= 0` on success: the *total* number of new elements produced.
    ///   Up to `min(total, out_cap)` pointers are written to `out_buf`
    ///   in the slot's emit order; if `total > out_cap` the buffer was
    ///   undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing
    /// mode).
    pub fn bms_triangle_fill_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_beauty: bool,
        use_dissolve: bool,
        normal: *const f32,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `beautify_fill` BMOP on the supplied triangle patch.
    /// Rotates the interior diagonals of the patch toward a better-shaped
    /// triangulation under a beauty metric, creating and deleting no
    /// geometry (only flipping which diagonal is present). The BMOP slots
    /// are forwarded explicitly:
    ///
    /// - `faces` — the triangle patch to operate on.
    /// - `edges` — the set of interior edges eligible to rotate.
    /// - `use_restrict_tag` — restrict rotation to edges spanning mixed
    ///   (tagged/untagged) vertices.
    /// - `method` — the beauty metric: `0` = AREA (area/perimeter), `1` =
    ///   ANGLE (dihedral angle).
    ///
    /// `faces` points to an array of `faces_len` face pointers and `edges`
    /// to an array of `edges_len` edge pointers, all belonging to `bm`.
    /// Returns false if the operator rejected the input.
    pub fn bms_beautify_fill(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_restrict_tag: bool,
        method: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_beautify_fill`].
    ///
    /// Runs the same `beautify_fill` BMOP and additionally copies the
    /// operator's `geom.out` slot — the rotated edges and their flanking
    /// faces — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots. Each written pointer is a `*mut BMHeader`; inspect
    /// the element's `htype` to distinguish edges from faces.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of elements produced. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing
    /// mode).
    pub fn bms_beautify_fill_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_restrict_tag: bool,
        method: c_int,
        out_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `edgeloop_fill` BMOP on the supplied edge set. Caps
    /// each closed loop present in `edges` with a single n-gon face — no
    /// triangulation, no new vertices, no new edges. Both BMOP slots are
    /// forwarded explicitly:
    ///
    /// - `mat_nr` — material index assigned to each created face.
    /// - `use_smooth` — set the smooth-shading flag on each created face.
    ///
    /// The operator collects each loop's vertices, walks the cycle to order
    /// them, and creates one face spanning exactly those vertices, skipping
    /// any loop whose face already exists. Multiple disjoint closed loops in
    /// a single call each receive their own n-gon. The input is rejected (no
    /// face created) unless every input edge endpoint carries exactly two
    /// input edges — i.e. the input is one or more simple closed loops.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging to
    /// `bm`; the buffer is read, not modified. The operator's `faces.out`
    /// slot is not surfaced by this binding. Returns false if the operator
    /// rejected the input.
    pub fn bms_edgeloop_fill(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
    ) -> bool;

    /// Capturing variant of [`bms_edgeloop_fill`].
    ///
    /// Runs the same `edgeloop_fill` BMOP and additionally copies the
    /// operator's `faces.out` slot — the n-gon face(s) the fill created —
    /// into the caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_edgeloop_fill_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `holes_fill` BMOP on the supplied edge set. Detects
    /// closed boundary loops spanned by `edges` and caps each with a single
    /// n-gon face. Holes whose perimeter exceeds `sides` edges are skipped;
    /// pass a large `sides` to fill every detected hole. Both BMOP slots are
    /// forwarded explicitly:
    ///
    /// - `edges` — the candidate boundary edges to consider.
    /// - `sides` — maximum hole perimeter (in edges) eligible for filling.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging to
    /// `bm`; the buffer is read, not modified. The operator's `faces.out`
    /// slot is not surfaced by this binding. Returns false if the operator
    /// rejected the input.
    pub fn bms_holes_fill(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        sides: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_holes_fill`].
    ///
    /// Runs the same `holes_fill` BMOP and additionally copies the operator's
    /// `faces.out` slot — the n-gon face(s) the fill created — into the
    /// caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_holes_fill_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        sides: c_int,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `edgenet_prepare` BMOP on the supplied edge set. Treats
    /// `edges` as an edge-net and bridges the free endpoints of open edge
    /// chains by adding one or two connecting edges; branched nets are
    /// rejected.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging to
    /// `bm`. The operator's `edges.out` slot is not surfaced by this binding.
    /// Returns false if the operator rejected the input.
    pub fn bms_edgenet_prepare(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_edgenet_prepare`].
    ///
    /// Runs the same `edgenet_prepare` BMOP and additionally copies the
    /// operator's `edges.out` slot — the connecting edge(s) the prepare
    /// created — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created edges. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_edgenet_prepare_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `edgenet_fill` BMOP on the supplied edge set. Treats
    /// `edges` as an edge-net and fills the closed regions it bounds with new
    /// faces. All four BMOP slots are forwarded explicitly:
    ///
    /// - `edges` — the edge-net to fill.
    /// - `mat_nr` — material index assigned to created faces.
    /// - `use_smooth` — smooth flag assigned to created faces.
    /// - `sides` — maximum number of sides for created faces.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging to
    /// `bm`; the buffer is read, not modified. The operator's `faces.out`
    /// slot is not surfaced by this binding. Returns false if the operator
    /// rejected the input.
    pub fn bms_edgenet_fill(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        sides: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_edgenet_fill`].
    ///
    /// Runs the same `edgenet_fill` BMOP and additionally copies the
    /// operator's `faces.out` slot — the face(s) the fill created — into the
    /// caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_edgenet_fill_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        sides: c_int,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `contextual_create` BMOP on a mixed selection — the
    /// "make the most appropriate geometry from this selection" kernel (the
    /// editor's F-key make-edge / make-face command). The `geom` slot is a
    /// type-erased [`BMHeader`] buffer that may freely mix verts, edges, and
    /// faces; the operator counts each kind and dispatches to one of several
    /// sub-behaviours: create a single edge from exactly two verts, bridge and
    /// fill an edge net or closed loop with faces, dissolve a face region, or
    /// build an n-gon over a vert cloud. Two knobs are forwarded:
    ///
    /// - `mat_nr` — material index stamped on faces this call creates.
    /// - `use_smooth` — smooth flag stamped on faces this call creates.
    ///
    /// `geom` points to an array of `geom_len` element-header pointers
    /// belonging to `bm`. The operator's `faces.out` / `edges.out` slots are
    /// not surfaced by this binding; created geometry is left on `bm`. Returns
    /// false if the operator rejected the input.
    pub fn bms_contextual_create(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
    ) -> bool;

    /// Capturing variant of [`bms_contextual_create`].
    ///
    /// Runs the same `contextual_create` BMOP and additionally copies the
    /// operator's `faces.out` slot — the face(s) this call created (empty when
    /// the dispatch produced only an edge, dissolved nothing, or was a no-op) —
    /// into the caller-supplied buffer `out_faces` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_faces` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_faces` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_contextual_create_faces_out(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        out_faces: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Edge-slot capturing variant of [`bms_contextual_create`].
    ///
    /// Runs the same `contextual_create` BMOP and copies the operator's
    /// `edges.out` slot into the caller-supplied buffer `out_edges` of capacity
    /// `out_cap` slots. Per the operator's slot contract, `edges.out` reports
    /// **only stand-alone edges** — an edge created (or reused) directly between
    /// two selected verts — and never the boundary edges of a face the dispatch
    /// built or capped. It is therefore empty for every face-making dispatch and
    /// non-empty only for the two-vert edge branch.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of edges the slot produced. Up to
    ///   `min(total, out_cap)` pointers are written to `out_edges` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_edges` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_contextual_create_edges_out(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        out_edges: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `face_attribute_fill` BMOP on the supplied face set.
    /// The `faces` are destination faces that inherit their attributes (and,
    /// optionally, winding) from their adjacent *unselected* faces. The fill
    /// is a breadth-first flood from the destination faces that border an
    /// unselected face, propagating inward so an interior destination face
    /// inherits transitively. Both BMOP slots are forwarded explicitly:
    ///
    /// - `use_normals` — flip a destination face whose winding is incoherent
    ///   with the unselected neighbour it inherits from.
    /// - `use_data` — copy the neighbour's face-domain custom-data (including
    ///   the material index) and interpolate its per-corner loop data across
    ///   the shared edge.
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging to
    /// `bm`; the buffer is read, not modified. The operator's `faces_fail.out`
    /// slot is not surfaced by this binding. Returns false if the operator
    /// rejected the input.
    pub fn bms_face_attribute_fill(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_normals: bool,
        use_data: bool,
    ) -> bool;

    /// Capturing variant of [`bms_face_attribute_fill`].
    ///
    /// Runs the same `face_attribute_fill` BMOP and additionally copies the
    /// operator's `faces_fail.out` slot — the destination faces that could
    /// *not* be resolved because no unselected face was ever reachable from
    /// them (e.g. an entire connected component was selected) — into the
    /// caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of unresolved faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf`; if
    ///   `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_face_attribute_fill_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_normals: bool,
        use_data: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `grid_fill` operator: fill the rectangular region
    /// delimited by two opposing open edge loops with a regular grid of quad
    /// faces.
    ///
    /// The `edges` set must resolve to exactly two open (non-closed) edge
    /// loops — the two opposing sides of the grid. The operator discovers the
    /// two connecting "rail" sides automatically by walking wire-or-boundary
    /// edges between the loop endpoints, so those rails must already exist in
    /// the mesh. When opposing sides differ in vertex count, the shorter side
    /// is temporarily subdivided so the grid is rectangular and those splits
    /// are collapsed back out afterwards. Interior grid vertices are created by
    /// interpolating the four boundary sides; the perimeter vertices are
    /// reused. Every slot is forwarded explicitly:
    ///
    /// - `mat_nr` — material index assigned to each created quad.
    /// - `use_smooth` — set the smooth-shading flag on each created quad.
    /// - `use_interp_simple` — place interior verts by simple bilinear boundary
    ///   weighting instead of the default transform-based interpolation.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging to
    /// `bm`; the buffer is read, not modified. The operator's `faces.out` slot
    /// is not surfaced by this binding. Returns false if the operator rejected
    /// the input (no two open loops, a closed loop, no connecting rail, or
    /// overlapping rails).
    pub fn bms_grid_fill(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        use_interp_simple: bool,
    ) -> bool;

    /// Capturing variant of [`bms_grid_fill`].
    ///
    /// Runs the same `grid_fill` BMOP and additionally copies the operator's
    /// `faces.out` slot — the grid of quad faces the fill created — into the
    /// caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created faces. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in the
    ///   slot's emit order; if `total > out_cap` the buffer was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_grid_fill_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        mat_nr: c_int,
        use_smooth: bool,
        use_interp_simple: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `create_grid` operator: builds a planar
    /// (`x_segments` × `y_segments`) grid of quad faces in the local z=0
    /// plane, scaled by `size` and transformed by `matrix`, appending the
    /// new geometry to `bm`.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4
    /// transform; the buffer is read, not modified. When `calc_uvs` is true
    /// the new faces receive default unit-square UVs on the active UV layer.
    /// The operator's `verts.out` slot is not surfaced by this binding.
    pub fn bms_create_grid(
        bm: *mut BMesh,
        x_segments: c_int,
        y_segments: c_int,
        size: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Capturing variant of [`bms_create_grid`].
    ///
    /// Runs the same `create_grid` BMOP and additionally copies the operator's
    /// `verts.out` slot — the vertices the operator created, in slot (operator
    /// output) order — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the silent return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created vertices. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in slot order;
    ///   if `total > out_cap` the buffer was undersized.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4 transform.
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    /// Read each returned vertex's position with [`bms_vert_co`].
    pub fn bms_create_grid_out(
        bm: *mut BMesh,
        x_segments: c_int,
        y_segments: c_int,
        size: f32,
        matrix: *const f32,
        calc_uvs: bool,
        out_buf: *mut *mut BMVert,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `create_cube` operator: builds a box of six quad
    /// faces, scaled by `size` and transformed by `matrix`, appending the
    /// new geometry to `bm`.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4
    /// transform; the buffer is read, not modified. When `calc_uvs` is true
    /// the new faces receive default UVs on the active UV layer. The
    /// operator's `verts.out` slot is not surfaced by this binding.
    pub fn bms_create_cube(
        bm: *mut BMesh,
        size: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Capturing variant of [`bms_create_cube`].
    ///
    /// Runs the same `create_cube` BMOP and additionally copies the operator's
    /// `verts.out` slot — the vertices the operator created, in slot (operator
    /// output) order — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the silent return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created vertices. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in slot order;
    ///   if `total > out_cap` the buffer was undersized.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4 transform.
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    /// Read each returned vertex's position with [`bms_vert_co`].
    pub fn bms_create_cube_out(
        bm: *mut BMesh,
        size: f32,
        matrix: *const f32,
        calc_uvs: bool,
        out_buf: *mut *mut BMVert,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `create_circle` operator: builds a circle of
    /// `segments` vertices of the given `radius` in the local z=0 plane,
    /// transformed by `matrix`, appending the new geometry to `bm`.
    ///
    /// When `cap_ends` is true the circle is filled with a face; `cap_tris`
    /// then selects a triangle fan over a single n-gon. `matrix` must point
    /// to 16 `f32`s forming a column-major 4x4 transform; the buffer is
    /// read, not modified. When `calc_uvs` is true the new faces receive
    /// default UVs on the active UV layer. The operator's `verts.out` slot
    /// is not surfaced by this binding.
    pub fn bms_create_circle(
        bm: *mut BMesh,
        cap_ends: bool,
        cap_tris: bool,
        segments: c_int,
        radius: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Capturing variant of [`bms_create_circle`].
    ///
    /// Runs the same `create_circle` BMOP and additionally copies the
    /// operator's `verts.out` slot — the vertices the operator created, in
    /// slot (operator output) order — into the caller-supplied buffer
    /// `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the silent return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created vertices. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in slot order;
    ///   if `total > out_cap` the buffer was undersized.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4 transform.
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    /// Read each returned vertex's position with [`bms_vert_co`].
    pub fn bms_create_circle_out(
        bm: *mut BMesh,
        cap_ends: bool,
        cap_tris: bool,
        segments: c_int,
        radius: f32,
        matrix: *const f32,
        calc_uvs: bool,
        out_buf: *mut *mut BMVert,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `create_cone` operator: builds a cone, cylinder, or
    /// truncated cone of `segments` vertices per ring — a bottom ring of
    /// radius `radius1` at local `z = -depth/2` and a top ring of radius
    /// `radius2` at local `z = +depth/2`, joined by a wall of side faces,
    /// transformed by `matrix`, appending the new geometry to `bm`.
    ///
    /// When `cap_ends` is true each open ring is filled with a cap; `cap_tris`
    /// then selects triangle fans over single n-gon caps. A ring whose radius
    /// is `0` collapses to a single apex vertex (a true cone), with the side
    /// faces becoming triangles. `matrix` must point to 16 `f32`s forming a
    /// column-major 4x4 transform; the buffer is read, not modified. When
    /// `calc_uvs` is true the new faces receive default UVs on the active UV
    /// layer. The operator's `verts.out` slot is not surfaced by this binding.
    pub fn bms_create_cone(
        bm: *mut BMesh,
        cap_ends: bool,
        cap_tris: bool,
        segments: c_int,
        radius1: f32,
        radius2: f32,
        depth: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Capturing variant of [`bms_create_cone`].
    ///
    /// Runs the same `create_cone` BMOP and additionally copies the
    /// operator's `verts.out` slot — the vertices the operator created, in
    /// slot (operator output) order — into the caller-supplied buffer
    /// `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the silent return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* number of created vertices. Up to
    ///   `min(total, out_cap)` pointers are written to `out_buf` in slot order;
    ///   if `total > out_cap` the buffer was undersized.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4 transform.
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    /// Read each returned vertex's position with [`bms_vert_co`].
    pub fn bms_create_cone_out(
        bm: *mut BMesh,
        cap_ends: bool,
        cap_tris: bool,
        segments: c_int,
        radius1: f32,
        radius2: f32,
        depth: f32,
        matrix: *const f32,
        calc_uvs: bool,
        out_buf: *mut *mut BMVert,
        out_cap: c_int,
    ) -> c_int;

    /// Maps to BMesh's `create_uvsphere` operator: builds a
    /// longitude/latitude sphere of `u_segments` meridian columns and
    /// `v_segments` latitude bands at the given `radius` — a stack of
    /// constant-latitude rings joined by quad bands and closed off by a
    /// triangle fan at each pole — transformed by `matrix`, appending the
    /// new geometry to `bm`.
    ///
    /// Both segment counts are clamped to a minimum of `1`: a count of `0`
    /// builds a degenerate shell, *not* nothing (it does not no-op). `matrix`
    /// must point to 16 `f32`s forming a column-major 4x4 transform; the
    /// buffer is read, not modified. When `calc_uvs` is true the new faces
    /// receive a default equirectangular UV unwrap on the active UV layer.
    /// The operator's `verts.out` slot is not surfaced by this binding.
    pub fn bms_create_uvsphere(
        bm: *mut BMesh,
        u_segments: c_int,
        v_segments: c_int,
        radius: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Maps to BMesh's `create_icosphere` operator: builds a geodesic
    /// sphere by recursively subdividing a regular icosahedron.
    ///
    /// The base icosahedron (12 vertices, 20 triangular faces, all
    /// vertices at distance `radius` from the local origin) is laid down
    /// first. For `subdivisions` greater than 1 every edge is split into
    /// `2^(subdivisions - 1)` segments with spherical projection, so each
    /// base triangle becomes `4^(subdivisions - 1)` triangles whose new
    /// vertices land on the sphere of the given `radius`; a `subdivisions`
    /// of 1 (or less) leaves the bare icosahedron. Every generated vertex
    /// is transformed by `matrix` and the geometry is appended to `bm`.
    ///
    /// `matrix` must point to 16 `f32`s forming a column-major 4x4
    /// transform; the buffer is read, not modified. When `calc_uvs` is
    /// true the new faces receive a default UV layout on the active UV
    /// layer. The operator's `verts.out` slot is not surfaced by this
    /// binding.
    pub fn bms_create_icosphere(
        bm: *mut BMesh,
        subdivisions: c_int,
        radius: f32,
        matrix: *const f32,
        calc_uvs: bool,
    );

    /// Maps to BMesh's `reverse_uvs` operator: reverses the active UV
    /// layer's per-loop values around each input face (a pure
    /// loop-customdata permutation, no topology change).
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging
    /// to `bm`. Returns false if the operator rejected the input.
    pub fn bms_reverse_uvs(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// Maps to BMesh's `collapse_uvs` operator: averages and collapses the
    /// per-loop values of interpolatable loop-customdata layers (UVs and
    /// similar) across each input edge, merging the loops on either side.
    /// Operates on an edge buffer rather than a face buffer.
    ///
    /// `edges` points to an array of `edges_len` edge pointers belonging
    /// to `bm`. Returns false if the operator rejected the input.
    pub fn bms_collapse_uvs(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
    ) -> bool;

    /// Maps to BMesh's `average_vert_facedata` operator: averages the
    /// per-loop values of interpolatable loop-customdata layers across the
    /// loops of each input vertex and writes the averaged result back to
    /// those loops. Operates on a vertex buffer.
    ///
    /// `verts` points to an array of `verts_len` vertex pointers belonging
    /// to `bm`. Returns false if the operator rejected the input.
    pub fn bms_average_vert_facedata(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
    ) -> bool;

    /// Maps to BMesh's `pointmerge_facedata` operator: snaps the per-loop
    /// values of interpolatable loop-customdata layers across the loops of
    /// the input vertices to those of a single snap vertex.
    ///
    /// `verts` points to an array of `verts_len` vertex pointers belonging
    /// to `bm`; `vert_snap` is the single snap vertex. Returns false if the
    /// operator rejected the input.
    pub fn bms_pointmerge_facedata(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        vert_snap: *mut BMVert,
    ) -> bool;

    /// Maps to BMesh's `reverse_colors` operator: reverses the per-loop
    /// values of the color layer selected by `color_index` around each
    /// input face (a pure loop-customdata permutation, no topology change).
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging
    /// to `bm`. `color_index` picks the color layer (0 selects the
    /// active/first layer). Returns false if the operator rejected the input.
    pub fn bms_reverse_colors(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        color_index: c_int,
    ) -> bool;

    /// Maps to BMesh's `rotate_uvs` operator: cycles the active UV
    /// layer's per-loop values forward by one corner around each input
    /// face (a pure loop-customdata permutation, no topology change).
    /// `use_ccw` selects the rotation direction (counter-clockwise when
    /// true, clockwise when false).
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging
    /// to `bm`. Returns false if the operator rejected the input.
    pub fn bms_rotate_uvs(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_ccw: bool,
    ) -> bool;

    /// Maps to BMesh's `rotate_colors` operator: cycles the per-loop
    /// values of the color layer selected by `color_index` forward by one
    /// corner around each input face (a pure loop-customdata permutation,
    /// no topology change). `use_ccw` selects the rotation direction
    /// (counter-clockwise when true, clockwise when false).
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging
    /// to `bm`. `color_index` picks the color layer (0 selects the
    /// active/first layer). Returns false if the operator rejected the input.
    pub fn bms_rotate_colors(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        use_ccw: bool,
        color_index: c_int,
    ) -> bool;

    /// Maps to BMesh's `flip_quad_tessellation` operator: for each input
    /// quad it advances the face's first loop by one corner around the loop
    /// cycle, flipping which diagonal a triangulator would pick. Non-quad
    /// faces are left untouched and the loop index table is marked dirty.
    ///
    /// `faces` points to an array of `faces_len` face pointers belonging to
    /// `bm`. The mesh behind `bm` is mutated in place.
    pub fn bms_flip_quad_tessellation(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    );

    /// Invoke BMesh's `recalc_face_normals` BMOP ("Recalculate Outside") on
    /// the supplied face set. Recomputes each face's cached normal from its
    /// corner positions and rewinds each manifold-connected component so it
    /// faces consistently outward. The mesh behind `bm` is mutated in place.
    ///
    /// `faces` / `faces_len` describe a caller-owned array of face pointers;
    /// the array itself is read only. Returns `true` on success, `false` if
    /// the operator rejected the input.
    pub fn bms_recalc_face_normals(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// "Recalculate Inside" companion of [`bms_recalc_face_normals`]: runs
    /// the same BMOP to make each component consistently wound, then reverses
    /// the winding of every face in `faces` so the component points inward.
    /// The mesh behind `bm` is mutated in place.
    ///
    /// Returns `true` on success, `false` if the operator rejected the input.
    pub fn bms_recalc_face_normals_inside(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// Invoke BMesh's `split_edges` BMOP on the supplied edge set, peeling
    /// the edges apart so adjacent faces no longer share them.
    ///
    /// `edges` / `edges_len` are the edges to separate. `verts` /
    /// `verts_len` are optional constraint vertices consulted only when
    /// `use_verts` is true; `verts` may be null with `verts_len` 0 (an
    /// empty set is forwarded to the operator). The mesh behind `bm` is
    /// mutated in place.
    ///
    /// The `edges.out` slot (the original edges that were disconnected)
    /// is copied into `out_edges`:
    ///
    /// - `-1` on operator init failure.
    /// - `>= 0` on success: the *total* edge count the slot produced. Up
    ///   to `min(total, out_cap)` pointers are written to `out_edges` in
    ///   the slot's emit order; if `total > out_cap` the buffer was
    ///   undersized.
    ///
    /// `out_edges` may be null only when `out_cap` is zero (size-probing
    /// mode).
    pub fn bms_split_edges(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        use_verts: bool,
        out_edges: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `join_triangles` BMOP on the supplied face set.
    /// Merges adjacent triangle pairs into quads, subject to the delimit
    /// and angle gates. Every BMOP slot is forwarded verbatim:
    ///
    /// - `cmp_seam` / `cmp_sharp` / `cmp_uvs` / `cmp_vcols` /
    ///   `cmp_materials` — block a merge across a shared edge whose
    ///   attribute differs.
    /// - `angle_face_threshold` — max fold angle (radians) between the
    ///   two triangle normals; `>= PI` disables this gate.
    /// - `angle_shape_threshold` — max deviation (radians) of the merged
    ///   quad from an ideal shape; `>= PI` disables this gate.
    /// - `topology_influence` — 0..2 weighting biasing the merge order.
    /// - `deselect_joined` — clear the select flag on merged faces.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_join_triangles(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        cmp_seam: bool,
        cmp_sharp: bool,
        cmp_uvs: bool,
        cmp_vcols: bool,
        cmp_materials: bool,
        angle_face_threshold: f32,
        angle_shape_threshold: f32,
        topology_influence: f32,
        deselect_joined: bool,
    ) -> bool;

    /// Capturing variant of [`bms_join_triangles`].
    ///
    /// Runs the same `join_triangles` BMOP and additionally copies the
    /// operator's `faces.out` slot — the merged quads plus the triangles
    /// left un-merged — into the caller-supplied buffer `out_buf` of
    /// capacity `out_cap` slots.
    ///
    /// Return value semantics match [`bms_dissolve_faces_out`]: `-1`
    /// on init failure; otherwise the total slot count, with up to
    /// `min(total, out_cap)` pointers written to `out_buf` in emit
    /// order. `out_buf` may be null only when `out_cap` is zero
    /// (size-probing mode).
    pub fn bms_join_triangles_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        cmp_seam: bool,
        cmp_sharp: bool,
        cmp_uvs: bool,
        cmp_vcols: bool,
        cmp_materials: bool,
        angle_face_threshold: f32,
        angle_shape_threshold: f32,
        topology_influence: f32,
        deselect_joined: bool,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `dissolve_limit` BMOP ("limited dissolve") on the
    /// supplied edge + vert sets. Greedy heap-driven planar / co-linear
    /// dissolve: every candidate within `angle_limit` (radians) is dissolved,
    /// subject to `delimit`.
    ///
    /// Either input buffer may be null with a zero length. Element pointers
    /// must remain valid for the duration of the call.
    ///
    /// - `angle_limit` — maximum dihedral angle (radians) between adjacent
    ///   face normals (edge dissolve) or between the two remaining edges
    ///   (vert dissolve). BMesh internally clamps to `pi/2`; this binding
    ///   forwards the caller's value verbatim.
    /// - `use_dissolve_boundaries` — also dissolve verts lying on mesh
    ///   boundaries (between exactly two wire / boundary edges).
    /// - `delimit` — bitmask of edge attributes that block dissolve across
    ///   them; use the `BMS_DELIM_*` constants below.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_dissolve_limit(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        angle_limit: f32,
        use_dissolve_boundaries: bool,
        delimit: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_dissolve_limit`].
    ///
    /// Runs the same `dissolve_limit` BMOP and additionally copies the
    /// operator's `region.out` slot — one face pointer per successful
    /// edge-pass merge in heap-pop order — into the caller-supplied
    /// buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value semantics match [`bms_dissolve_faces_out`]: `-1`
    /// on init failure; otherwise the total slot count, with up to
    /// `min(total, out_cap)` pointers written to `out_buf`. `out_buf`
    /// may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_dissolve_limit_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        angle_limit: f32,
        use_dissolve_boundaries: bool,
        delimit: c_int,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `dissolve_degenerate` BMOP on the supplied edge set.
    /// Numeric cleanup pass for collapsing zero-length edges and clipping
    /// near-collinear loop ears within a tolerance.
    ///
    /// - `dist` — distance tolerance (world units). Edges whose squared
    ///   length is below `dist * dist` are collapsed; loop ears whose
    ///   collinearity error is at most `dist` are split and the introduced
    ///   joining edge is also collapsed. At `dist = 0` only exact-zero-length
    ///   edges and exactly collinear ears qualify.
    ///
    /// The `edges` buffer may be null with a zero length; the per-edge
    /// length test is gated on the input-flag set so a zero-length input
    /// set is effectively a no-op even if the mesh contains degeneracies.
    /// Pass every edge for a whole-mesh cleanup.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_dissolve_degenerate(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        dist: f32,
    ) -> bool;

    /// Invoke BMesh's `subdivide_edges` BMOP on the supplied edge set. Each
    /// input edge is split into `cuts + 1` segments and the faces touching
    /// the cut edges are re-filled according to the chosen pattern. The mesh
    /// is mutated in place; no output geometry is captured.
    ///
    /// - `edges` — the edges to subdivide. The pointer may be null only when
    ///   `edges_len == 0`, in which case nothing is subdivided.
    /// - `cuts` — number of cut points per edge; `1` is a single midpoint cut.
    /// - `smooth` — smoothing factor for new vertices; `0.0` is no-op.
    /// - `smooth_falloff` — curve shaping the smoothing offset; one of the
    ///   `BMS_SUBD_FALLOFF_*` constants below.
    /// - `use_smooth_even` — keep the smoothing offset even across the mesh.
    /// - `fractal` — random displacement magnitude; `0.0` is no-op.
    /// - `along_normal` — factor (0..1) restricting fractal displacement
    ///   toward the surface normal.
    /// - `seed` — seed for the fractal random number generator.
    /// - `quad_corner_type` — fill pattern for single-corner quad cuts; one of
    ///   the `BMS_SUBD_CORNER_*` constants below.
    /// - `use_grid_fill` — fill fully-selected faces with a regular grid.
    /// - `use_single_edge` — tessellate the single-edge case in a quad/tri.
    /// - `use_only_quads` — only subdivide quads (loop-cut behaviour).
    /// - `use_sphere` — project the newly-created subdivision geometry onto a
    ///   sphere.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_subdivide_edges(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        cuts: c_int,
        smooth: f32,
        smooth_falloff: c_int,
        use_smooth_even: bool,
        fractal: f32,
        along_normal: f32,
        seed: c_int,
        quad_corner_type: c_int,
        use_grid_fill: bool,
        use_single_edge: bool,
        use_only_quads: bool,
        use_sphere: bool,
    ) -> bool;

    /// Capturing variant of [`bms_subdivide_edges`].
    ///
    /// Runs the same `subdivide_edges` BMOP with the identical parameter
    /// set and copies the operator's three output geometry slots into
    /// caller-allocated buffers:
    /// - `geom_split.out` -> `out_split` — the new midpoint verts plus the
    ///   edge-halves produced by splitting the input edges.
    /// - `geom_inner.out` -> `out_inner` — the inner edges (and inner vert,
    ///   for the 4-cut quad / 3-cut tri patterns) added by the per-face
    ///   re-split.
    /// - `geom.out` -> `out_geom` — the union of every vert, edge and face
    ///   created or replaced.
    ///
    /// Each slot is heterogeneous, so its pointers are returned type-erased
    /// as [`BMHeader`]; classify each with [`bms_elem_htype`] and resolve
    /// coordinates via [`bms_vert_co`], endpoints via [`bms_edge_verts`],
    /// and face corners with the face-vertex accessors. Every element is the
    /// first field of a `BMHeader`, so a vert / edge / face pointer may be
    /// cast to `*mut BMHeader` freely.
    ///
    /// For each slot, up to `*_cap` pointers are written and the full slot
    /// length is reported through the matching `r_*_len` out-param (which may
    /// be null); a reported length greater than its cap signals truncation.
    /// Each `out_*` buffer may be null only when its cap is zero
    /// (size-probing mode).
    ///
    /// Returns `0` on success, or `-1` if the operator rejected the input.
    pub fn bms_subdivide_core_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        cuts: c_int,
        smooth: f32,
        smooth_falloff: c_int,
        use_smooth_even: bool,
        fractal: f32,
        along_normal: f32,
        seed: c_int,
        quad_corner_type: c_int,
        use_grid_fill: bool,
        use_single_edge: bool,
        use_only_quads: bool,
        use_sphere: bool,
        out_split: *mut *mut BMHeader,
        out_split_cap: c_int,
        r_split_len: *mut c_int,
        out_inner: *mut *mut BMHeader,
        out_inner_cap: c_int,
        r_inner_len: *mut c_int,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        r_geom_len: *mut c_int,
    ) -> c_int;

    /// Invoke BMesh's `subdivide_edgering` BMOP on the supplied edge set. The
    /// edge-ring is subdivided across its connecting faces, inserting `cuts`
    /// new loops and re-filling the spans with interpolated geometry. The mesh
    /// is mutated in place; no output geometry is captured.
    ///
    /// - `edges` — the edge-ring to subdivide. The pointer may be null only
    ///   when `edges_len == 0`, in which case nothing is subdivided.
    /// - `cuts` — number of new loops inserted across the ring.
    /// - `interp_mode` — interpolation method for the new geometry; one of the
    ///   `BMS_RING_INTERP_*` constants below.
    /// - `smooth` — smoothing factor applied to the new loops.
    /// - `profile_shape` — falloff curve shaping the inserted profile; one of
    ///   the `BMS_SUBD_FALLOFF_*` constants.
    /// - `profile_shape_factor` — how far intermediary new edges are
    ///   shrunk/expanded along the profile.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_subdivide_edgering(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        cuts: c_int,
        interp_mode: c_int,
        smooth: f32,
        profile_shape: c_int,
        profile_shape_factor: f32,
    ) -> bool;

    /// Capturing variant of [`bms_subdivide_edgering`].
    ///
    /// Runs the same `subdivide_edgering` BMOP and additionally copies
    /// the operator's `faces.out` slot — the newly-created fill faces
    /// (each subdivided strip quad becomes a column of `cuts + 1`
    /// quads) — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Returns `-1` on init failure; otherwise the total slot count,
    /// with up to `min(total, out_cap)` pointers written to `out_buf`
    /// in emit order. `out_buf` may be null only when `out_cap` is
    /// zero (size-probing mode).
    pub fn bms_subdivide_edgering_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        cuts: c_int,
        interp_mode: c_int,
        smooth: f32,
        profile_shape: c_int,
        profile_shape_factor: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `bisect_edges` BMOP on the supplied edge set. This is
    /// the pure per-edge midpoint-split phase: each input edge is split into
    /// `cuts` evenly-spaced segments, introducing `cuts` two-valence vertices
    /// along it. No per-face dispatch or inner-vertex connection is performed.
    ///
    /// - `edges` — the edges to split. The pointer may be null only when
    ///   `edges_len == 0`, in which case nothing is split.
    /// - `cuts` — number of cuts per edge.
    ///
    /// The mesh is mutated in place; there is no output. Returns false if the
    /// operator rejected the input, true on normal completion.
    pub fn bms_bisect_edges(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        cuts: c_int,
    ) -> bool;

    /// Invoke BMesh's `collapse` BMOP on the supplied edge set. Collapses
    /// each connected group of input edges to a single vertex, welding their
    /// endpoints together and removing the now-degenerate geometry.
    ///
    /// - `edges` — the edges to collapse. The pointer may be null only when
    ///   `edges_len == 0`, in which case nothing is collapsed.
    /// - `uvs` — when true, also blend the per-loop custom data (UVs, vertex
    ///   colours, etc.) of the welded corners.
    ///
    /// The mesh is mutated in place; there is no output. Returns false if the
    /// operator rejected the input, true on normal completion.
    pub fn bms_collapse(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        uvs: bool,
    ) -> bool;

    /// Invoke BMesh's `connect_verts` BMOP on the supplied vertex set. For
    /// each face carrying two or more of the input verts as corners, inserts
    /// edges between selected corner pairs and splits the face. All three
    /// input slots are forwarded explicitly:
    ///
    /// - `verts` — the candidate corner verts to connect.
    /// - `faces_exclude` — faces that must not be split; may be null with a
    ///   zero length.
    /// - `check_degenerate` — when true, reject splits that would produce
    ///   overlapping or self-intersecting geometry.
    ///
    /// Element pointers must remain valid for the duration of the call.
    /// Returns false if the operator rejected the input.
    pub fn bms_connect_verts(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        check_degenerate: bool,
    ) -> bool;

    /// Capturing variant of [`bms_connect_verts`].
    ///
    /// Runs the same `connect_verts` BMOP and additionally copies the
    /// operator's `edges.out` slot — the edges created by the face splits —
    /// into the caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* created-edge count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_connect_verts_out(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        check_degenerate: bool,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `connect_verts_concave` BMOP on the supplied face set.
    /// Each concave input face — one with more than three corners and at
    /// least one reflex corner — is cut into convex pieces along newly
    /// inserted divider edges; convex faces and triangles are left
    /// untouched. The single input slot is forwarded:
    ///
    /// - `faces` — the candidate faces to make convex.
    ///
    /// Element pointers must remain valid for the duration of the call.
    /// Returns false if the operator rejected the input.
    pub fn bms_connect_verts_concave(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_connect_verts_concave`].
    ///
    /// Runs the same `connect_verts_concave` BMOP and additionally copies
    /// the operator's `edges.out` slot — the surviving interior divider
    /// edges — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* created-edge count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_connect_verts_concave_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `connect_verts_nonplanar` BMOP on the supplied face
    /// set. Each input face whose corners deviate from a single plane by
    /// more than `angle_limit` (radians) is split along newly inserted
    /// diagonal edges until its pieces are flatter than the limit;
    /// sufficiently planar faces are left untouched. The two input slots
    /// are forwarded:
    ///
    /// - `faces` — the candidate faces to flatten.
    /// - `angle_limit` — maximum non-planarity (radians) before a split.
    ///
    /// This operator reads face normals; ensure mesh normals are current
    /// before calling. Element pointers must remain valid for the duration
    /// of the call. Returns false if the operator rejected the input.
    pub fn bms_connect_verts_nonplanar(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        angle_limit: f32,
    ) -> bool;

    /// Capturing variant of [`bms_connect_verts_nonplanar`].
    ///
    /// Runs the same `connect_verts_nonplanar` BMOP and additionally copies
    /// the operator's `edges.out` slot — the newly inserted diagonal edges —
    /// into the caller-supplied buffer `out_buf` of capacity `out_cap`
    /// slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* created-edge count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_connect_verts_nonplanar_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        angle_limit: f32,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Face-capturing variant of [`bms_connect_verts_nonplanar`].
    ///
    /// Runs the same `connect_verts_nonplanar` BMOP and copies the
    /// operator's `faces.out` slot — every face the operator touched (both
    /// halves of each committed split and every leaf piece, each appearing
    /// once) — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* touched-face count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_connect_verts_nonplanar_faces_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        angle_limit: f32,
        out_buf: *mut *mut BMFace,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `planar_faces` BMOP on the supplied face set. The
    /// operator nudges the input faces' vertex positions toward each face's
    /// average plane, flattening them in place. The three input slots are
    /// forwarded:
    ///
    /// - `faces` — the faces to flatten.
    /// - `iterations` — number of flattening passes (passes propagate when
    ///   the input faces share vertices).
    /// - `factor` — per-iteration influence of the move toward planar.
    ///
    /// The operator mutates vertex coordinates in place and exposes no output
    /// geometry, so there is no out-buffer. `faces` may be null when
    /// `faces_len` is zero (empty no-op). Element pointers must remain valid
    /// for the duration of the call. Returns false if the operator rejected
    /// the input.
    pub fn bms_planar_faces(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        iterations: c_int,
        factor: f32,
    ) -> bool;

    /// Capturing variant of [`bms_planar_faces`] that reads back the
    /// operator's `geom.out` output slot.
    ///
    /// Runs the same `planar_faces` BMOP with the same `faces` / `iterations`
    /// / `factor` parameterisation, then copies up to `out_cap` element-header
    /// pointers from the `geom.out` slot into `out_geom_buf`. That slot is a
    /// mixed-geometry buffer (slot type `BM_VERT | BM_EDGE | BM_FACE`), so its
    /// entries are type-erased [`BMHeader`] pointers that may refer to verts,
    /// edges, or faces interchangeably; inspect each header's element type
    /// before casting.
    ///
    /// `faces` may be null when `faces_len` is zero (empty no-op).
    /// `out_geom_buf` must be valid for at least `out_cap` `*mut BMHeader`
    /// slots. Element pointers must remain valid for the duration of the call.
    /// Returns the slot's true element count — which may exceed `out_cap`, in
    /// which case only the first `out_cap` entries are written — or -1 if the
    /// operator rejected the input. The operator does not populate `geom.out`,
    /// so the returned length is expected to be zero.
    pub fn bms_planar_faces_geom_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        iterations: c_int,
        factor: f32,
        out_geom_buf: *mut *mut BMHeader,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `region_extend` BMOP, which grows or shrinks a region
    /// of geometry by one ring of incident elements. `geom` is a mixed
    /// vert/edge/face buffer forwarded to the operator's `geom` element-buffer
    /// slot; it may be null when `geom_len` is zero. The three bool slots are
    /// forwarded explicitly:
    ///
    /// - `use_contract` — find the boundary inside the region (shrink) rather
    ///   than outside it (grow).
    /// - `use_faces` — extend across faces rather than edges, so the output is
    ///   faces instead of verts and edges.
    /// - `use_face_step` — step over connected faces while walking.
    ///
    /// The `geom.out` slot is harvested into `out_geom`, which must be valid
    /// for at least `out_geom_cap` `*mut BMHeader` slots (it may be null only
    /// when `out_geom_cap` is zero). Output entries are type-erased
    /// [`BMHeader`] pointers that may refer to verts, edges, or faces
    /// interchangeably; inspect each header's element type before casting.
    ///
    /// Element pointers must remain valid for the duration of the call.
    /// Return value semantics match [`bms_dissolve_faces_out`]: `-1` on
    /// operator init failure, otherwise the slot's true total element count.
    /// A return greater than `out_geom_cap` signals the buffer was truncated.
    pub fn bms_region_extend(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        use_contract: bool,
        use_faces: bool,
        use_face_step: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `rotate_edges` BMOP on the supplied edge set. Each
    /// eligible edge — one shared by exactly two faces whose union forms a
    /// quad — is rotated (spun) to its other diagonal; ineligible edges are
    /// skipped by the operator's own filtering. The two input slots are
    /// forwarded:
    ///
    /// - `edges` — the candidate edges to rotate.
    /// - `use_ccw` — rotate counter-clockwise when true, clockwise when
    ///   false.
    ///
    /// Element pointers must remain valid for the duration of the call.
    /// Returns false if the operator rejected the input.
    pub fn bms_rotate_edges(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_ccw: bool,
    ) -> bool;

    /// Capturing variant of [`bms_rotate_edges`].
    ///
    /// Runs the same `rotate_edges` BMOP and additionally copies the
    /// operator's `edges.out` slot — one edge per successfully rotated edge —
    /// into the caller-supplied buffer `out_buf` of capacity `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* rotated-edge count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_rotate_edges_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_ccw: bool,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `connect_vert_pair` BMOP on a pair of verts. The
    /// operator connects the two input verts along the shortest path that
    /// stays within the surrounding faces: each edge the path crosses is
    /// split to introduce an intermediate vert, then the `connect_verts`
    /// sub-op inserts the connecting edges and splits the traversed faces.
    /// All three input slots are forwarded explicitly:
    ///
    /// - `verts` — the pair to connect; `verts_len` must be exactly 2.
    /// - `verts_exclude` — verts the path must avoid; may be null with a
    ///   zero length.
    /// - `faces_exclude` — faces the path must not cross; may be null with a
    ///   zero length.
    ///
    /// Element pointers must remain valid for the duration of the call.
    /// Returns false if the operator rejected the input.
    pub fn bms_connect_vert_pair(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        verts_exclude: *mut *mut BMVert,
        verts_exclude_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_connect_vert_pair`].
    ///
    /// Runs the same `connect_vert_pair` BMOP and additionally copies the
    /// operator's `edges.out` slot — the edges created along the connecting
    /// path — into the caller-supplied buffer `out_buf` of capacity
    /// `out_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure (mirrors the `false` return of the
    ///   non-capturing variant).
    /// - `>= 0` on success: the *total* created-edge count produced by the
    ///   operator. Up to `min(total, out_cap)` pointers are written to
    ///   `out_buf` in the slot's emit order; if `total > out_cap` the buffer
    ///   was undersized.
    ///
    /// `out_buf` may be null only when `out_cap` is zero (size-probing mode).
    pub fn bms_connect_vert_pair_out(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        verts_exclude: *mut *mut BMVert,
        verts_exclude_len: c_int,
        faces_exclude: *mut *mut BMFace,
        faces_exclude_len: c_int,
        out_buf: *mut *mut BMEdge,
        out_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `poke` BMOP on a face set and capture both of its
    /// output slots.
    ///
    /// Each input face is split into a triangle fan around a freshly-created
    /// centre vertex. `center_mode` follows the same convention as
    /// [`bms_face_poke_mode`] (`0` = MEAN, `1` = BOUNDS, `2` = MEAN_WEIGHTED)
    /// and is translated internally to the operator's native enum. `offset`
    /// lifts each centre vertex along its source face normal; when
    /// `use_relative_offset` is `true` the lift is scaled by the mean
    /// corner-to-centre distance of each face.
    ///
    /// The operator's two output slots are copied into caller-allocated
    /// buffers:
    /// - `verts.out` -> `out_verts` (one centre vertex per input face).
    /// - `out_verts` must point to `out_verts_cap` writable `*mut BMVert`.
    /// - `faces.out` -> `out_faces` (the fan-triangle faces).
    /// - `out_faces` must point to `out_faces_cap` writable `*mut BMFace`.
    ///
    /// For each slot the total length is written through the matching
    /// `r_*_len` out-param (which may be null); up to `min(len, cap)` pointers
    /// are written to the buffer. A reported length greater than its cap
    /// signals truncation, so callers can re-run on a fresh fixture with a
    /// larger buffer. Both slots are filled in the mesh's element-iteration
    /// order over the newly-created elements, not grouped per input face.
    /// Either buffer may be null only when its cap is zero (size-probing mode).
    ///
    /// Returns `0` on success, or `-1` if the operator rejected the input.
    pub fn bms_poke_out(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        center_mode: c_int,
        offset: f32,
        use_relative_offset: bool,
        out_verts: *mut *mut BMVert,
        out_verts_cap: c_int,
        r_verts_len: *mut c_int,
        out_faces: *mut *mut BMFace,
        out_faces_cap: c_int,
        r_faces_len: *mut c_int,
    ) -> c_int;

    /// As [`bms_poke_out`], with identical parameters, outputs and return
    /// value, except that no normal update precedes the operator:
    /// [`bms_poke_out`] recomputes the input faces' normals first, whereas
    /// this entry runs the operator on the face normals exactly as stored on
    /// `bm`. Whatever the operator itself does to normals is unchanged.
    /// Callers wanting a meaningful `offset` must ensure the stored normals
    /// are up to date.
    ///
    /// # Safety
    ///
    /// Same requirements as [`bms_poke_out`].
    pub fn bms_poke_out_stored_normals(
        bm: *mut BMesh,
        faces: *mut *mut BMFace,
        faces_len: c_int,
        center_mode: c_int,
        offset: f32,
        use_relative_offset: bool,
        out_verts: *mut *mut BMVert,
        out_verts_cap: c_int,
        r_verts_len: *mut c_int,
        out_faces: *mut *mut BMFace,
        out_faces_cap: c_int,
        r_faces_len: *mut c_int,
    ) -> c_int;

    /// Invoke BMesh's general-purpose `delete` BMOP on a mixed element
    /// buffer.
    ///
    /// `geom` points to a buffer of `geom_len` type-erased element
    /// pointers ([`BMHeader`]); any mix of vert / edge / face pointers may
    /// be cast to `*mut BMHeader` since the header is the first field of
    /// every element. The buffer may be null only when `geom_len` is zero.
    /// Element pointers must remain valid for the duration of the call.
    ///
    /// `context` is the operator's `context` enum int selecting which
    /// incident geometry is removed:
    /// - `1` VERTS — verts plus all geometry using them.
    /// - `2` EDGES — edges plus all faces using them.
    /// - `3` FACES_ONLY — only the faces themselves.
    /// - `4` EDGES_FACES — edges and their faces.
    /// - `5` FACES — faces plus verts/edges left unused afterwards.
    /// - `6` FACES_KEEP_BOUNDARY — like FACES but keep boundary edges of
    ///   the removed region.
    /// - `7` TAGGED_ONLY — only the elements in the buffer, leaving
    ///   incident geometry.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_delete_geom(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        context: c_int,
    ) -> bool;

    /// Invoke BMesh's `weld_verts` BMOP, welding each source vert onto a
    /// target vert.
    ///
    /// `pairs` points to a flat buffer of `2 * pairs_len` [`BMVert`]
    /// pointers laid out as consecutive `(src, tar)` couples: `pairs[2*i]`
    /// is the source vert welded onto target `pairs[2*i+1]`. Each couple
    /// populates one entry of the operator's `targetmap` mapping slot
    /// (source as map key, target as mapped value). `pairs` may be null
    /// only when `pairs_len` is zero. Element pointers must remain valid
    /// for the duration of the call.
    ///
    /// `use_centroid` forwards the operator's `use_centroid` bool slot:
    /// when true each merged group settles at the centroid of its members,
    /// otherwise the group adopts the target vert's position.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_weld_verts(
        bm: *mut BMesh,
        pairs: *mut *mut BMVert,
        pairs_len: c_int,
        use_centroid: bool,
    ) -> bool;

    /// Run BMesh's `find_doubles` operator: detect groups of verts within
    /// `dist` and build a vert -> vert merge map without modifying topology.
    ///
    /// `verts` / `keep_verts` are arrays of `*mut BMVert` of length
    /// `verts_len` / `keep_len`; either may be null only when its length is
    /// zero. Verts outside `keep_verts` can only merge onto a vert inside it.
    /// Element pointers must remain valid for the duration of the call.
    ///
    /// On return, the `targetmap.out` map is written into `out_pairs` as flat
    /// `(src, tar)` couples: `out_pairs[2*i]` is the source vert,
    /// `out_pairs[2*i+1]` its target. `out_pairs` must point to at least
    /// `2 * out_cap` writable `*mut BMVert` slots.
    ///
    /// Returns the total number of map entries. When that exceeds `out_cap`,
    /// only the first `out_cap` couples are written, so a return value greater
    /// than `out_cap` signals truncation. Returns -1 if the operator rejected
    /// the input.
    pub fn bms_find_doubles(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        keep_verts: *mut *mut BMVert,
        keep_len: c_int,
        dist: f32,
        use_connected: bool,
        out_pairs: *mut *mut BMVert,
        out_cap: c_int,
    ) -> c_int;

    /// Run BMesh's `remove_doubles` operator: detect groups of verts within
    /// `dist` and weld each group in place, mutating the mesh's topology.
    /// There is no output map; inspect the mesh after the call.
    ///
    /// `verts` is an array of `*mut BMVert` of length `verts_len`; it may be
    /// null only when `verts_len` is zero. `dist` and `use_connected` control
    /// the merge distance and whether pairing is restricted to connected
    /// geometry. Element pointers must remain valid for the duration of the
    /// call.
    ///
    /// `keep_verts` / `keep_len` are accepted for signature parity with
    /// [`bms_find_doubles`]; the operator has no keep-verts slot, so they are
    /// not forwarded. Pass null with `keep_len` zero.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_remove_doubles(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        keep_verts: *mut *mut BMVert,
        keep_len: c_int,
        dist: f32,
        use_connected: bool,
    ) -> bool;

    /// Run BMesh's `pointmerge` operator: move every input vert onto
    /// `merge_co` and weld the set together onto a single survivor (the first
    /// input vert), mutating the mesh's topology in place. There is no output
    /// map; inspect the mesh after the call.
    ///
    /// `verts` is an array of `*mut BMVert` of length `verts_len`; it may be
    /// null only when `verts_len` is zero. `merge_co` must point to three
    /// readable `f32` (the target position); its contents are copied and left
    /// unmodified. Element pointers must remain valid for the duration of the
    /// call.
    ///
    /// Returns false if the operator rejected the input.
    pub fn bms_pointmerge(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        merge_co: *const f32,
    ) -> bool;

    /// Maps to BMesh's `duplicate` BMOP - clones a selection into disjoint
    /// coincident geometry within the same mesh.
    ///
    /// `geom` is a mixed array of `*mut BMHeader` (verts/edges/faces) of
    /// length `geom_len`; it may be null only when `geom_len` is zero. `use_edge_flip_from_face` forwards the bool
    /// in-slot of the same name. Element pointers must remain valid for the
    /// duration of the call.
    ///
    /// Outputs are written into caller-allocated buffers. Each `*_cap` is the
    /// number of entries (or couples, for the maps) the buffer can hold; any
    /// buffer may be null with its cap `0` to skip reading that slot. Every
    /// buffer is filled up to its cap and the true count is reported, so a
    /// count greater than the cap signals truncation.
    ///
    /// - `out_geom` receives the `geom.out` clone elements (verts, edges,
    ///   faces). It must hold at least `out_geom_cap` `*mut BMHeader`. The
    ///   total count is the function's return value.
    /// - The five `*_map` buffers receive their mapping slots as flat
    ///   `(src, dst)` couples: `buf[2*i]` is the key, `buf[2*i+1]` the mapped
    ///   value, so each must hold at least `2 * cap` pointers. The operator
    ///   inserts each correspondence in both directions, so an N-element map
    ///   yields `2 * N` couples. Per-slot couple counts are written through
    ///   the `out_*_count` out-params (each may be null to ignore):
    ///   `out_boundary_map`/`out_edge_map` are edge->edge,
    ///   `out_isovert_map`/`out_vert_map` are vert->vert, `out_face_map` is
    ///   face->face.
    ///
    /// Returns the total `geom.out` count, or -1 if the operator rejected the
    /// input (in which case no out-params are written).
    pub fn bms_duplicate(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        use_edge_flip_from_face: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        out_boundary_map: *mut *mut BMHeader,
        out_boundary_cap: c_int,
        out_boundary_count: *mut c_int,
        out_isovert_map: *mut *mut BMVert,
        out_isovert_cap: c_int,
        out_isovert_count: *mut c_int,
        out_vert_map: *mut *mut BMVert,
        out_vert_cap: c_int,
        out_vert_count: *mut c_int,
        out_edge_map: *mut *mut BMEdge,
        out_edge_cap: c_int,
        out_edge_count: *mut c_int,
        out_face_map: *mut *mut BMFace,
        out_face_cap: c_int,
        out_face_count: *mut c_int,
    ) -> c_int;

    /// Maps to BMesh's `duplicate` BMOP driven through its `dest` pointer
    /// slot: clone the `geom` selection out of the source mesh `bm` and into
    /// a *separate* destination mesh `bm_dst`. Where [`bms_duplicate`] leaves
    /// `dest` unset (clones born in `bm`), this wires `bm_dst` as the
    /// destination so the clones are created there. `bm_dst` may be empty or
    /// already hold geometry on entry; its operator-flag pools are ensured
    /// before exec.
    ///
    /// `geom` is a mixed array of `*mut BMHeader` (verts/edges/faces) of
    /// length `geom_len` from the *source* mesh; it may be null only when
    /// `geom_len` is zero. `use_edge_flip_from_face` forwards the bool
    /// in-slot of the same name. Element pointers must remain valid for the
    /// duration of the call.
    ///
    /// Outputs mirror [`bms_duplicate`]: `out_geom` receives the `geom.out`
    /// buffer, and the five `*_map` buffers receive their slots as flat
    /// `(src, dst)` couples (`buf[2*i]` key, `buf[2*i+1]` value), each
    /// holding at least `2 * cap` pointers. In the cross-mesh case the map
    /// keys point into `bm` and the mapped values into `bm_dst`. Per-slot
    /// couple counts are written through the `out_*_count` out-params. Any
    /// buffer may be null with its cap `0` to skip that slot.
    ///
    /// After the call the clones are ordinary elements of `bm_dst` and can be
    /// walked with the whole-mesh iteration entry points.
    ///
    /// Returns the clone count. The operator builds `geom.out` by scanning
    /// the source mesh, so cross-mesh it comes back empty; in that case the
    /// returned count is derived from the correspondence maps
    /// (`(vert + edge + face) couples / 2`), matching the `BM_ALL_NOLOOP`
    /// element count [`bms_duplicate`] returns in-place. Returns -1 if the
    /// operator rejected the input (no out-params written).
    pub fn bms_duplicate_into_dest(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        use_edge_flip_from_face: bool,
        bm_dst: *mut BMesh,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        out_boundary_map: *mut *mut BMHeader,
        out_boundary_cap: c_int,
        out_boundary_count: *mut c_int,
        out_isovert_map: *mut *mut BMVert,
        out_isovert_cap: c_int,
        out_isovert_count: *mut c_int,
        out_vert_map: *mut *mut BMVert,
        out_vert_cap: c_int,
        out_vert_count: *mut c_int,
        out_edge_map: *mut *mut BMEdge,
        out_edge_cap: c_int,
        out_edge_count: *mut c_int,
        out_face_map: *mut *mut BMFace,
        out_face_cap: c_int,
        out_face_count: *mut c_int,
    ) -> c_int;

    /// Invoke BMesh's `split` operator on the `geom` set, duplicating it
    /// and tearing the copy off as a topologically disjoint set within the
    /// same mesh. `geom` (length `geom_len`) is a mixed vert/edge/face
    /// header buffer fed to the operator's `geom` in-slot; it may be null
    /// with `geom_len` `0`. Element pointers must remain valid for the
    /// duration of the call. `use_only_faces` suppresses duplication of
    /// loose verts/edges.
    ///
    /// Outputs are written into caller-allocated buffers. Each `*_cap` is
    /// the number of entries (or couples, for the maps) the buffer can
    /// hold; any buffer may be null with its cap `0` to skip reading that
    /// slot. Every buffer is filled up to its cap and the true count is
    /// reported, so a count greater than the cap signals truncation.
    ///
    /// - `out_geom` receives the `geom.out` split-off elements (verts,
    ///   edges, faces). It must hold at least `out_geom_cap`
    ///   `*mut BMHeader`. The total count is the function's return value.
    /// - `out_boundary_map` (edge->edge) and `out_isovert_map`
    ///   (vert->vert) receive their mapping slots as flat `(src, dst)`
    ///   couples: `buf[2*i]` is the key, `buf[2*i+1]` the mapped value, so
    ///   each must hold at least `2 * cap` pointers. Per-slot couple counts
    ///   are written through the `out_*_count` out-params (each may be null
    ///   to ignore).
    ///
    /// Returns the total `geom.out` count, or -1 if the operator rejected
    /// the input (in which case no out-params are written).
    pub fn bms_split(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        use_only_faces: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        out_boundary_map: *mut *mut BMEdge,
        out_boundary_cap: c_int,
        out_boundary_count: *mut c_int,
        out_isovert_map: *mut *mut BMVert,
        out_isovert_cap: c_int,
        out_isovert_count: *mut c_int,
    ) -> c_int;

    /// Maps to BMesh's `split` BMOP, setting its `dest` pointer slot to
    /// `bm_dst` via the operator format string. This faithfully drives the
    /// operator's *declared* slot form, but note the slot is **inert**: the
    /// operator's exec never reads `dest`, forwarding only the `geom` buffer
    /// to its internal duplicate sub-op. As a result the split-off copy is
    /// **always created in the source mesh `bm`**, and `bm_dst` is left
    /// **unmodified** even though it is wired in. Use [`bms_split`] when no
    /// destination slot is needed; the observable behaviour is the same.
    ///
    /// `geom` is a mixed array of `*mut BMHeader` (verts/edges/faces) of
    /// length `geom_len` from the source mesh; it may be null only when
    /// `geom_len` is zero. `use_only_faces` suppresses duplication of loose
    /// verts/edges. Element pointers must remain valid for the duration of
    /// the call.
    ///
    /// Outputs mirror [`bms_split`]: `out_geom` receives the `geom.out`
    /// buffer, and the two `*_map` buffers receive their slots as flat
    /// `(src, dst)` couples (`buf[2*i]` key, `buf[2*i+1]` value), each
    /// holding at least `2 * cap` pointers. Because the clone is born in
    /// `bm`, both the map keys and the mapped values point into `bm`.
    /// Per-slot couple counts are written through the `out_*_count`
    /// out-params (each may be null to ignore). Any buffer may be null with
    /// its cap `0` to skip that slot.
    ///
    /// After the call the split-off copy consists of ordinary elements of the
    /// source mesh `bm` and can be walked with the whole-mesh iteration entry
    /// points; `bm_dst` holds whatever it held on entry.
    ///
    /// Returns the `geom.out` count. The operator builds `geom.out` by
    /// scanning the source mesh, where the clone lives, so it returns the
    /// full same-mesh clone (not an empty buffer). Returns -1 if the operator
    /// rejected the input (no out-params written).
    ///
    /// A genuine cross-mesh tear must therefore be composed from other
    /// operators (a cross-mesh duplicate followed by a source-side delete)
    /// rather than relying on this slot.
    pub fn bms_split_into_dest(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        use_only_faces: bool,
        bm_dst: *mut BMesh,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        out_boundary_map: *mut *mut BMEdge,
        out_boundary_cap: c_int,
        out_boundary_count: *mut c_int,
        out_isovert_map: *mut *mut BMVert,
        out_isovert_cap: c_int,
        out_isovert_count: *mut c_int,
    ) -> c_int;

    /// Invoke BMesh's `mirror` operator on the `geom` set: duplicate it,
    /// reflect the duplicate across the `axis` plane in `matrix` space,
    /// flip the reflected faces' winding, and weld each reflected vert
    /// back onto its original when the original lies within `merge_dist`
    /// of the mirror plane.
    ///
    /// `geom` (length `geom_len`) is a mixed vert/edge/face header buffer
    /// fed to the operator's `geom` in-slot; it may be null with `geom_len`
    /// `0`. Element pointers must remain valid for the duration of the call.
    ///
    /// `matrix` points to 16 `f32` in Blender's native column-major 4x4
    /// layout (read as `m[i / 4][i % 4]`, so translation occupies indices
    /// 12, 13, 14). It may be null, in which case the identity matrix is
    /// used. `merge_dist` is the maximum distance from the mirror plane
    /// for welding (0 disables welding). `axis` selects the negated
    /// component: 0 = X, 1 = Y, 2 = Z. `mirror_u` / `mirror_v` /
    /// `mirror_udim` control UV mirroring of the reflected faces.
    ///
    /// `out_geom` receives the `geom.out` mirrored elements (verts, edges,
    /// faces) and must hold at least `out_geom_cap` `*mut BMHeader`; the
    /// buffer is filled up to its cap and the true count returned, so a
    /// count greater than `out_geom_cap` signals truncation. `out_geom`
    /// may be null with `out_geom_cap` `0` to skip read-back.
    ///
    /// Returns the total `geom.out` count, or -1 if the operator rejected
    /// the input (in which case `out_geom` is not written).
    pub fn bms_mirror(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        matrix: *const f32,
        merge_dist: f32,
        axis: c_int,
        mirror_u: bool,
        mirror_v: bool,
        mirror_udim: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `transform` operator: apply a 4x4 affine matrix to
    /// the positions of the input vertices, mutating the mesh in place.
    ///
    /// `verts` (length `verts_len`) is a vertex pointer buffer fed to the
    /// operator's `verts` in-slot; it may be null with `verts_len` `0`, in
    /// which case the call is a no-op. Element pointers must remain valid
    /// for the duration of the call.
    ///
    /// `matrix` points to 16 `f32` in Blender's native column-major 4x4
    /// layout (read as `m[i / 4][i % 4]`, so translation occupies indices
    /// 12, 13, 14). It may be null, in which case the identity matrix is
    /// used.
    ///
    /// `space` uses the same 16-float column-major layout. When non-null
    /// and non-zero, `matrix` is re-expressed in that frame before being
    /// applied. A null pointer feeds the all-zeros sentinel, treated as
    /// "no space transform", so `matrix` is applied directly in world
    /// space.
    ///
    /// `use_shapekey`, when `true`, applies the same transform to each
    /// vertex's shape-key coordinates as well.
    ///
    /// The operator has no output; vertex positions are mutated in place.
    pub fn bms_transform(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        matrix: *const f32,
        space: *const f32,
        use_shapekey: bool,
    );

    /// Invoke BMesh's `smooth_vert` operator: relax each input vertex toward
    /// the unweighted average of its connected neighbours (the other endpoint
    /// of every incident edge), blended from its original position by
    /// `factor`. A single double-buffered pass makes the result
    /// order-independent.
    ///
    /// `verts` (length `verts_len`) is the vertex buffer fed to the
    /// operator's `verts` in-slot; it may be null with `verts_len` `0`, in
    /// which case the call is a no-op. Element pointers must remain valid for
    /// the duration of the call.
    ///
    /// `factor` is the lerp amount from each vertex's original position toward
    /// the neighbour average. `mirror_clip_x/y/z`, when `true`, snap the
    /// target coordinate on that axis to 0 for any vertex whose original
    /// coordinate on that axis lies within `clip_dist` of 0. `use_axis_x/y/z`
    /// gate write-back: only enabled-axis coordinates of the target are
    /// applied.
    ///
    /// The operator has no output; vertex positions are mutated in place.
    pub fn bms_smooth_vert(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        factor: f32,
        mirror_clip_x: bool,
        mirror_clip_y: bool,
        mirror_clip_z: bool,
        clip_dist: f32,
        use_axis_x: bool,
        use_axis_y: bool,
        use_axis_z: bool,
    );

    /// Invoke BMesh's `smooth_laplacian_vert` operator: relax each input vertex
    /// by assembling and solving one cotangent-weighted Laplacian system (a
    /// single implicit/backward-Euler smoothing step). Interior verts use the
    /// area-normalised cotangent weights at strength `lambda_factor`; rim verts
    /// (on a topological boundary or adjacent to a face outside the region) use
    /// a uniform edge-length weighting at strength `lambda_border`.
    ///
    /// The smoothing region is carried by the face `SELECT` flags rather than a
    /// slot, so this call clears `SELECT` on every face and edge, selects
    /// exactly the faces in `region_faces` (length `region_faces_len`), and then
    /// runs the operator. Pass the whole face set to treat the entire mesh as
    /// the region; face/edge selection flags are left as set on return.
    ///
    /// `verts` (length `verts_len`) is the vertex buffer fed to the operator's
    /// `verts` in-slot — the vertices free to move; every other vertex is pinned
    /// as a fixed boundary condition. It may be null with `verts_len` `0` (a
    /// no-op). `region_faces` may be null with `region_faces_len` `0`.
    ///
    /// `lambda_factor` / `lambda_border` are the interior / boundary smoothing
    /// strengths. `use_x/y/z` gate write-back per axis (only enabled-axis
    /// coordinates of the solution are applied). `preserve_volume`, when `true`,
    /// rescales the free verts about the origin to restore the pre-smooth
    /// volume.
    ///
    /// The operator has no output; vertex positions are mutated in place. A mesh
    /// with no faces is a no-op. Element pointers must remain valid for the
    /// duration of the call.
    pub fn bms_smooth_laplacian(
        bm: *mut BMesh,
        verts: *mut *mut BMVert,
        verts_len: c_int,
        region_faces: *mut *mut BMFace,
        region_faces_len: c_int,
        lambda_factor: f32,
        lambda_border: f32,
        use_x: bool,
        use_y: bool,
        use_z: bool,
        preserve_volume: bool,
    );

    /// Invoke BMesh's `symmetrize` operator: bisect `geom` along an
    /// axis-aligned plane, clear the half selected by `direction`, then
    /// mirror the surviving half across the plane and weld the duplicated
    /// geometry at the seam within `dist`.
    ///
    /// `geom` (length `geom_len`) is a mixed vert/edge/face header buffer
    /// fed to the operator's `input` in-slot; it may be null with `geom_len`
    /// `0`. Element pointers must remain valid for the duration of the call.
    ///
    /// `direction` selects the signed-axis half that is kept and mirrored:
    /// 0 = -X, 1 = -Y, 2 = -Z, 3 = +X, 4 = +Y, 5 = +Z. `dist` is the
    /// on-plane merge tolerance used when welding the seam. `use_shapekey`
    /// controls whether shape-key coordinates are transformed alongside the
    /// base geometry.
    ///
    /// `out_geom` receives the `geom.out` symmetric elements (verts, edges,
    /// faces) and must hold at least `out_geom_cap` `*mut BMHeader`; the
    /// buffer is filled up to its cap and the true count returned, so a
    /// count greater than `out_geom_cap` signals truncation. `out_geom`
    /// may be null with `out_geom_cap` `0` to skip read-back.
    ///
    /// Returns the total `geom.out` count, or -1 if the operator rejected
    /// the input (in which case `out_geom` is not written).
    pub fn bms_symmetrize(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        direction: c_int,
        dist: f32,
        use_shapekey: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
    ) -> c_int;

    /// Invoke BMesh's `bisect_plane` operator: slice `geom` by an arbitrary
    /// plane, optionally snapping on-plane verts onto the plane and clearing
    /// the geometry on one or both sides.
    ///
    /// `geom` (length `geom_len`) is a mixed vert/edge/face header buffer fed
    /// to the operator's `geom` in-slot; it may be null with `geom_len` `0`.
    /// Element pointers must remain valid for the duration of the call.
    ///
    /// `plane_co` and `plane_no` each point to 3 floats: a point on the
    /// cutting plane and the plane normal. The normal's sign defines which
    /// side is "positive" (outer) and which is "negative" (inner). `dist` is
    /// the tolerance within which a vert is treated as exactly on the plane.
    /// `use_snap_center` snaps on-plane verts onto the plane; `clear_inner`
    /// removes the negative side; `clear_outer` removes the positive side.
    ///
    /// Two output buffers are filled independently:
    /// - `out_geom` receives the `geom.out` surviving elements (verts, edges,
    ///   faces) and must hold at least `out_geom_cap` `*mut BMHeader`; the
    ///   buffer is filled up to its cap and the true count returned, so a
    ///   count greater than `out_geom_cap` signals truncation.
    /// - `out_cut` receives the `geom_cut.out` on-plane seam elements (verts,
    ///   edges) and must hold at least `out_cut_cap` `*mut BMHeader`; its true
    ///   count is written through `out_cut_len`, which may exceed `out_cut_cap`
    ///   to signal truncation.
    ///
    /// Either output buffer may be null with a cap of `0` to skip its
    /// read-back, and `out_cut_len` may be null.
    ///
    /// Returns the total `geom.out` count, or -1 if the operator rejected the
    /// input (in which case neither output buffer nor `out_cut_len` is
    /// written).
    pub fn bms_bisect_plane(
        bm: *mut BMesh,
        geom: *mut *mut BMHeader,
        geom_len: c_int,
        plane_co: *const f32,
        plane_no: *const f32,
        dist: f32,
        use_snap_center: bool,
        clear_inner: bool,
        clear_outer: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        out_cut: *mut *mut BMHeader,
        out_cut_cap: c_int,
        out_cut_len: *mut c_int,
    ) -> c_int;

    /// Invoke BMesh's `bridge_loops` BMOP on the supplied edge set, building
    /// geometry that spans two or more edge loops. The input slots are
    /// forwarded directly: `use_pairs` bridges consecutive loop pairs (and
    /// requires an even loop count), `use_cyclic` treats the loops as closed,
    /// `use_merge` welds the loops instead of creating bridging faces (and
    /// requires equal loop edge counts), `merge_factor` is the weld
    /// interpolation factor, and `twist_offset` rotates closed-loop matching.
    ///
    /// The operator cancels — leaving the mesh unchanged — on three
    /// validation failures: fewer than two loops, an odd loop count under
    /// `use_pairs`, or unequal loop edge counts under `use_merge`.
    ///
    /// `edges` points to `edges_len` `*mut BMEdge`. Returns `true` on success,
    /// `false` when the operator cancelled (a no-op) or its init was rejected.
    pub fn bms_bridge_loops(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_pairs: bool,
        use_cyclic: bool,
        use_merge: bool,
        merge_factor: f32,
        twist_offset: c_int,
    ) -> bool;

    /// Capturing variant of [`bms_bridge_loops`] for the `faces.out` slot.
    ///
    /// Runs the same `bridge_loops` BMOP and copies the operator's `faces.out`
    /// slot — the faces created by the bridge — into the caller-supplied
    /// buffer `faces_out` of capacity `faces_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure, or when the operator cancelled (one of
    ///   the three validation failures), distinguishing the no-op from a
    ///   zero-face success.
    /// - `>= 0` on success: the *total* produced-face count. Up to
    ///   `min(total, faces_cap)` pointers are written to `faces_out` in the
    ///   slot's emit order; if `total > faces_cap` the buffer was undersized.
    ///
    /// `faces_out` may be null only when `faces_cap` is zero (size-probing).
    pub fn bms_bridge_loops_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_pairs: bool,
        use_cyclic: bool,
        use_merge: bool,
        merge_factor: f32,
        twist_offset: c_int,
        faces_out: *mut *mut BMFace,
        faces_cap: c_int,
    ) -> c_int;

    /// Capturing variant of [`bms_bridge_loops`] for the `edges.out` slot.
    ///
    /// Runs the same `bridge_loops` BMOP and copies the operator's `edges.out`
    /// slot — the rung edges created across the bridge — into the
    /// caller-supplied buffer `edges_out` of capacity `edges_cap` slots.
    ///
    /// Return value:
    /// - `-1` on operator init failure, or when the operator cancelled.
    /// - `>= 0` on success: the *total* produced-edge count. Up to
    ///   `min(total, edges_cap)` pointers are written to `edges_out` in the
    ///   slot's emit order; if `total > edges_cap` the buffer was undersized.
    ///
    /// `edges_out` may be null only when `edges_cap` is zero (size-probing).
    pub fn bms_bridge_loops_edges_out(
        bm: *mut BMesh,
        edges: *mut *mut BMEdge,
        edges_len: c_int,
        use_pairs: bool,
        use_cyclic: bool,
        use_merge: bool,
        merge_factor: f32,
        twist_offset: c_int,
        edges_out: *mut *mut BMEdge,
        edges_cap: c_int,
    ) -> c_int;
}

// ---- Convex hull ----

unsafe extern "C" {
    /// Invoke BMesh's `convex_hull` BMOP over `input` (a heterogeneous element
    /// buffer of verts, edges and faces, type-erased as `*mut BMHeader`), and
    /// read back its four output slots.
    ///
    /// - `input` may be null only when `input_len == 0`.
    /// - `use_existing_faces` — when true, hull triangles already covered by a
    ///   pre-existing face are not emitted.
    ///
    /// The four outputs are `geom.out` (everything on the hull),
    /// `geom_interior.out` (input elements left inside it), `geom_unused.out`
    /// (the completely unused subset of those), and `geom_holes.out` (input
    /// edges/faces that are part of the hull). Each is written type-erased into
    /// its `out_*` buffer; use [`bms_elem_htype`] to discriminate.
    ///
    /// For every slot, up to `*_cap` pointers are written and the slot's true
    /// length is reported through `r_*_len` (which may be null); a reported
    /// length exceeding its cap means the buffer was undersized. Each `out_*`
    /// buffer may be null only when its cap is zero (size-probing).
    ///
    /// The returned pointers borrow from `bm` and are invalidated by any
    /// subsequent mutation of it. Returns `0` on success, `-1` if the operator
    /// rejected the input.
    ///
    /// # Safety
    /// `bm` must be a valid mesh; `input` must point to `input_len` valid
    /// elements of that mesh; each non-null `out_*` must be writable for its
    /// stated capacity.
    #[allow(clippy::too_many_arguments)]
    pub fn bms_convex_hull(
        bm: *mut BMesh,
        input: *mut *mut BMHeader,
        input_len: c_int,
        use_existing_faces: bool,
        out_geom: *mut *mut BMHeader,
        out_geom_cap: c_int,
        r_geom_len: *mut c_int,
        out_interior: *mut *mut BMHeader,
        out_interior_cap: c_int,
        r_interior_len: *mut c_int,
        out_unused: *mut *mut BMHeader,
        out_unused_cap: c_int,
        r_unused_len: *mut c_int,
        out_holes: *mut *mut BMHeader,
        out_holes_cap: c_int,
        r_holes_len: *mut c_int,
    ) -> c_int;

    /// Compute the 3D convex hull of a raw point cloud, exposing the hull
    /// engine's facets directly. Pure geometry: no `BMesh` is involved. This is
    /// the same engine, on the same code path, that [`bms_convex_hull`] drives
    /// internally.
    ///
    /// Three parallel outputs describe the hull:
    ///
    /// - `out_orig_index[h]` — for hull vertex `h`, the index into `coords` of
    ///   the input point it came from. Length `*r_verts_len`.
    /// - `out_face_sizes[f]` — the loop length of hull facet `f`. Facets are the
    ///   engine's own, with coplanar facets already merged, so a facet need not
    ///   be a triangle. Length (the facet count) `*r_faces_len`.
    /// - `out_loops` — the facets' vertex loops concatenated in facet order:
    ///   facet `f` occupies the `out_face_sizes[f]` entries following those of
    ///   facets `0..f`. Each entry is a *hull* vertex index — an index into
    ///   `out_orig_index`, not into `coords`. Total length `*r_loops_len`.
    ///
    /// Loops are reported verbatim: the engine's facet order, loop start vertex
    /// and winding are preserved exactly, with no sorting, rotation, re-merging
    /// or filtering.
    ///
    /// For each output, up to its `*_cap` entries are written and the true
    /// length is reported through the matching `r_*_len` (which may be null); a
    /// reported length exceeding its cap means the buffer was undersized. A
    /// facet's loop is written only if it fits whole, so `out_loops` never holds
    /// a partial loop. Passing all three caps as zero probes the sizes.
    ///
    /// A hull needs at least four non-coplanar points; for empty or degenerate
    /// input the facet count may legitimately be zero (with a non-empty vertex
    /// list). That is not an error. Returns `0` on success, `-1` if the input
    /// was rejected (null `coords` with non-zero `coords_len`, or a negative
    /// length or capacity).
    ///
    /// # Safety
    /// `coords` must point to `coords_len` points; each non-null output buffer
    /// must be writable for its stated capacity.
    #[allow(clippy::too_many_arguments)]
    pub fn bms_convex_hull_compute(
        coords: *const [f32; 3],
        coords_len: c_int,
        out_orig_index: *mut c_int,
        out_verts_cap: c_int,
        r_verts_len: *mut c_int,
        out_loops: *mut c_int,
        out_loops_cap: c_int,
        r_loops_len: *mut c_int,
        out_face_sizes: *mut c_int,
        out_faces_cap: c_int,
        r_faces_len: *mut c_int,
    ) -> c_int;
}

// ---- Delimit bits for `bms_dissolve_limit` ----
//
// Bitmask values matching BMesh's `BMO_Delimit` enum. Combine with `|`.
pub const BMS_DELIM_NORMAL: c_int = 1 << 0;
pub const BMS_DELIM_MATERIAL: c_int = 1 << 1;
pub const BMS_DELIM_SEAM: c_int = 1 << 2;
pub const BMS_DELIM_SHARP: c_int = 1 << 3;
pub const BMS_DELIM_UV: c_int = 1 << 4;

// ---- Quad corner types for `bms_subdivide_edges` ----
//
// Values matching BMesh's quad innervert enum, selecting the fill pattern
// applied when a quad is cut on a single corner.
pub const BMS_SUBD_CORNER_INNERVERT: c_int = 0;
pub const BMS_SUBD_CORNER_PATH: c_int = 1;
pub const BMS_SUBD_CORNER_FAN: c_int = 2;
pub const BMS_SUBD_CORNER_STRAIGHT_CUT: c_int = 3;

// ---- Smooth-falloff curves for `bms_subdivide_edges` ----
//
// Values matching BMesh's subdivide falloff enum, shaping the curve applied
// to the smoothing offset of newly created vertices. Note the gap at 5/6:
// the enum reserves 7 for the inverse-square curve.
pub const BMS_SUBD_FALLOFF_SMOOTH: c_int = 0;
pub const BMS_SUBD_FALLOFF_SPHERE: c_int = 1;
pub const BMS_SUBD_FALLOFF_ROOT: c_int = 2;
pub const BMS_SUBD_FALLOFF_SHARP: c_int = 3;
pub const BMS_SUBD_FALLOFF_LIN: c_int = 4;
pub const BMS_SUBD_FALLOFF_INVSQUARE: c_int = 7;

// ---- Interpolation modes for `bms_subdivide_edgering` ----
//
// Values matching BMesh's edge-ring interpolation enum, selecting how the
// geometry inserted across the ring is shaped.
pub const BMS_RING_INTERP_LINEAR: c_int = 0;
pub const BMS_RING_INTERP_PATH: c_int = 1;
pub const BMS_RING_INTERP_SURFACE: c_int = 2;

// ---- Counts ----

unsafe extern "C" {
    pub fn bms_totvert(bm: *mut BMesh) -> c_int;
    pub fn bms_totedge(bm: *mut BMesh) -> c_int;
    pub fn bms_totface(bm: *mut BMesh) -> c_int;
    pub fn bms_totloop(bm: *mut BMesh) -> c_int;
}

// ---- Render-time tessellation ----
//
// `bms_mesh_calc_tessellation` fills a caller-allocated buffer with
// `bms_mesh_calc_looptri_count(bm)` triples of `[*mut BMLoop; 3]`,
// where each triple references three loops of an existing face in the
// mesh. The mesh itself is not modified. Each face contributes
// `face.len - 2` consecutive triples; the per-face order matches BMesh's
// internal iteration order (`BM_ITER_MESH(BM_FACES_OF_MESH)`).

unsafe extern "C" {
    /// Number of looptri triples produced by `bms_mesh_calc_tessellation`
    /// on the current mesh. Equals `totloop - 2 * totface`. Returns 0 for
    /// an empty mesh.
    pub fn bms_mesh_calc_looptri_count(bm: *mut BMesh) -> c_int;

    /// Compute render-time looptri tessellation. `out_tris` must point to
    /// a buffer of at least `bms_mesh_calc_looptri_count(bm)` triples,
    /// each a `[*mut BMLoop; 3]`. The buffer is overwritten in place; the
    /// mesh is not modified.
    pub fn bms_mesh_calc_tessellation(bm: *mut BMesh, out_tris: *mut [*mut BMLoop; 3]);
}

// ---- Destructive per-face triangulation ----
//
// `bms_face_triangulate` triangulates a single face in place. The five
// `BMS_TRIANGULATE_QUAD_*` values select the diagonal for a quad input;
// the two `BMS_TRIANGULATE_NGON_*` values select the algorithm for an
// n-gon input. The integer values are part of the FFI contract and must
// match the BMesh-side `MOD_TRIANGULATE_QUAD_*` / `MOD_TRIANGULATE_NGON_*`
// enums.

/// Quad diagonal: pick the diagonal that maximises a "beauty" metric.
pub const BMS_TRIANGULATE_QUAD_BEAUTY: c_int = 0;
/// Quad diagonal: always use the (0, 2) diagonal.
pub const BMS_TRIANGULATE_QUAD_FIXED: c_int = 1;
/// Quad diagonal: alternate between (0, 2) and (1, 3) per face.
pub const BMS_TRIANGULATE_QUAD_ALTERNATE: c_int = 2;
/// Quad diagonal: pick the shorter of the two diagonals.
pub const BMS_TRIANGULATE_QUAD_SHORTEDGE: c_int = 3;
/// Quad diagonal: pick the longer of the two diagonals.
pub const BMS_TRIANGULATE_QUAD_LONGEDGE: c_int = 4;

/// N-gon algorithm: polyfill followed by edge-flip beautification.
pub const BMS_TRIANGULATE_NGON_BEAUTY: c_int = 0;
/// N-gon algorithm: simple ear-clipping (no beautification pass).
pub const BMS_TRIANGULATE_NGON_EARCLIP: c_int = 1;

unsafe extern "C" {
    /// Triangulate a single face in place. `quad_method` and `ngon_method`
    /// must be one of the `BMS_TRIANGULATE_QUAD_*` / `BMS_TRIANGULATE_NGON_*`
    /// constants.
    ///
    /// When `r_faces_new` is non-null, it must point to a caller-allocated
    /// buffer of at least `f.len - 3` `*mut BMFace` slots and
    /// `*r_faces_new_tot` must be set to `f.len - 3` on entry. On return,
    /// `*r_faces_new_tot` holds the count of new faces written. This count is
    /// always exactly `f.len - 3`: one new face is emitted for every triangle
    /// except the final one, which reuses the input face's storage in place.
    /// Triangles that turn out to coincide with a face already in the mesh do
    /// **not** shorten this count; they are recorded separately and are only
    /// observable through [`bms_face_triangulate_with_doubles`].
    ///
    /// Both `r_faces_new` and `r_faces_new_tot` may be null when the new-face
    /// list is not needed. `use_tag` causes the new faces and edges to be
    /// marked with `BM_ELEM_TAG`.
    ///
    /// Coincident-triangle input is handled safely (no crash); any detected
    /// duplicates are simply discarded. Use
    /// [`bms_face_triangulate_with_doubles`] to recover them.
    pub fn bms_face_triangulate(
        bm: *mut BMesh,
        f: *mut BMFace,
        quad_method: c_int,
        ngon_method: c_int,
        use_tag: bool,
        r_faces_new: *mut *mut BMFace,
        r_faces_new_tot: *mut c_int,
    );

    /// As [`bms_face_triangulate`], but additionally reports the set of faces
    /// that BMesh's radial-walk doubles-detection flags as coincident: a
    /// would-be-new triangle whose three vertices already span an existing
    /// triangle in the mesh.
    ///
    /// `r_faces_new` / `r_faces_new_tot` behave exactly as in
    /// [`bms_face_triangulate`].
    ///
    /// When `r_faces_double` is non-null it must point to a caller-allocated
    /// buffer of `*mut BMFace` slots, and `*r_faces_double_tot` must hold that
    /// buffer's capacity on entry. At most `f.len - 2` duplicates can be
    /// reported, so a buffer of that size never truncates. On return,
    /// `*r_faces_double_tot` holds the number of coincident faces detected; if
    /// that exceeds the capacity, only the first `capacity` entries were
    /// written. Each written entry is one of the faces involved in a
    /// coincidence, and its vertices match the pre-existing face it coincided
    /// with (read them through the element-query bindings).
    ///
    /// `r_faces_double` and `r_faces_double_tot` may both be null to discard
    /// the duplicate set. Coincident-triangle input never crashes regardless.
    pub fn bms_face_triangulate_with_doubles(
        bm: *mut BMesh,
        f: *mut BMFace,
        quad_method: c_int,
        ngon_method: c_int,
        use_tag: bool,
        r_faces_new: *mut *mut BMFace,
        r_faces_new_tot: *mut c_int,
        r_faces_double: *mut *mut BMFace,
        r_faces_double_tot: *mut c_int,
    );
}

// ---- Snapshot: flat-buffer mesh export ----
//
// Caller pre-sizes the buffers via the tot* functions, then calls bms_snapshot
// to fill them in. Returns false if any buffer was too small. Buffer layout:
//
//   out_verts: 3 f32 per vertex
//   out_edges: 2 vertex-index per edge
//   out_face_offsets: 1 i32 per face — index into out_face_verts of that face's first vert
//   out_face_verts: face vertex indices, concatenated
//
// Vertex indices in the returned arrays are dense (assigned 0..tot_vert in
// the order vertices appear in `BM_ITER_MESH(BM_VERTS_OF_MESH)`).

unsafe extern "C" {
    pub fn bms_snapshot(
        bm: *mut BMesh,
        out_verts: *mut f32,
        out_verts_cap: c_int,
        out_edges: *mut c_int,
        out_edges_cap: c_int,
        out_face_offsets: *mut c_int,
        out_face_offsets_cap: c_int,
        out_face_verts: *mut c_int,
        out_face_verts_cap: c_int,
        out_face_lens: *mut c_int,
        out_face_lens_cap: c_int,
        // Optional: pass null + 0 to skip; otherwise must be totface*3 floats.
        out_face_normals: *mut f32,
        out_face_normals_cap: c_int,
    ) -> bool;

    /// Walks all faces and calls `BM_face_normal_update` on each. Does NOT
    /// recompute vertex normals; use [`bms_mesh_vert_normals_update`] when
    /// vertex normals are needed.
    pub fn bms_mesh_normals_update(bm: *mut BMesh);

    /// Recomputes every vertex's stored normal across the whole mesh, writing
    /// each into the vertex's `no` field. Vertex normals are accumulated
    /// serially from incident faces (whose normals are refreshed in the same
    /// pass), so this does not require any task-scheduler symbols and is
    /// correct even when face normals were stale on entry. `bm` must be a
    /// valid, non-null mesh pointer.
    pub fn bms_mesh_vert_normals_update(bm: *mut BMesh);

    /// Refreshes every stored normal in the mesh, writing each face's and
    /// each vertex's `no` field. Faces are all recomputed first; each vertex
    /// normal then becomes the normalised sum of its incident face normals,
    /// weighted by the face's corner angle at that vertex. A vertex with no
    /// incident face (wire or isolated), or whose weighted sum is zero, gets
    /// its normalised coordinate rather than zero (a vertex at the origin
    /// therefore stays zero). Hidden elements are included. Unlike
    /// [`bms_mesh_normals_update`] (faces only) and
    /// [`bms_mesh_vert_normals_update`] (leaves wire/isolated vertices at
    /// zero), this matches BMesh's whole-mesh normal update. `bm` must be a
    /// valid, non-null mesh pointer.
    pub fn bms_mesh_normals_update_all(bm: *mut BMesh);

    /// Copies each vertex's stored normal (`v->no`) into `out_vert_normals`
    /// as 3 contiguous floats per vert, in the same vertex iteration order
    /// as [`bms_snapshot`]'s position read-back. `out_cap` is the writable
    /// float capacity and must be at least `3 * totvert`; if it is smaller
    /// nothing is written. Does NOT recompute normals — call
    /// [`bms_mesh_vert_normals_update`] first if they may be stale. Returns
    /// the true vertex count, so a return value greater than `out_cap / 3`
    /// signals truncation. `out_vert_normals` must be valid for `out_cap`
    /// floats; `bm` must be a valid, non-null mesh pointer.
    pub fn bms_vert_normals_read(
        bm: *mut BMesh,
        out_vert_normals: *mut f32,
        out_cap: c_int,
    ) -> c_int;

    /// Copies each face's material-slot index (`mat_nr`) into `out` as one
    /// `c_short` per face, in the same face iteration order as
    /// [`bms_snapshot`]'s face read-back, so the i-th written value
    /// corresponds to the i-th snapshot face. Up to `out_cap` values are
    /// written; the true face count is always returned, so a return value
    /// greater than `out_cap` signals truncation. `out` must be valid for
    /// `out_cap` `c_short`s, or may be null when `out_cap` is 0 to obtain
    /// just the count. `bm` must be a valid, non-null mesh pointer.
    pub fn bms_faces_read_mat_nr(
        bm: *mut BMesh,
        out: *mut std::os::raw::c_short,
        out_cap: c_int,
    ) -> c_int;

    /// Copies each edge's header flags (`hflag`) into `out` as one `c_int`
    /// per edge, in the same edge iteration order as [`bms_snapshot`]'s edge
    /// read-back, so the i-th written value corresponds to the i-th snapshot
    /// edge. The flags are a bitfield (`BM_ELEM_SELECT`, `BM_ELEM_SEAM`,
    /// `BM_ELEM_SMOOTH`, etc.). Up to `out_cap` values are written; the true
    /// edge count is always returned, so a return value greater than `out_cap`
    /// signals truncation. `out` must be valid for `out_cap` `c_int`s, or may
    /// be null when `out_cap` is 0 to obtain just the count. `bm` must be a
    /// valid, non-null mesh pointer.
    pub fn bms_edges_read_hflag(bm: *mut BMesh, out: *mut c_int, out_cap: c_int) -> c_int;

    /// Copies each face's header flags (`hflag`) into `out` as one `c_int`
    /// per face, in the same face iteration order as [`bms_snapshot`]'s face
    /// read-back, so the i-th written value corresponds to the i-th snapshot
    /// face. The flags are a bitfield (`BM_ELEM_SELECT`, `BM_ELEM_SMOOTH`,
    /// etc.). Up to `out_cap` values are written; the true face count is
    /// always returned, so a return value greater than `out_cap` signals
    /// truncation. `out` must be valid for `out_cap` `c_int`s, or may be null
    /// when `out_cap` is 0 to obtain just the count. `bm` must be a valid,
    /// non-null mesh pointer.
    pub fn bms_faces_read_hflag(bm: *mut BMesh, out: *mut c_int, out_cap: c_int) -> c_int;
}

// ---- Customdata layer access ----

/// CD layer-type constants. These mirror Blender's `eCustomDataType` integer
/// values directly.
#[repr(i32)]
pub enum CdType {
    /// `CD_PROP_FLOAT`
    Float = 10,
    /// `CD_PROP_INT32`
    Int32 = 11,
    /// `CD_PROP_BYTE_COLOR` — 4× `u8` (r, g, b, a), 4 bytes per element.
    ByteColor = 17,
    /// `CD_PROP_COLOR` — 4× `f32`.
    Color = 47,
    /// `CD_PROP_FLOAT3`
    Float3 = 48,
    /// `CD_PROP_FLOAT2`
    Float2 = 49,
}

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BmsDomain {
    Vert = 0,
    Edge = 1,
    Loop = 2,
    Face = 3,
}

impl BmsDomain {
    /// Every domain, in the order of their `c_int` encoding.
    pub const ALL: [BmsDomain; 4] = [
        BmsDomain::Vert,
        BmsDomain::Edge,
        BmsDomain::Loop,
        BmsDomain::Face,
    ];
}

/// Capacity of a name buffer that holds any CD layer name, NUL included
/// (Blender's `MAX_CUSTOMDATA_LAYER_NAME`). Pass a buffer this size to
/// [`bms_layer_info`] to never truncate.
pub const BMS_LAYER_NAME_CAP: usize = 68;

/// Classification of the `eCustomDataType` codes reported by
/// [`bms_layer_info`].
///
/// | Variant      | Type code | Per-element value              |
/// |--------------|-----------|--------------------------------|
/// | `Float`      | 10 `CD_PROP_FLOAT`      | `f32`            |
/// | `Int32`      | 11 `CD_PROP_INT32`      | `i32`            |
/// | `ByteColor`  | 17 `CD_PROP_BYTE_COLOR` | `[u8; 4]` (rgba) |
/// | `FloatColor` | 47 `CD_PROP_COLOR`      | `[f32; 4]` (rgba)|
/// | `Float3`     | 48 `CD_PROP_FLOAT3`     | `[f32; 3]`       |
/// | `Float2`     | 49 `CD_PROP_FLOAT2`     | `[f32; 2]`       |
/// | `Bool`       | 50 `CD_PROP_BOOL`       | one byte, 0 / 1  |
/// | `Other(t)`   | any other code `t`      | not interpreted  |
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayerKind {
    Float,
    Int32,
    Bool,
    Float2,
    Float3,
    ByteColor,
    FloatColor,
    /// Any type code without a variant above (e.g. deform weights,
    /// `CD_PROP_INT8`, quaternions); carries the raw code.
    Other(c_int),
}

impl LayerKind {
    /// Classify a raw `eCustomDataType` code.
    pub fn from_cd_type(code: c_int) -> LayerKind {
        match code {
            10 => LayerKind::Float,
            11 => LayerKind::Int32,
            17 => LayerKind::ByteColor,
            47 => LayerKind::FloatColor,
            48 => LayerKind::Float3,
            49 => LayerKind::Float2,
            50 => LayerKind::Bool,
            other => LayerKind::Other(other),
        }
    }

    /// The raw `eCustomDataType` code, suitable for [`bms_layer_add_named`].
    pub fn cd_type(self) -> c_int {
        match self {
            LayerKind::Float => 10,
            LayerKind::Int32 => 11,
            LayerKind::ByteColor => 17,
            LayerKind::FloatColor => 47,
            LayerKind::Float3 => 48,
            LayerKind::Float2 => 49,
            LayerKind::Bool => 50,
            LayerKind::Other(code) => code,
        }
    }
}

unsafe extern "C" {
    /// Register a named CD layer on `domain`. Returns the byte offset of
    /// the new layer inside an element's CD block, or `-1` on error.
    pub fn bms_layer_add_named(
        bm: *mut BMesh,
        domain: c_int,
        type_: c_int,
        name: *const std::os::raw::c_char,
    ) -> c_int;

    /// Read/write typed CD values at a given layer offset on any BM
    /// element. `elem` may be any of `*mut BMVert`/`BMEdge`/`BMLoop`/`BMFace`;
    /// the wrappers dereference via the uniform `BMHead.data` prefix.
    pub fn bms_elem_get_float(elem: *mut std::ffi::c_void, offset: c_int, out: *mut f32);
    pub fn bms_elem_set_float(elem: *mut std::ffi::c_void, offset: c_int, value: f32);
    pub fn bms_elem_get_float2(elem: *mut std::ffi::c_void, offset: c_int, out: *mut f32);
    pub fn bms_elem_set_float2(elem: *mut std::ffi::c_void, offset: c_int, value: *const f32);
    pub fn bms_elem_get_float3(elem: *mut std::ffi::c_void, offset: c_int, out: *mut f32);
    pub fn bms_elem_set_float3(elem: *mut std::ffi::c_void, offset: c_int, value: *const f32);
    pub fn bms_elem_get_float4(elem: *mut std::ffi::c_void, offset: c_int, out: *mut f32);
    pub fn bms_elem_set_float4(elem: *mut std::ffi::c_void, offset: c_int, value: *const f32);
    pub fn bms_elem_get_int(elem: *mut std::ffi::c_void, offset: c_int, out: *mut c_int);
    pub fn bms_elem_set_int(elem: *mut std::ffi::c_void, offset: c_int, value: c_int);

    /// Number of elements of `domain` currently in the mesh (matches the
    /// matching `bm->tot*` field). Returns `-1` for an invalid domain.
    pub fn bms_domain_elem_count(bm: *mut BMesh, domain: c_int) -> c_int;

    /// Look up a CD layer's byte offset by `(domain, type, name)` without
    /// adding it. Returns the offset if a matching layer exists, or `-1`
    /// if no such layer is registered. Read-only.
    pub fn bms_layer_find_offset_named(
        bm: *mut BMesh,
        domain: c_int,
        type_: c_int,
        name: *const std::os::raw::c_char,
    ) -> c_int;

    /// Number of CD layers on `domain` (a [`BmsDomain`] encoding), of every
    /// type, named or not. Returns `-1` for an invalid domain. `bm` must be
    /// a valid, non-null mesh pointer.
    pub fn bms_layer_count(bm: *mut BMesh, domain: c_int) -> c_int;

    /// Describe the `index`-th CD layer of `domain`, `index` in
    /// `0..bms_layer_count(bm, domain)`. Writes the raw type code (classify
    /// it with [`LayerKind::from_cd_type`]) to `*out_type` and the block
    /// offset (usable with `bms_elem_get_*` / `bms_layer_read_*`) to
    /// `*out_offset`; either may be null. With `name_cap > 0`, `name_buf`
    /// must be valid for `name_cap` bytes and receives the name truncated
    /// to `name_cap - 1` bytes plus a NUL ([`BMS_LAYER_NAME_CAP`] never
    /// truncates); `name_buf` may be null when `name_cap` is 0. Returns the
    /// untruncated name length (`0` for an unnamed layer) or `-1` for an
    /// invalid domain / out-of-range index. Indices are only stable until
    /// the next layer is added.
    pub fn bms_layer_info(
        bm: *mut BMesh,
        domain: c_int,
        index: c_int,
        out_type: *mut c_int,
        out_offset: *mut c_int,
        name_buf: *mut std::os::raw::c_char,
        name_cap: c_int,
    ) -> c_int;

    /// Read every element-of-`domain`'s CD value at `offset` into a flat
    /// float buffer, in `BM_ITER_MESH` order. `components` is 1/2/3/4
    /// (matching `bms_elem_get_floatN`); the function writes
    /// `bms_domain_elem_count(bm, domain) * components` floats. For loops
    /// the iteration order is faces in `BM_ITER_MESH(BM_FACES_OF_MESH)`
    /// order, then each face's loop cycle starting at
    /// `BM_FACE_FIRST_LOOP` — the same layout `bms_snapshot` uses for
    /// `face_verts`. Returns `false` on an invalid domain / unsupported
    /// component count / buffer too small.
    pub fn bms_layer_read_floats(
        bm: *mut BMesh,
        domain: c_int,
        offset: c_int,
        components: c_int,
        out_floats: *mut f32,
        out_floats_cap: c_int,
    ) -> bool;

    /// Read every element-of-`domain`'s `CD_PROP_INT32` value at `offset`
    /// into a flat int buffer, in the same iteration order as
    /// [`bms_layer_read_floats`]. Returns `false` on an invalid domain or
    /// buffer too small.
    pub fn bms_layer_read_ints(
        bm: *mut BMesh,
        domain: c_int,
        offset: c_int,
        out_ints: *mut c_int,
        out_ints_cap: c_int,
    ) -> bool;

    /// Read every element-of-`domain`'s `CD_PROP_BOOL` value at `offset`
    /// into a flat byte buffer (`0` / `1`), in the same iteration order as
    /// [`bms_layer_read_floats`]. Returns `false` on an invalid domain or
    /// buffer too small.
    pub fn bms_layer_read_bools(
        bm: *mut BMesh,
        domain: c_int,
        offset: c_int,
        out_bools: *mut u8,
        out_bools_cap: c_int,
    ) -> bool;

    /// Read the one-byte `CD_PROP_BOOL` value at `offset` on any BM element,
    /// as `0` / `1`.
    pub fn bms_elem_get_bool(elem: *mut std::ffi::c_void, offset: c_int, out: *mut u8);

    /// Write the one-byte `CD_PROP_BOOL` value at `offset` on any BM element
    /// (`0` = false, non-zero = true).
    ///
    /// A `CD_PROP_BOOL` slot is **one byte**; do not use [`bms_elem_set_int`]
    /// on one, as the four-byte store would overrun into the neighbouring
    /// layer's slot.
    pub fn bms_elem_set_bool(elem: *mut std::ffi::c_void, offset: c_int, value: u8);

    /// Read the `CD_PROP_BYTE_COLOR` value at `offset` on any BM element.
    /// `out` must be valid for 4 `u8`s — the layer stores four one-byte lanes
    /// (r, g, b, a), 4 bytes in total.
    pub fn bms_elem_get_byte_color(elem: *mut std::ffi::c_void, offset: c_int, out: *mut u8);

    /// Write the `CD_PROP_BYTE_COLOR` value at `offset` on any BM element.
    /// `value` must be valid for 4 `u8`s (r, g, b, a).
    ///
    /// A `CD_PROP_BYTE_COLOR` slot is **4 lanes × 1 byte = 4 bytes**; do not
    /// use [`bms_elem_set_float4`] on one, as its 16-byte store would overrun
    /// the slot by 12 bytes into the neighbouring layer.
    pub fn bms_elem_set_byte_color(
        elem: *mut std::ffi::c_void,
        offset: c_int,
        value: *const u8,
    );

    /// Read every element-of-`domain`'s `CD_PROP_BYTE_COLOR` value at
    /// `offset` into a flat byte buffer, in the same iteration order as
    /// [`bms_layer_read_floats`]. Writes 4 lanes (r, g, b, a) per element
    /// contiguously, so `out_bytes` must be valid for
    /// `bms_domain_elem_count(bm, domain) * 4` `u8`s. Returns `false` on an
    /// invalid domain or buffer too small.
    pub fn bms_layer_read_byte_colors(
        bm: *mut BMesh,
        domain: c_int,
        offset: c_int,
        out_bytes: *mut u8,
        out_bytes_cap: c_int,
    ) -> bool;

    // ---- Deform-weight (vertex group) layer, `CD_MDEFORMVERT` ----
    //
    // Each vertex's value is a variable-length list of (group index, weight)
    // entries. The layer type is a singleton (at most one per domain) and
    // carries no name; group indices are plain `u32`s with no meaning to the
    // mesh kernel.

    /// Add the deform-weight layer to the vertex domain if it is absent.
    /// Returns its byte offset in a vertex's custom-data block (the existing
    /// layer's offset when already present), or `-1` on failure. Every vertex
    /// starts with an empty entry list.
    pub fn bms_deform_layer_ensure(bm: *mut BMesh) -> c_int;

    /// Byte offset of the vertex domain's deform-weight layer, or `-1` when
    /// the mesh has none. Read-only.
    pub fn bms_deform_layer_offset(bm: *mut BMesh) -> c_int;

    /// Replace `v`'s entry list with `count` entries stored in the given
    /// order (`groups[i]`, `weights[i]`). Stored verbatim: duplicate groups,
    /// negative weights and weights above 1 are kept. `count == 0` empties
    /// the list (the pointers may then be null).
    pub fn bms_vert_deform_set(
        v: *mut BMVert,
        offset: c_int,
        groups: *const u32,
        weights: *const f32,
        count: c_int,
    );

    /// Read `v`'s entry list in stored order. Writes the first
    /// `min(len, out_cap)` entries and returns the full length; call with
    /// `out_cap == 0` and null buffers to probe the length.
    pub fn bms_vert_deform_get(
        v: *const BMVert,
        offset: c_int,
        out_groups: *mut u32,
        out_weights: *mut f32,
        out_cap: c_int,
    ) -> c_int;

    /// Read every vertex's entry list in `BM_ITER_MESH` vertex order (the
    /// order `bms_snapshot` writes vertices in): `out_row_lens[i]` is vertex
    /// `i`'s list length and the entries follow back to back in stored order.
    /// Returns the total entry count, or `-1` for a negative `offset`.
    /// Nothing is written unless `out_row_lens_cap >= totvert` and
    /// `out_entries_cap >=` the returned total.
    pub fn bms_deform_read_all(
        bm: *mut BMesh,
        offset: c_int,
        out_row_lens: *mut c_int,
        out_row_lens_cap: c_int,
        out_groups: *mut u32,
        out_weights: *mut f32,
        out_entries_cap: c_int,
    ) -> c_int;

    /// Blend the vertex-domain custom data of `count` source vertices into
    /// `dst`, running each layer type's own interpolation with the per-source
    /// `weights` (null = uniform `1 / count`). Layer types with no
    /// interpolation are left untouched on `dst`. `dst` may be one of the
    /// sources. No-op when `count <= 0`.
    pub fn bms_vert_data_interp(
        bm: *mut BMesh,
        sources: *const *mut BMVert,
        weights: *const f32,
        count: c_int,
        dst: *mut BMVert,
    );
}

// ---- Region-inset customdata-merge trace ----

/// One per-corner customdata-merge invocation recorded by
/// [`bms_inset_region_merge_trace`].
///
/// Each of the four loops is identified by its owning face index and its
/// corner-vertex index (both `BM_elem_index` values, valid once the trace
/// call has rebuilt the index tables). `*_pre` / `*_post` are the traced
/// layer's value on that loop before and after the merge writes; `comps`
/// is the layer's component count (1..=4) with unused components zeroed.
/// Any index field is `-1` if its loop was not captured.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BmsMergeInvocation {
    pub vert_index: c_int,
    pub a_inner_face: c_int,
    pub a_inner_corner_vert: c_int,
    pub b_inner_face: c_int,
    pub b_inner_corner_vert: c_int,
    pub a_inner_inset_face: c_int,
    pub a_inner_inset_corner_vert: c_int,
    pub b_inner_inset_face: c_int,
    pub b_inner_inset_corner_vert: c_int,
    pub a_inner_pre: [f32; 4],
    pub a_inner_post: [f32; 4],
    pub b_inner_pre: [f32; 4],
    pub b_inner_post: [f32; 4],
    pub a_inner_inset_pre: [f32; 4],
    pub a_inner_inset_post: [f32; 4],
    pub b_inner_inset_pre: [f32; 4],
    pub b_inner_inset_post: [f32; 4],
    pub comps: c_int,
}

/// Callee-allocated array of merge invocations. Zero-initialise (e.g. via
/// [`Default`]) before passing to [`bms_inset_region_merge_trace`]; the
/// callee fills `invocations` with `len` records and the buffer must be
/// released with [`bms_merge_trace_free`].
#[repr(C)]
#[derive(Debug)]
pub struct BmsMergeTrace {
    pub invocations: *mut BmsMergeInvocation,
    pub len: c_int,
    pub cap: c_int,
}

impl Default for BmsMergeTrace {
    fn default() -> Self {
        Self {
            invocations: std::ptr::null_mut(),
            len: 0,
            cap: 0,
        }
    }
}

unsafe extern "C" {
    /// Run region inset with interpolation enabled and record every
    /// per-corner customdata-merge invocation it performs. The mesh is
    /// mutated exactly as `inset_region` mutates it.
    ///
    /// # Safety
    /// `bm` must be a valid mesh and `out` a valid, zero-initialised
    /// [`BmsMergeTrace`]. `faces` must point to `faces_len` valid
    /// `*mut BMHeader` (faces) belonging to `bm`. `flags` is a bitmask
    /// (bit 0 `use_boundary`, bit 1 `use_even_offset`, bit 2
    /// `use_relative_offset`, bit 3 `use_edge_rail`, bit 4 `use_outset`);
    /// interpolation is always enabled. `layer_name` may be null; otherwise
    /// it names the loop layer to trace (first matching float2 / float3 /
    /// float / color layer). Returns `1` on success, `0` if the operator
    /// rejected the input, `-1` on a null `bm` / `out`. On success `out`
    /// owns a heap allocation that must be released with
    /// [`bms_merge_trace_free`].
    pub fn bms_inset_region_merge_trace(
        bm: *mut BMesh,
        faces: *mut *mut BMHeader,
        faces_len: c_int,
        thickness: f32,
        depth: f32,
        flags: c_int,
        layer_name: *const std::os::raw::c_char,
        out: *mut BmsMergeTrace,
    ) -> c_int;

    /// Release the callee allocation held by a [`BmsMergeTrace`] and reset
    /// it to empty.
    ///
    /// # Safety
    /// `out` must be a [`BmsMergeTrace`] previously filled by
    /// [`bms_inset_region_merge_trace`], or zero-initialised. Safe to call
    /// twice (idempotent).
    pub fn bms_merge_trace_free(out: *mut BmsMergeTrace);
}

// ---- Whole-mesh traversal micro-workloads ----
//
// Each function runs a complete read-only traversal natively inside the
// shim, so a single FFI crossing covers the whole walk and timing it
// measures BMesh's own iteration cost rather than per-element call
// overhead.

unsafe extern "C" {
    /// For every vertex, walk its disk cycle (the per-vertex cycle of
    /// incident edges) and count the edges visited; returns the total
    /// summed over all vertices (`2 * totedge`). The mesh is not modified.
    /// `bm` must be a valid mesh.
    pub fn bms_bench_disk_walk_sum(bm: *mut BMesh) -> u64;

    /// For every edge, walk its radial cycle (the per-edge cycle of
    /// incident face loops) and count the loops visited; returns the total
    /// summed over all edges (`totloop`). The mesh is not modified. `bm`
    /// must be a valid mesh.
    pub fn bms_bench_radial_walk_sum(bm: *mut BMesh) -> u64;

    /// Sum `co[0] + co[1] + co[2]` over every vertex, accumulated in
    /// `f64`. A whole-mesh read checksum whose result depends on every
    /// coordinate, making it a convenient optimisation barrier for timed
    /// reads. The mesh is not modified. `bm` must be a valid mesh.
    pub fn bms_bench_vert_position_sum(bm: *mut BMesh) -> f64;
}

// ---- Guarded-allocator bookkeeping ----
//
// BMesh routes its allocations through the vendored guarded allocator
// (MEM_* / BLI_mempool on top of MEM_*), so reading these counters before
// and after an operation observes its allocation delta. The counters are
// process-global and cover every MEM_* user in the binary; concurrent
// allocator activity on other threads shows up in the deltas.

unsafe extern "C" {
    /// Number of memory blocks currently live in the guarded allocator.
    pub fn bms_mem_blocks_in_use() -> c_uint;

    /// Total bytes currently live in the guarded allocator.
    pub fn bms_mem_in_use() -> usize;
}

pub mod owned;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edge_verts_reads_endpoints() {
        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            let co_a = [1.0f32, 2.0, 3.0];
            let co_b = [4.0f32, 5.0, 6.0];
            let v1 = bms_vert_create(bm, co_a.as_ptr());
            let v2 = bms_vert_create(bm, co_b.as_ptr());
            assert!(!v1.is_null());
            assert!(!v2.is_null());

            let e = bms_edge_create(bm, v1, v2, false);
            assert!(!e.is_null());

            let mut out_v1: *mut BMVert = core::ptr::null_mut();
            let mut out_v2: *mut BMVert = core::ptr::null_mut();
            bms_edge_verts(e, &mut out_v1, &mut out_v2);

            assert_eq!(out_v1, v1);
            assert_eq!(out_v2, v2);

            let mut read_a = [0.0f32; 3];
            let mut read_b = [0.0f32; 3];
            bms_vert_co(out_v1, read_a.as_mut_ptr());
            bms_vert_co(out_v2, read_b.as_mut_ptr());
            assert_eq!(read_a, co_a);
            assert_eq!(read_b, co_b);

            bms_mesh_free(bm);
        }
    }

    #[test]
    fn subdivide_edgering_out_captures_fill_faces() {
        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            // Build a flat strip of two quads sharing a middle edge:
            //
            //   col0top --- col1top --- col2top
            //     |   quad0   |   quad1   |
            //   col0bot --- col1bot --- col2bot
            //
            // The three vertical edges (col0/col1/col2) form the edge-ring
            // that `subdivide_edgering` subdivides.
            let mut verts = [core::ptr::null_mut::<BMVert>(); 6];
            let coords: [[f32; 3]; 6] = [
                [0.0, 0.0, 0.0], // 0: col0bot
                [0.0, 1.0, 0.0], // 1: col0top
                [1.0, 0.0, 0.0], // 2: col1bot
                [1.0, 1.0, 0.0], // 3: col1top
                [2.0, 0.0, 0.0], // 4: col2bot
                [2.0, 1.0, 0.0], // 5: col2top
            ];
            for (slot, co) in verts.iter_mut().zip(coords.iter()) {
                *slot = bms_vert_create(bm, co.as_ptr());
                assert!(!slot.is_null());
            }

            let quad0 = [verts[0], verts[2], verts[3], verts[1]];
            let quad1 = [verts[2], verts[4], verts[5], verts[3]];
            let f0 = bms_face_create_verts(bm, quad0.as_ptr(), 4, true);
            let f1 = bms_face_create_verts(bm, quad1.as_ptr(), 4, true);
            assert!(!f0.is_null());
            assert!(!f1.is_null());

            // The vertical rung edges form the ring.
            let ring_edge_0 = bms_edge_exists(verts[0], verts[1]);
            let ring_edge_1 = bms_edge_exists(verts[2], verts[3]);
            let ring_edge_2 = bms_edge_exists(verts[4], verts[5]);
            assert!(!ring_edge_0.is_null());
            assert!(!ring_edge_1.is_null());
            assert!(!ring_edge_2.is_null());

            let mut ring_edges = [ring_edge_0, ring_edge_1, ring_edge_2];

            let cuts = 2;
            let mut out_buf = [core::ptr::null_mut::<BMFace>(); 16];
            let count = bms_subdivide_edgering_out(
                bm,
                ring_edges.as_mut_ptr(),
                ring_edges.len() as c_int,
                cuts,
                BMS_RING_INTERP_LINEAR,
                1.0,
                0,
                0.0,
                out_buf.as_mut_ptr(),
                out_buf.len() as c_int,
            );

            // Each of the two strip quads is split into a column of
            // `cuts + 1` quads, so the fill set has 2 * (cuts + 1) faces.
            let expected = 2 * (cuts + 1);
            assert_eq!(count, expected);

            // Every captured pointer (within the copied prefix) is a
            // distinct, non-null face.
            let copied = (count as usize).min(out_buf.len());
            for i in 0..copied {
                assert!(!out_buf[i].is_null());
                for j in (i + 1)..copied {
                    assert_ne!(out_buf[i], out_buf[j]);
                }
            }

            bms_mesh_free(bm);
        }
    }

    #[test]
    fn subdivide_core_out_captures_all_three_slots() {
        const BM_EDGE: c_int = 2;
        const BM_FACE: c_int = 8;

        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            // A single unit quad in the XY plane.
            let coords: [[f32; 3]; 4] = [
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ];
            let mut verts = [core::ptr::null_mut::<BMVert>(); 4];
            for (slot, co) in verts.iter_mut().zip(coords.iter()) {
                *slot = bms_vert_create(bm, co.as_ptr());
                assert!(!slot.is_null());
            }
            let face = bms_face_create_verts(bm, verts.as_ptr(), 4, true);
            assert!(!face.is_null());

            // All four boundary edges form the input set.
            let mut edges = [core::ptr::null_mut::<BMEdge>(); 4];
            for i in 0..4 {
                let e = bms_edge_exists(verts[i], verts[(i + 1) % 4]);
                assert!(!e.is_null());
                edges[i] = e;
            }

            let mut split = [core::ptr::null_mut::<BMHeader>(); 64];
            let mut inner = [core::ptr::null_mut::<BMHeader>(); 64];
            let mut geom = [core::ptr::null_mut::<BMHeader>(); 64];
            let mut split_len = 0;
            let mut inner_len = 0;
            let mut geom_len = 0;

            let rc = bms_subdivide_core_out(
                bm,
                edges.as_mut_ptr(),
                edges.len() as c_int,
                2, // cuts
                0.0,
                BMS_SUBD_FALLOFF_SMOOTH,
                false,
                0.0,
                0.0,
                0,
                BMS_SUBD_CORNER_INNERVERT,
                true,
                false,
                false,
                false,
                split.as_mut_ptr(),
                split.len() as c_int,
                &mut split_len,
                inner.as_mut_ptr(),
                inner.len() as c_int,
                &mut inner_len,
                geom.as_mut_ptr(),
                geom.len() as c_int,
                &mut geom_len,
            );
            assert_eq!(rc, 0);

            // Classify a captured slot prefix into (verts, edges, faces).
            let tally = |buf: &[*mut BMHeader], len: i32| {
                let n = (len as usize).min(buf.len());
                let mut v = 0;
                let mut e = 0;
                let mut f = 0;
                for &h in &buf[..n] {
                    assert!(!h.is_null());
                    match bms_elem_htype(h as *const core::ffi::c_void) {
                        BM_VERT => v += 1,
                        BM_EDGE => e += 1,
                        BM_FACE => f += 1,
                        other => panic!("unexpected htype {other}"),
                    }
                }
                (v, e, f)
            };

            // geom_split.out: the per-edge midpoint split. Two cuts on each
            // of the four boundary edges yields 8 new verts, and the four
            // input edges are each replaced by three segments (12 edges).
            let (sv, se, sf) = tally(&split, split_len);
            assert_eq!(split_len, 20);
            assert_eq!((sv, se, sf), (8, 12, 0));

            // geom_inner.out: the grid the per-face re-split adds inside the
            // quad — 4 interior verts plus the 8 boundary midpoints carried
            // through (12 verts), the inner grid edges (12), and the inner
            // grid faces (8 of the 9 cells; the boundary cell aside).
            let (iv, ie, if_) = tally(&inner, inner_len);
            assert_eq!(inner_len, 32);
            assert_eq!((iv, ie, if_), (12, 12, 8));

            // geom.out: the union — every vert (12), edge (24) and face (9,
            // the full 3x3 grid) the operator created or replaced.
            let (gv, ge, gf) = tally(&geom, geom_len);
            assert_eq!(geom_len, 45);
            assert_eq!((gv, ge, gf), (12, 24, 9));

            bms_mesh_free(bm);
        }
    }

    #[test]
    fn extrude_face_region_skip_input_flip_runs_with_keep_orig() {
        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            // A single quad in the z = 0 plane.
            let coords: [[f32; 3]; 4] = [
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ];
            let mut verts = [core::ptr::null_mut::<BMVert>(); 4];
            for (slot, co) in verts.iter_mut().zip(coords.iter()) {
                *slot = bms_vert_create(bm, co.as_ptr());
                assert!(!slot.is_null());
            }

            let face = bms_face_create_verts(bm, verts.as_ptr(), 4, true);
            assert!(!face.is_null());

            // With use_keep_orig, the original face is retained alongside the
            // extruded duplicate; skip_input_flip suppresses the kept-original
            // flip. Both arrangements should be accepted by the operator.
            let mut faces = [face];
            let ok = bms_extrude_face_region_skip_input_flip(
                bm,
                faces.as_mut_ptr(),
                faces.len() as c_int,
                /* use_keep_orig */ true,
                /* skip_input_flip */ true,
            );
            assert!(ok);

            bms_mesh_free(bm);
        }
    }

    // A direct `BM_mesh_bevel` call enables per-element operator flags when the
    // mesh carries tool flags; those flags index a per-element slot that only
    // exists inside an operator tool-flag bracket. `bms_bevel_weighted` must set
    // that bracket up itself (the slot-form `bms_bevel` gets it from the operator
    // executor). `bms_mesh_create` always builds a tool-flagged mesh, so this
    // exercises the path that previously null-dereferenced.
    #[test]
    fn bevel_weighted_runs_on_toolflagged_mesh() {
        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            // Two quads sharing a middle edge, folded so the shared edge is
            // manifold (the only edge the weighted shim tags and bevels).
            let coords: [[f32; 3]; 6] = [
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
                [1.0, 0.0, 1.0],
                [0.0, 1.0, 1.0],
            ];
            let mut verts = [core::ptr::null_mut::<BMVert>(); 6];
            for (slot, co) in verts.iter_mut().zip(coords.iter()) {
                *slot = bms_vert_create(bm, co.as_ptr());
                assert!(!slot.is_null());
            }

            let quad0 = [verts[0], verts[1], verts[2], verts[3]];
            let quad1 = [verts[1], verts[4], verts[5], verts[2]];
            let f0 = bms_face_create_verts(bm, quad0.as_ptr(), 4, true);
            let f1 = bms_face_create_verts(bm, quad1.as_ptr(), 4, true);
            assert!(!f0.is_null());
            assert!(!f1.is_null());

            // Register the weight layers the weighted path consults and give
            // the shared edge a non-zero weight so it actually bevels.
            let vert_name = std::ffi::CString::new("bevel_weight_vert").unwrap();
            let edge_name = std::ffi::CString::new("bevel_weight_edge").unwrap();
            let vert_off = bms_layer_add_named(
                bm,
                BmsDomain::Vert as c_int,
                CdType::Float as c_int,
                vert_name.as_ptr(),
            );
            let edge_off = bms_layer_add_named(
                bm,
                BmsDomain::Edge as c_int,
                CdType::Float as c_int,
                edge_name.as_ptr(),
            );
            assert!(vert_off >= 0);
            assert!(edge_off >= 0);

            let shared = bms_edge_exists(verts[1], verts[2]);
            assert!(!shared.is_null());
            bms_elem_set_float(shared.cast(), edge_off, 1.0);
            bms_elem_set_float(verts[1].cast(), vert_off, 1.0);
            bms_elem_set_float(verts[2].cast(), vert_off, 1.0);

            let mut geom: [*mut BMHeader; 1] = [shared.cast()];
            let ok = bms_bevel_weighted(
                bm,
                geom.as_mut_ptr(),
                geom.len() as c_int,
                /* offset */ 0.1,
                /* offset_type OFFSET */ 0,
                /* segments */ 1,
                /* profile */ 0.5,
                /* profile_type SUPERELLIPSE */ 0,
                /* affect EDGES */ 1,
                /* clamp_overlap */ false,
                /* material */ -1,
                /* loop_slide */ true,
                /* mark_seam */ false,
                /* mark_sharp */ false,
                /* harden_normals */ false,
                /* face_strength_mode NONE */ 0,
                /* miter_outer SHARP */ 0,
                /* miter_inner SHARP */ 0,
                /* spread */ 0.0,
                /* vmesh_method ADJ */ 0,
            );
            assert!(ok);

            bms_mesh_free(bm);
        }
    }

    /// The bare hull-compute entry point on the 8 corners of a cube: every
    /// input point is on the hull, and the engine merges each face's coplanar
    /// facets, so the hull is 8 vertices / 6 quads / 24 loop entries.
    #[test]
    fn convex_hull_compute_of_cube_cloud() {
        let coords: [[f32; 3]; 8] = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
        ];

        unsafe {
            // Size-probe first: all caps zero, all buffers null.
            let mut verts_len: c_int = -1;
            let mut loops_len: c_int = -1;
            let mut faces_len: c_int = -1;
            let rc = bms_convex_hull_compute(
                coords.as_ptr(),
                coords.len() as c_int,
                core::ptr::null_mut(),
                0,
                &mut verts_len,
                core::ptr::null_mut(),
                0,
                &mut loops_len,
                core::ptr::null_mut(),
                0,
                &mut faces_len,
            );
            assert_eq!(rc, 0);
            assert_eq!(verts_len, 8);
            assert_eq!(faces_len, 6);
            assert_eq!(loops_len, 24);

            // Re-query with buffers sized from the probe.
            let mut orig_index = vec![-1 as c_int; verts_len as usize];
            let mut loops = vec![-1 as c_int; loops_len as usize];
            let mut face_sizes = vec![-1 as c_int; faces_len as usize];
            let rc = bms_convex_hull_compute(
                coords.as_ptr(),
                coords.len() as c_int,
                orig_index.as_mut_ptr(),
                verts_len,
                core::ptr::null_mut(),
                loops.as_mut_ptr(),
                loops_len,
                core::ptr::null_mut(),
                face_sizes.as_mut_ptr(),
                faces_len,
                core::ptr::null_mut(),
            );
            assert_eq!(rc, 0);

            // Every cube corner is on the hull, each exactly once.
            let mut seen = orig_index.clone();
            seen.sort_unstable();
            assert_eq!(seen, (0..8).collect::<Vec<c_int>>());

            // Six quad facets, and their loops exactly fill the loop buffer.
            assert_eq!(face_sizes, vec![4; 6]);
            assert_eq!(face_sizes.iter().sum::<c_int>(), loops_len);

            // Every loop entry is a valid hull-vertex index, and each hull
            // vertex is used by exactly three facets (a cube corner).
            let mut use_count = vec![0; verts_len as usize];
            for &hull_vert in &loops {
                assert!(hull_vert >= 0 && hull_vert < verts_len);
                use_count[hull_vert as usize] += 1;
            }
            assert_eq!(use_count, vec![3; verts_len as usize]);
        }
    }

    /// The `convex_hull` BMOP over a loose point cloud: with no pre-existing
    /// faces, the hull's surgery adds the hull faces and reports them through
    /// `geom.out`, leaving the interior slots empty.
    #[test]
    fn convex_hull_bmop_over_loose_verts() {
        // A cube's 8 corners plus one strictly interior point.
        let coords: [[f32; 3]; 9] = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.5, 0.5, 0.5],
        ];

        unsafe {
            let bm = bms_mesh_create();
            assert!(!bm.is_null());

            let input: Vec<*mut BMHeader> = coords
                .iter()
                .map(|co| bms_vert_create(bm, co.as_ptr()) as *mut BMHeader)
                .collect();
            assert!(input.iter().all(|h| !h.is_null()));

            let mut geom = vec![core::ptr::null_mut::<BMHeader>(); 256];
            let mut interior = vec![core::ptr::null_mut::<BMHeader>(); 256];
            let (mut geom_len, mut interior_len) = (-1 as c_int, -1 as c_int);
            let (mut unused_len, mut holes_len) = (-1 as c_int, -1 as c_int);

            let rc = bms_convex_hull(
                bm,
                input.as_ptr().cast_mut(),
                input.len() as c_int,
                false, // use_existing_faces
                geom.as_mut_ptr(),
                geom.len() as c_int,
                &mut geom_len,
                interior.as_mut_ptr(),
                interior.len() as c_int,
                &mut interior_len,
                core::ptr::null_mut(),
                0,
                &mut unused_len,
                core::ptr::null_mut(),
                0,
                &mut holes_len,
            );
            assert_eq!(rc, 0);

            const BM_FACE: c_int = 8;

            // The hull is closed and triangulated: 8 verts, 12 tris, 18 edges
            // (Euler: 8 - 18 + 12 = 2). The interior point stays in the mesh
            // but is used by no hull face.
            assert_eq!(bms_totvert(bm), 9);
            assert_eq!(bms_totface(bm), 12);
            assert_eq!(bms_totedge(bm), 18);

            // `geom.out` reports the whole hull; nothing was truncated.
            assert!(geom_len > 0 && geom_len <= geom.len() as c_int);
            let hull_faces = geom[..geom_len as usize]
                .iter()
                .filter(|h| bms_elem_htype((**h).cast::<core::ffi::c_void>()) == BM_FACE)
                .count();
            assert_eq!(hull_faces, 12);

            // The one point inside the hull is classified as interior.
            assert_eq!(interior_len, 1);
            assert_eq!(interior[0], input[8]);

            // No pre-existing faces or edges went in, so there are no holes.
            assert_eq!(holes_len, 0);

            bms_mesh_free(bm);
        }
    }
}
