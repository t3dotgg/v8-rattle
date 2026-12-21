// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/pointer-policies.cc
// What libv8.so has in another form than src/heap/cppgc_internal/pointer_policies.rs, or alone.

use super::*;

pub unsafe fn same_thread_enabled_checking_policy_base_check_pointer_impl_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    SameThreadEnabledCheckingPolicyBase::check_pointer_impl(
        rt::this(Ptr::new(i0 as *mut SameThreadEnabledCheckingPolicyBase)),
        Ptr::new(i1 as *mut rt::c_void),
        i2 as u8 != 0,
        i3 as u8 != 0,
    );
    0
}

pub unsafe fn strong_persistent_policy_get_persistent_region_for_cxx(i0: usize) -> usize {
    let r = StrongPersistentPolicy::get_persistent_region(Ptr::new(i0 as *mut rt::c_void));
    r.raw() as usize
}

pub unsafe fn weak_persistent_policy_get_persistent_region_for_cxx(i0: usize) -> usize {
    let r = WeakPersistentPolicy::get_persistent_region(Ptr::new(i0 as *mut rt::c_void));
    r.raw() as usize
}

pub unsafe fn strong_cross_thread_persistent_policy_get_persistent_region_for_cxx(i0: usize) -> usize {
    let r = StrongCrossThreadPersistentPolicy::get_persistent_region(Ptr::new(i0 as *mut rt::c_void));
    r.raw() as usize
}

pub unsafe fn weak_cross_thread_persistent_policy_get_persistent_region_for_cxx(i0: usize) -> usize {
    let r = WeakCrossThreadPersistentPolicy::get_persistent_region(Ptr::new(i0 as *mut rt::c_void));
    r.raw() as usize
}
