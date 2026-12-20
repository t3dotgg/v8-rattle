// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From samples/cppgc/hello-world.cc

use crate::imports::cout;
use crate::include::cppgc::allocation::{make_garbage_collected_3, make_garbage_collected_5};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_initialization::V8;
use crate::lib::memory::{default_delete, make_shared_2, shared_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::copies::lib::ostream::endl;
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};

// This sample program shows how to set up a stand-alone cppgc heap.

/// Simple string rope to illustrate allocation and garbage collection below.
/// The rope keeps the next parts alive via regular managed reference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rope {
    pub part: string,
    pub next: BasicMember<Rope, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl Rope {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).part); }
}

rt::forward!(Rope as DynDestroy: dyn_destroy(this: *mut Self) = Self::destroy);

impl Rope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, part: *mut string, next: *mut Self) {
        (*this).part = string::new_move(part);
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).next, next);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).next);
    }
}

#[inline]
pub unsafe fn print_rope(os: *mut ostream, rope: *const Rope) -> *mut ostream {
    print_string(os, &raw const (*rope).part);
    if <BasicMember<Rope, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_bool(&raw const (*rope).next) {
        print_rope(
            os,
            <BasicMember<Rope, StrongMemberTag, DijkstraWriteBarrierPolicy>>::deref(&raw const (*rope).next),
        );
    }
    os
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    // Create a default platform that is used by cppgc::Heap for execution and
    // backend allocation.
    rt::scoped!(shared_ptr<DefaultPlatform>, cppgc_platform = make_shared_2::<DefaultPlatform>());
    // When initializing a stand-alone cppgc heap in a regular V8 build, the
    // internal V8 platform will be reused. Reusing the V8 platform requires
    // initializing it properly.
    V8::initialize_platform(DefaultPlatform::get_v8_platform(cppgc_platform.arrow()));
    // Initialize the process. This must happen before any cppgc::Heap::Create()
    // calls.
    initialize_process(DefaultPlatform::get_page_allocator(cppgc_platform.arrow()), 0);
    {
        // Create a managed heap.
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
            rt::temp!(t, HeapOptions);
            Heap::create(<shared_ptr<Platform>>::from_shared_ptr_copy::<DefaultPlatform>(cppgc_platform), {
                HeapOptions::default(t.p());
                t.live()
            })
        });
        // Allocate a string rope on the managed heap.
        let greeting = make_garbage_collected_5::<*const [i8; 7], *mut *mut Rope, Rope, *const [i8; 7], *mut Rope>(
            Heap::get_allocation_handle(heap.arrow()),
            rt::literal(b"Hello \0"),
            &mut make_garbage_collected_3::<*const [i8; 7], Rope, *const [i8; 7], 0>(
                Heap::get_allocation_handle(heap.arrow()),
                rt::literal(b"World!\0"),
            ),
        );
        // Manually trigger garbage collection. The object greeting is held alive
        // through conservative stack scanning.
        Heap::force_garbage_collection_slow(
            heap.arrow(),
            c"CppGC example".as_ptr(),
            c"Testing".as_ptr(),
            EmbedderStackState::MayContainHeapPointers,
        );
        ostream::shl(print_rope(cout.p(), greeting), Some(endl));
    }
    // Gracefully shutdown the process.
    shutdown_process();
    0
}
