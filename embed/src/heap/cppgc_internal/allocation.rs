// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/allocation.cc
// What libv8.so has in another form than src/heap/cppgc_internal/allocation.rs, or alone.

use super::*;

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate(Ptr::new(i0 as *mut AllocationHandle), i1 as usize, i2 as u16);
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_align_val_t(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_align_val_t(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as align_val_t,
        i3 as u16,
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_with_space_index(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_with_space_index(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as u16,
        rt::from_c_words::<CustomSpaceIndex, 1>([i3]),
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_align_val_t_with_space_index(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_align_val_t_with_space_index(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as align_val_t,
        i3 as u16,
        rt::from_c_words::<CustomSpaceIndex, 1>([i4]),
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_with_mixin_tag(
    i0: usize,
    i1: usize,
    i2: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_with_mixin_tag(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as u16,
        rt::uninit::<MixinTag>(),
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_align_val_t_with_mixin_tag(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_align_val_t_with_mixin_tag(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as align_val_t,
        i3 as u16,
        rt::uninit::<MixinTag>(),
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_with_space_index_and_mixin_tag(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_with_space_index_and_mixin_tag(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as u16,
        rt::from_c_words::<CustomSpaceIndex, 1>([i3]),
        rt::uninit::<MixinTag>(),
    );
    r.raw() as usize
}

pub unsafe fn make_garbage_collected_trait_internal_allocate_for_cxx_align_val_t_with_space_index_and_mixin_tag(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
) -> usize {
    let r = MakeGarbageCollectedTraitInternal::allocate_align_val_t_with_space_index_and_mixin_tag(
        Ptr::new(i0 as *mut AllocationHandle),
        i1 as usize,
        i2 as align_val_t,
        i3 as u16,
        rt::from_c_words::<CustomSpaceIndex, 1>([i4]),
        rt::uninit::<MixinTag>(),
    );
    r.raw() as usize
}
