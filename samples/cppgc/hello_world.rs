// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From samples/cppgc/hello-world.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::imports::cout;
use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, Heap_HeapOptions};
use crate::include::cppgc::member::BasicMember_Rope_0d43;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_initialization::V8;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Heap_f7447;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::string::string;
use crate::samples::copies::include::cppgc::allocation::{
    MakeGarbageCollected_Rope_i8_array_ref, MakeGarbageCollected_Rope_i8_array_ref_Rope_ptr,
};
use crate::samples::copies::lib::__memory::shared_ptr::make_shared_DefaultPlatform_0;
use crate::src::heap::cppgc_internal::platform::{InitializeProcess, ShutdownProcess};

// *
// This sample program shows how to set up a stand-alone cppgc heap.

/// *
/// Simple string rope to illustrate allocation and garbage collection below.
/// The rope keeps the next parts alive via regular managed reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rope {
    pub part_: string,
    pub next_: BasicMember_Rope_0d43,
}

impl Rope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).part_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, part: *mut string, next: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).part_, part);
        BasicMember_Rope_0d43::internal_ctor_T_5f805(&raw mut (*this).next_, next);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_Rope(visitor, &raw const (*this).next_);
    }
}

#[inline]
pub unsafe fn op_shl(os: *mut ostream, rope: *const Rope) -> *mut ostream {
    op_shl_i8_char_traits_i8_allocator_i8(os, &raw const (*rope).part_);
    if BasicMember_Rope_0d43::to_bool(&raw const (*rope).next_) {
        op_shl(os, BasicMember_Rope_0d43::op_deref(&raw const (*rope).next_));
    }
    os
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    // Create a default platform that is used by cppgc::Heap for execution and
    // backend allocation.
    let mut cppgc_platform = make_shared_DefaultPlatform_0();
    let _cppgc_platform = rt::guard(&raw mut cppgc_platform);
    // When initializing a stand-alone cppgc heap in a regular V8 build, the
    // internal V8 platform will be reused. Reusing the V8 platform requires
    // initializing it properly.
    V8::InitializePlatform(DefaultPlatform::GetV8Platform(cppgc_platform.op_arrow()));
    // Initialize the process. This must happen before any cppgc::Heap::Create()
    // calls.
    let this_1 = cppgc_platform.op_arrow();
    InitializeProcess(DefaultPlatform::GetPageAllocator(this_1), 0);
    {
        // Create a managed heap.
        let mut heap: __Cr_unique_ptr_Heap_f7447 = {
            rt::temp!(t_2, Heap_HeapOptions);
            Heap::Create(
                shared_ptr::<Platform, *mut Platform>::__Cr_new_T_407_d4e4d::<DefaultPlatform>(cppgc_platform),
                {
                    Heap_HeapOptions::Default_(t_2.p());
                    t_2.live()
                },
            )
        };
        let _heap = rt::guard(&raw mut heap);
        // Allocate a string rope on the managed heap.
        let greeting = MakeGarbageCollected_Rope_i8_array_ref_Rope_ptr(
            Heap::GetAllocationHandle(heap.op_arrow()),
            c"Hello ".as_ptr() as *const [i8; 7],
            &mut MakeGarbageCollected_Rope_i8_array_ref(
                Heap::GetAllocationHandle(heap.op_arrow()),
                c"World!".as_ptr() as *const [i8; 7],
            ),
        );
        // Manually trigger garbage collection. The object greeting is held alive
        // through conservative stack scanning.
        Heap::ForceGarbageCollectionSlow(
            heap.op_arrow(),
            c"CppGC example".as_ptr(),
            c"Testing".as_ptr(),
            embedder_stack_state::kMayContainHeapPointers,
        );
        ostream::__Cr_op_shl_fn_54236(op_shl(cout.p(), greeting), Some(endl_i8_char_traits_i8));
    }
    // Gracefully shutdown the process.
    ShutdownProcess();
    0
}
