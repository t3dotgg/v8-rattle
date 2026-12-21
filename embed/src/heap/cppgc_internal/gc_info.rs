// From src/heap/cppgc-internal/gc-info.cc

use crate::include::cppgc::internal::gc_info::{EnsureGCInfoIndexTrait, GCInfo, get_hidden_name_c};

use crate::include::cppgc::visitor::Visitor;

use crate::lib::atomic::{__atomic_base, atomic};

use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;

use rt::{Place as _, Ptr, Text as _};

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_finalization_callback_and_name_callback(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback_and_name_callback(
        Ptr::new(i0 as *mut atomic<u16, __atomic_base<u16>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const rt::c_void, u8) -> rt::Words<u64, u64>>>(i3),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    // Copyright 2020 the V8 project authors. All rights reserved.
    // Use of this source code is governed by a BSD-style license that can be
    // found in the LICENSE file.

    pub unsafe fn ensure_gc_info_index_with_finalization_callback_and_name_callback(
        registered_index: Ptr<atomic<u16, __atomic_base<u16>>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        finalization_callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        name_callback: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> rt::Words<u64, u64>>,
    ) -> u16 {
        GlobalGCInfoTable::get_mutable().register_new_gc_info(
            registered_index,
            Ptr::to(&mut GCInfo::new(finalization_callback, trace_callback, name_callback)),
        )
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_finalization_callback(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_finalization_callback(
        Ptr::new(i0 as *mut atomic<u16, __atomic_base<u16>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut rt::c_void)>>(i2),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index_with_finalization_callback(
        registered_index: Ptr<atomic<u16, __atomic_base<u16>>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        finalization_callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) -> u16 {
        GlobalGCInfoTable::get_mutable().register_new_gc_info(
            registered_index,
            Ptr::to(&mut GCInfo::new(finalization_callback, trace_callback, Some(get_hidden_name_c))),
        )
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx_with_name_callback(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index_with_name_callback(
        Ptr::new(i0 as *mut atomic<u16, __atomic_base<u16>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*const rt::c_void, u8) -> rt::Words<u64, u64>>>(i2),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index_with_name_callback(
        registered_index: Ptr<atomic<u16, __atomic_base<u16>>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        name_callback: Option<unsafe extern "C" fn(*const rt::c_void, u8) -> rt::Words<u64, u64>>,
    ) -> u16 {
        GlobalGCInfoTable::get_mutable()
            .register_new_gc_info(registered_index, Ptr::to(&mut GCInfo::new(None, trace_callback, name_callback)))
    }
}

pub unsafe fn ensure_gc_info_index_trait_ensure_gc_info_index_for_cxx(i0: usize, i1: usize) -> usize {
    let r = EnsureGCInfoIndexTrait::ensure_gc_info_index(
        Ptr::new(i0 as *mut atomic<u16, __atomic_base<u16>>),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>>(i1),
    );
    r as usize
}

impl EnsureGCInfoIndexTrait {
    pub unsafe fn ensure_gc_info_index(
        registered_index: Ptr<atomic<u16, __atomic_base<u16>>>,
        trace_callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    ) -> u16 {
        GlobalGCInfoTable::get_mutable().register_new_gc_info(
            registered_index,
            Ptr::to(&mut GCInfo::new(None, trace_callback, Some(get_hidden_name_c))),
        )
    }
}
