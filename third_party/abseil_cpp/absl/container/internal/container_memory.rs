// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use crate::lib::__memory::allocator::{allocator_AlignedType_8, allocator_i8};
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_AlignedType_8;

// We only allow a maximum of 1 SOO element, which makes the implementation
// much simpler. Complications with multiple SOO elements include:
// - Satisfying the guarantee that erasing one element doesn't invalidate
//   iterators to other elements means we would probably need actual SOO
//   control bytes.
// - In order to prevent user code from depending on iteration order for small
//   tables, we would need to randomize the iteration order somehow.
#[inline]
pub unsafe fn HashtableSooCapacity() -> usize { 1 }

// HashtableTypeInfo bundles the numeric properties of a raw_hash_set<T, ...>
// instantiation. It is defined here (rather than in raw_hash_set.h) so that
// hashtablez sampling can receive a pointer to it instead of several separate
// size arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashtableTypeInfo {
    // 8 bytes
    pub slot_size: u32,
    // `alignof(slot_type) - 1`. Storing the mask instead of the alignment lets
    // `AlignUpToMask` compute `(offset + mask) & ~mask` without negation.
    pub slot_align_mask: u16,
    pub soo_enabled: bool,
    pub bits: u8,
    // 8 bytes
    pub key_size: u32,
    pub value_size: u32,
}

impl HashtableTypeInfo {
    #[inline(always)]
    pub unsafe fn is_hashtablez_enabled(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_hashtablez_enabled(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }

    // True if `alignof(slot_type) > alignof(size_t)` or the allocator is not
    // `std::allocator`. When true, the policy object is an instance of
    // `CustomAllocPolicy`.
    #[inline(always)]
    pub unsafe fn is_custom_alloc(&self) -> bool { rt::bits_get(&raw const self.bits, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_custom_alloc(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 1, 1, value as u8) }
}

impl HashtableTypeInfo {
    #[inline]
    pub unsafe fn soo_capacity(self) -> u8 { (if self.soo_enabled { HashtableSooCapacity() } else { 0usize }) as u8 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedType_8 {
    // When alignment is sufficient for the allocated memory to store pointers,
    // include a pointer member so that swisstable backing arrays end up in the
    // pointer-containing partition for heap partitioning.
    pub pointer: *mut rt::c_void,
}

// Allocates at least n bytes aligned to the specified alignment.
// Alignment must be a power of 2. It must be positive.
//
// Note that many allocators don't honor alignment requirements above certain
// threshold (usually either alignof(std::max_align_t) or alignof(void*)).
// Allocate() doesn't apply alignment corrections. If the underlying allocator
// returns insufficiently alignment pointer, that's what you are going to get.
pub unsafe fn Allocate_8_allocator_i8(alloc_: *mut allocator_i8, n: usize) -> *mut rt::c_void {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_8::new_i8(*alloc_);
    let p = allocator_traits_allocator_AlignedType_8::allocate(
        &raw mut my_mem_alloc,
        n.wrapping_add(size_of::<AlignedType_8>()).wrapping_sub(1) / size_of::<AlignedType_8>(),
    ) as *mut rt::c_void;
    p
}

// The pointer must have been previously obtained by calling
// Allocate<Alignment>(alloc, n).
pub unsafe fn Deallocate_8_allocator_i8(alloc_: *mut allocator_i8, p: *mut rt::c_void, n: usize) {
    // On macOS, "mem_alloc" is a #define with one argument defined in
    // rpc/types.h, so we can't name the variable "mem_alloc" and initialize it
    // with the "foo(bar)" syntax.
    let mut my_mem_alloc = allocator_AlignedType_8::new_i8(*alloc_);
    allocator_traits_allocator_AlignedType_8::deallocate(
        &raw mut my_mem_alloc,
        p as *mut AlignedType_8,
        n.wrapping_add(size_of::<AlignedType_8>()).wrapping_sub(1) / size_of::<AlignedType_8>(),
    );
}

// Helper functions for asan and msan.
#[inline]
pub unsafe fn SanitizerPoisonMemoryRegion(m: *const rt::c_void, s: usize) {}
