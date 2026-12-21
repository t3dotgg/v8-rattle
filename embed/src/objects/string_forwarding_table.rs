// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-forwarding-table-inl.h, src/objects/string-forwarding-table.cc, src/objects/string-forwarding-table.h
// What libv8.so has in another form than src/objects/string_forwarding_table.rs, or alone.

use super::*;
use crate::include::v8_primitive::ExternalStringResourceBaseVtable;
use crate::lib::atomic::__cxx_atomic_base_impl;

/// Mapping from forwarding indices (stored in a string's hash field) to
/// internalized strings/external resources.
/// The table is used to handle string transitions (temporarily until the next
/// full GC, during which actual string transitions happen) that overwrite the
/// string buffer. In particular these are Internalization and Externalization.
/// The table is organised in "blocks". As writes only append new entries, the
/// organisation in blocks allows lock-free writes. We need a lock only for
/// growing the table (adding more blocks). When the vector holding the blocks
/// needs to grow, we keep a copy of the old vector alive to allow concurrent
/// reads while the vector is relocated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringForwardingTable {
    pub isolate: Ptr<Isolate>,
    pub blocks: AtomicPtr<Ptr<BlockVector>, __cxx_atomic_base_impl<Ptr<BlockVector>>>,
    /// We need a vector of BlockVectors to keep old BlockVectors alive when we
    /// grow the table, due to concurrent reads that may still hold a pointer to
    /// them. |block_vector_sotrage_| is only accessed while we grow with the mutex
    /// held. All regular access go through |block_|, which holds a pointer to the
    /// current BlockVector.
    pub block_vector_storage: VectorBlockVector,
    pub next_free_index: atomic<i32, __atomic_base<i32>>,
    pub grow_mutex: Mutex,
}

impl StringForwardingTableRecord {
    #[inline]
    pub unsafe fn dispose_external_resource(&self) {
        let mut is_one_byte = false;
        let resource = self.external_resource(is_one_byte.p());
        ((*resource.cast::<Ptr<ExternalStringResourceBaseVtable>>()).dispose)(resource.raw());
    }
}

impl StringForwardingTable {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().blocks = AtomicPtr::<Ptr<BlockVector>, __cxx_atomic_base_impl<Ptr<BlockVector>>>::new();
        self.m().block_vector_storage = VectorBlockVector::new();
        self.m().next_free_index = atomic::<i32, __atomic_base<i32>>::from_value(0);
        self.grow_mutex.construct();
        self.initialize_block_vector();
    }
}
