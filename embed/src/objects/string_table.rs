// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-table-inl.h, src/objects/string-table.cc, src/objects/string-table.h
// What libv8.so has in another form than src/objects/string_table.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

/// StringTable, for internalizing strings. The Lookup methods are designed to be
/// thread-safe, in combination with GC safepoints.
///
/// The string table layout is defined by its Data implementation class, see
/// StringTable::Data for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTable {
    pub data: AtomicPtr<Ptr<StringTableData>, __cxx_atomic_base_impl<Ptr<StringTableData>>>,
    /// Write mutex is mutable so that readers of concurrently mutated values (e.g.
    /// NumberOfElements) are allowed to lock it while staying const.
    pub write_mutex: Mutex,
    pub isolate: Ptr<Isolate>,
}
