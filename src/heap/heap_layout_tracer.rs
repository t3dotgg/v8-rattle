// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-tracer.cc, src/heap/heap-layout-tracer.h

use crate::imports::cout;
use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, GC_TYPE_MARK_SWEEP_COMPACT, GC_TYPE_MINOR_MARK_SWEEP, GC_TYPE_SCAVENGE,
};
use crate::include::v8_isolate::Isolate;
use crate::lib::ostream::{ostream, print_str};
use crate::src::common::globals::to_string;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::SemiSpaceNewSpace;
use crate::src::heap::paged_spaces::OldGenerationMemoryChunkIterator;
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLayoutTracer {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl HeapLayoutTracer {
    pub unsafe fn gc_prologue_print_heap_layout_plain(
        p0: *mut Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::gc_prologue_print_heap_layout(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    pub unsafe fn gc_epilogue_print_heap_layout_plain(
        p0: *mut Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::gc_epilogue_print_heap_layout(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }
}

#[inline]
pub unsafe fn type_to_collector_name(gc_type: GCType) -> Ptr<i8> {
    match gc_type {
        GC_TYPE_SCAVENGE => return c"Scavenger".p(),
        GC_TYPE_MARK_SWEEP_COMPACT => return c"Mark-Compact".p(),
        GC_TYPE_MINOR_MARK_SWEEP => return c"Minor Mark-Sweep".p(),
        _ => {}
    }
    c"Unknown collector".p()
}

impl HeapLayoutTracer {
    pub unsafe fn gc_prologue_print_heap_layout(
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        let heap = isolate.cast::<isolate::Isolate>().heap_mut();
        // gc_count will increase after this callback, manually add 1.
        printf(c"Before GC:%d,".p(), rt::va!((*Ptr::to(&mut heap.gc_count()).value_move()).wrapping_add(1)));
        printf(c"collector_name:%s\n".p(), rt::va!(type_to_collector_name(gc_type)));
        Self::print_heap_layout(cout.p(), heap);
    }

    pub unsafe fn gc_epilogue_print_heap_layout(
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: Ptr<rt::c_void>,
    ) {
        let heap = isolate.cast::<isolate::Isolate>().heap_mut();
        printf(c"After GC:%d,".p(), rt::va!(*Ptr::to(&mut heap.gc_count()).value_move()));
        printf(c"collector_name:%s\n".p(), rt::va!(type_to_collector_name(gc_type)));
        Self::print_heap_layout(cout.p(), heap);
    }

    pub unsafe fn print_memory_chunk(os: Ptr<ostream>, chunk: Ptr<BasePage>, owner_name: Ptr<i8>) {
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(print_str(print_str(os, c"{owner:".p()), owner_name), c",".p()),
                                        c"address:".p(),
                                    )
                                    .shl_void(chunk.cast()),
                                    c",".p(),
                                ),
                                c"size:".p(),
                            )
                            .shl_usize(chunk.size()),
                            c",".p(),
                        ),
                        c"allocated_bytes:".p(),
                    )
                    .shl_usize(chunk.allocated_bytes()),
                    c",".p(),
                ),
                c"wasted_memory:".p(),
            )
            .shl_usize(chunk.wasted_memory()),
            c"}".p(),
        )
        .shl(Some(endl_plain));
    }

    pub unsafe fn print_heap_layout(os: Ptr<ostream>, heap: Ptr<Heap>) {
        if V8_FLAGS.minor_ms.to_value() {
            let range = heap.paged_new_space();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while begin.ne(end) {
                let page = begin.deref();
                Self::print_memory_chunk(os, page.cast(), c"new_space".p());
                begin.inc_normal_page();
            }
        } else {
            let semi_space_new_space = SemiSpaceNewSpace::from(heap.new_space());
            let range = semi_space_new_space.to_space();
            let begin = range.begin();
            let end = range.end();
            while begin.ne(end) {
                let page = begin.deref();
                Self::print_memory_chunk(os, page.cast(), c"to_space".p());
                begin.inc_normal_page_const();
            }
            let range_2 = semi_space_new_space.from_space();
            let begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let page = begin_2.deref();
                Self::print_memory_chunk(os, page.cast(), c"from_space".p());
                begin_2.inc_normal_page_const();
            }
        }
        let it = OldGenerationMemoryChunkIterator::new(heap);
        let mut chunk = Ptr::<MutablePage>::null();
        while !({
            chunk = it.next();
            chunk
        })
        .is_null()
        {
            Self::print_memory_chunk(os, chunk.cast(), to_string(chunk.owner().identity()));
        }
        let range = heap.read_only_space().pages();
        for page in rt::values(range.begin().__i, range.end().__i) {
            Self::print_memory_chunk(os, page.cast(), c"ro_space".p());
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/heap_layout_tracer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
