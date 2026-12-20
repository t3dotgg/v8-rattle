// From src/heap/cppgc-internal/gc-info.cc

use crate::include::cppgc::internal::gc_info::{EnsureGCInfoIndexTrait, GCInfo, get_hidden_name_c};

use crate::include::cppgc::internal::name_trait::HeapObjectName;

use crate::include::cppgc::visitor::Visitor;

use crate::lib::atomic::{AtomicBaseTrue, atomic};

use crate::src::heap::cppgc_internal::gc_info_table::{GCInfoTable, GlobalGCInfoTable};

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_finalization_callback_and_name_callback(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
        i0 as *mut atomic<u16, AtomicBaseTrue<u16>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>>(i3),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    // Copyright 2020 the V8 project authors. All rights reserved.
    // Use of this source code is governed by a BSD-style license that can be
    // found in the LICENSE file.

    pub unsafe fn ensure_gc_info_index_with_finalization_callback_and_name_callback(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        finalization_callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        name_callback: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>,
    ) -> u16 {
        GCInfoTable::register_new_gc_info(
            GlobalGCInfoTable::get_mutable(),
            registered_index,
            &GCInfo::new(finalization_callback, trace_callback, name_callback),
        )
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_finalization_callback(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback(
        i0 as *mut atomic<u16, AtomicBaseTrue<u16>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index_with_finalization_callback(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        finalization_callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) -> u16 {
        GCInfoTable::register_new_gc_info(
            GlobalGCInfoTable::get_mutable(),
            registered_index,
            &GCInfo::new(finalization_callback, trace_callback, Some(get_hidden_name_c)),
        )
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_name_callback(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
        i0 as *mut atomic<u16, AtomicBaseTrue<u16>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>>(i2),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index_with_name_callback(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        name_callback: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> HeapObjectName>,
    ) -> u16 {
        GCInfoTable::register_new_gc_info(
            GlobalGCInfoTable::get_mutable(),
            registered_index,
            &GCInfo::new(None, trace_callback, name_callback),
        )
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index(
        i0 as *mut atomic<u16, AtomicBaseTrue<u16>>,
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index(
        registered_index: *mut atomic<u16, AtomicBaseTrue<u16>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    ) -> u16 {
        GCInfoTable::register_new_gc_info(
            GlobalGCInfoTable::get_mutable(),
            registered_index,
            &GCInfo::new(None, trace_callback, Some(get_hidden_name_c)),
        )
    }
}
