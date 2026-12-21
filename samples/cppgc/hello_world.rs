// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From samples/cppgc/hello-world.cc

use crate::imports::cout;
use crate::include::cppgc::allocation::{make_garbage_collected_4, make_garbage_collected_allocation_handle};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::heap::{Heap, HeapOptions};
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::platform::Platform;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_initialization::V8;
use crate::lib::memory::{default_delete, make_shared, shared_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::heap::cppgc_internal::platform::{initialize_process, shutdown_process};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.part.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, part: Ptr<string>, next: Ptr<Self>) {
        self.m().part = string::new_move(part);
        self.next.construct(next);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) { visitor.trace(self.next.p()); }
}

#[inline]
pub unsafe fn print_rope(os: Ptr<ostream>, rope: Ptr<Rope>) -> Ptr<ostream> {
    print_string(os, rope.part.p());
    if rope.next.to_bool() {
        print_rope(os, rope.next.deref());
    }
    os
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    // Create a default platform that is used by cppgc::Heap for execution and
    // backend allocation.
    rt::scoped!(shared_ptr<DefaultPlatform>, cppgc_platform = make_shared::<DefaultPlatform>());
    // When initializing a stand-alone cppgc heap in a regular V8 build, the
    // internal V8 platform will be reused. Reusing the V8 platform requires
    // initializing it properly.
    V8::initialize_platform(cppgc_platform.get_v8_platform());
    // Initialize the process. This must happen before any cppgc::Heap::Create()
    // calls.
    initialize_process(cppgc_platform.get_page_allocator(), 0);
    {
        // Create a managed heap.
        rt::scoped!(unique_ptr<Heap, default_delete<Heap>>, heap = {
            let a = <shared_ptr<Platform>>::from_shared_ptr_copy(cppgc_platform);
            rt::object!(t = HeapOptions::default());
            Heap::create(a, t)
        });
        // Allocate a string rope on the managed heap.
        let greeting = make_garbage_collected_allocation_handle::<Rope, _, _, _, _>(
            heap.get_allocation_handle(),
            Ptr::new(rt::literal(b"Hello \0")),
            Ptr::to(&mut make_garbage_collected_4::<Rope, _, _>(
                heap.get_allocation_handle(),
                Ptr::new(rt::literal(b"World!\0")),
            )),
        );
        // Manually trigger garbage collection. The object greeting is held alive
        // through conservative stack scanning.
        heap.force_garbage_collection_slow(
            c"CppGC example".p(),
            c"Testing".p(),
            EmbedderStackState::MayContainHeapPointers,
        );
        print_rope(cout.p(), greeting).shl(Some(endl_plain));
    }
    // Gracefully shutdown the process.
    shutdown_process();
    0
}
