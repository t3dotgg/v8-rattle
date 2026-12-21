// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocation_guard.h, third_party/libc++/src/include/__memory/construct_at.h, third_party/libc++/src/include/__memory/shared_ptr.h, third_party/libc++/src/include/__memory/unique_ptr.h
// What libv8.so has in another form than src/wasm/copies/lib/memory.rs, or alone.

use super::*;

impl __shared_ptr_emplace<ManagedData> {
    #[inline]
    pub unsafe fn construct(
        &self,
        __a: allocator<ManagedData>,
        __args: Ptr<rt::c_void>,
        __args_2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    ) {
        *self.p().cast::<__shared_weak_count>().m() = __shared_weak_count::new(0);
        self.m().vptr = Ptr::new(rt::table!(SHARED_PTR_EMPLACE_MANAGED_DATA_VTABLE));
        allocator_traits::<allocator<ManagedData>>::construct_managed_data(
            allocator::<ManagedData> { _empty: 0, _of: PhantomData },
            self.__get_elem(),
            __args,
            __args_2,
        );
    }
}
