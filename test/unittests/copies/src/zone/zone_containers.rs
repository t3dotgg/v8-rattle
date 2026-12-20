// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/zone/zone-containers.h

use std::ptr;
use crate::src::wasm::wasm_module_builder::WasmModuleBuilderRecGroup;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSetU32, ZoneVector};
use crate::test_::unittests::zone::zone_vector_unittest::CopyAssignable;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetU32ZoneAllocator;

impl ZoneVector<CopyAssignable> {
    /// Assignment operators.
    #[inline]
    pub unsafe fn assign_other_copy_assignable(this: *mut Self, other: *const Self) -> *mut Self {
        // Self-assignment would cause undefined behavior in the !copy_assignable
        // branch, but likely indicates a bug in calling code anyway.
        // DCHECK_NE(this, &other);
        let mut src = (*other).data;
        if Self::capacity(this) >= Self::size(other) && (*this).zone == (*other).zone {
            let mut dst = (*this).data;
            while dst < (*this).end && src < (*other).end {
                *dst = *src;
                src = src.add(1);
                dst = dst.add(1);
            }
            while src < (*other).end {
                Self::emplace_at_ptr_2::<*const CopyAssignable>(this, dst, src);
                dst = dst.add(1);
                src = src.add(1);
            }
            let old_end = (*this).end;
            (*this).end = dst;
            let mut p = (*this).end;
            while p < old_end {
                CopyAssignable::destroy(p);
                p = p.add(1);
            }
        } else {
            let mut p = (*this).data;
            while p < (*this).end {
                CopyAssignable::destroy(p);
                p = p.add(1);
            }
            if !(*this).data.is_null() {}
            let new_cap = Self::capacity(other);
            if new_cap > 0 {
                (*this).data = Zone::allocate_array::<CopyAssignable>((*this).zone, new_cap);
                Self::copy_to_new_storage_src(this, (*this).data, (*other).data, (*other).end);
            } else {
                (*this).data = ptr::null_mut();
            }
            (*this).capacity = (*this).data.add(new_cap);
            (*this).end = (*this).data.add(Self::size(other));
        }
        this
    }
}

impl ZoneVector<usize> {
    #[inline]
    pub unsafe fn resize_usize_usize(this: *mut Self, new_size: usize) {
        Self::ensure_capacity(this, new_size);
        let new_end = (*this).data.add(new_size);
        let mut p = (*this).end;
        while p < new_end {
            Self::emplace_at(this, p, 0);
            p = p.add(1);
        }
        (*this).end = new_end;
    }
}

impl ZoneVector<WasmModuleBuilderRecGroup> {
    #[inline]
    pub unsafe fn emplace_back_i32(
        this: *mut Self,
        args: *mut i32,
        args_2: *mut u32,
    ) -> *mut WasmModuleBuilderRecGroup {
        Self::ensure_one_more_capacity(this);
        let ptr = (*this).end;
        (*this).end = ptr.add(1);
        rt::new_at(ptr, {
            let mut v = rt::room!(WasmModuleBuilderRecGroup);
            v.start_index = *args as u32;
            v.size = *args_2;
            v
        });
        ptr
    }
}

impl ZoneAbslFlatHashSetU32 {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        FlatHashSetU32ZoneAllocator::construct_copy(
            this as *mut FlatHashSetU32ZoneAllocator,
            other as *const FlatHashSetU32ZoneAllocator,
        );
    }
}

/// A wrapper subclass for absl::flat_hash_set to make it easy to construct one
/// that uses a zone allocator. If you want to use a user-defined type as key
/// (K), you'll need to define a AbslHashValue function for it (see
/// https://abseil.io/docs/cpp/guides/hash).
impl rt::Destroy for ZoneAbslFlatHashSetU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ZoneAbslFlatHashSetU32) { ZoneAbslFlatHashSetU32::destroy(this) }
}
