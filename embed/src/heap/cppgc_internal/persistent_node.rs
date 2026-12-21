// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/persistent-node.cc
// What libv8.so has in another form than src/heap/cppgc_internal/persistent_node.rs, or alone.

use super::*;

pub unsafe fn persistent_region_base_construct_for_cxx(i0: usize, i1: usize) -> usize {
    PersistentRegionBase::construct(
        rt::this(Ptr::new(i0 as *mut PersistentRegionBase)),
        Ptr::new(i1 as *mut FatalOutOfMemoryHandler),
    );
    0
}

pub unsafe fn persistent_region_base_destroy_for_cxx(i0: usize) -> usize {
    PersistentRegionBase::destroy(rt::this(Ptr::new(i0 as *mut PersistentRegionBase)));
    0
}

pub unsafe fn persistent_region_base_clear_all_used_nodes_for_cxx_as_cross_thread_persistent_base(i0: usize) -> usize {
    PersistentRegionBase::clear_all_used_nodes_as_cross_thread_persistent_base(rt::this(Ptr::new(
        i0 as *mut PersistentRegionBase,
    )));
    0
}

pub unsafe fn persistent_region_base_clear_all_used_nodes_for_cxx_as_persistent_base(i0: usize) -> usize {
    PersistentRegionBase::clear_all_used_nodes_as_persistent_base(rt::this(Ptr::new(i0 as *mut PersistentRegionBase)));
    0
}

pub unsafe fn persistent_region_base_clear_all_used_nodes_for_cxx(i0: usize) -> usize {
    PersistentRegionBase::clear_all_used_nodes(rt::this(Ptr::new(i0 as *mut PersistentRegionBase)));
    0
}

pub unsafe fn persistent_region_base_nodes_in_use_for_cxx(i0: usize) -> usize {
    let r = PersistentRegionBase::nodes_in_use(rt::this(Ptr::new(i0 as *mut PersistentRegionBase)));
    r as usize
}

pub unsafe fn persistent_region_base_refill_free_list_for_cxx(i0: usize) -> usize {
    PersistentRegionBase::refill_free_list(rt::this(Ptr::new(i0 as *mut PersistentRegionBase)));
    0
}

impl PersistentRegionBase {
    pub unsafe fn refill_free_list_and_allocate_node(
        &self,
        owner: Ptr<rt::c_void>,
        trace: Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>,
    ) -> Ptr<PersistentNode> {
        self.refill_free_list();
        let node = self.try_allocate_node_from_free_list(owner, trace);
        node
    }
}

pub unsafe fn persistent_region_base_refill_free_list_and_allocate_node_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = PersistentRegionBase::refill_free_list_and_allocate_node(
        rt::this(Ptr::new(i0 as *mut PersistentRegionBase)),
        Ptr::new(i1 as *mut rt::c_void),
        rt::fn_from_word::<Option<unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void)>>(i2),
    );
    r.raw() as usize
}

pub unsafe fn persistent_region_base_iterate_for_cxx(i0: usize, i1: usize) -> usize {
    PersistentRegionBase::iterate(
        rt::this(Ptr::new(i0 as *mut PersistentRegionBase)),
        Ptr::new(i1 as *mut RootVisitor),
    );
    0
}

pub unsafe fn persistent_region_is_creation_thread_for_cxx(i0: usize) -> usize {
    let r = PersistentRegion::is_creation_thread(rt::this(Ptr::new(i0 as *mut PersistentRegion)));
    r as usize
}

pub unsafe fn persistent_region_lock_construct_for_cxx(i0: usize) -> usize {
    PersistentRegionLock::construct(rt::this(Ptr::new(i0 as *mut PersistentRegionLock)));
    0
}

pub unsafe fn persistent_region_lock_destroy_for_cxx(i0: usize) -> usize {
    PersistentRegionLock::destroy(rt::this(Ptr::new(i0 as *mut PersistentRegionLock)));
    0
}

pub unsafe fn persistent_region_lock_assert_locked_for_cxx() -> usize {
    PersistentRegionLock::assert_locked();
    0
}

pub unsafe fn cross_thread_persistent_region_construct_for_cxx(i0: usize, i1: usize) -> usize {
    CrossThreadPersistentRegion::construct(
        rt::this(Ptr::new(i0 as *mut CrossThreadPersistentRegion)),
        Ptr::new(i1 as *mut FatalOutOfMemoryHandler),
    );
    0
}

pub unsafe fn cross_thread_persistent_region_destroy_for_cxx(i0: usize) -> usize {
    CrossThreadPersistentRegion::destroy(rt::this(Ptr::new(i0 as *mut CrossThreadPersistentRegion)));
    0
}

pub unsafe fn cross_thread_persistent_region_iterate_for_cxx(i0: usize, i1: usize) -> usize {
    CrossThreadPersistentRegion::iterate(
        rt::this(Ptr::new(i0 as *mut CrossThreadPersistentRegion)),
        Ptr::new(i1 as *mut RootVisitor),
    );
    0
}

pub unsafe fn cross_thread_persistent_region_nodes_in_use_for_cxx(i0: usize) -> usize {
    let r = CrossThreadPersistentRegion::nodes_in_use(rt::this(Ptr::new(i0 as *mut CrossThreadPersistentRegion)));
    r as usize
}

pub unsafe fn cross_thread_persistent_region_clear_all_used_nodes_for_cxx(i0: usize) -> usize {
    CrossThreadPersistentRegion::clear_all_used_nodes(rt::this(Ptr::new(i0 as *mut CrossThreadPersistentRegion)));
    0
}
