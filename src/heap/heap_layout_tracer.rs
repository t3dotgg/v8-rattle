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
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::vector::VectorReadOnlyPage;
use crate::opaque::GCEpochTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::to_string;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::OldGenerationMemoryChunkIterator;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::utils::utils::print_f;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLayoutTracer {
    pub _empty: u8,
}

#[inline]
pub unsafe fn type_to_collector_name(gc_type: GCType) -> *const i8 {
    match gc_type {
        GC_TYPE_SCAVENGE => return c"Scavenger".as_ptr(),
        GC_TYPE_MARK_SWEEP_COMPACT => return c"Mark-Compact".as_ptr(),
        GC_TYPE_MINOR_MARK_SWEEP => return c"Minor Mark-Sweep".as_ptr(),
        _ => {}
    }
    c"Unknown collector".as_ptr()
}

impl HeapLayoutTracer {
    pub unsafe fn gc_prologue_print_heap_layout(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let heap = isolate::Isolate::heap(isolate as *mut isolate::Isolate);
        // gc_count will increase after this callback, manually add 1.
        print_f(
            c"Before GC:%d,".as_ptr(),
            rt::va!((*StrongAlias::<GCEpochTag, u32>::value_2(&mut Heap::gc_count(heap))).wrapping_add(1)),
        );
        print_f(c"collector_name:%s\n".as_ptr(), rt::va!(type_to_collector_name(gc_type)));
        Self::print_heap_layout(cout.p(), heap);
    }

    pub unsafe fn gc_epilogue_print_heap_layout(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let heap = isolate::Isolate::heap(isolate as *mut isolate::Isolate);
        print_f(c"After GC:%d,".as_ptr(), rt::va!(*StrongAlias::<GCEpochTag, u32>::value_2(&mut Heap::gc_count(heap))));
        print_f(c"collector_name:%s\n".as_ptr(), rt::va!(type_to_collector_name(gc_type)));
        Self::print_heap_layout(cout.p(), heap);
    }

    pub unsafe fn print_memory_chunk(os: *mut basic_ostream, chunk: *const BasePage, owner_name: *const i8) {
        basic_ostream::shl(
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    print_str(
                                        basic_ostream::shl_usize(
                                            print_str(
                                                print_str(
                                                    basic_ostream::shl_void(
                                                        print_str(
                                                            print_str(
                                                                print_str(
                                                                    print_str(os, c"{owner:".as_ptr()),
                                                                    owner_name,
                                                                ),
                                                                c",".as_ptr(),
                                                            ),
                                                            c"address:".as_ptr(),
                                                        ),
                                                        chunk as *const rt::c_void,
                                                    ),
                                                    c",".as_ptr(),
                                                ),
                                                c"size:".as_ptr(),
                                            ),
                                            BasePage::size(chunk),
                                        ),
                                        c",".as_ptr(),
                                    ),
                                    c"allocated_bytes:".as_ptr(),
                                ),
                                BasePage::allocated_bytes(chunk),
                            ),
                            c",".as_ptr(),
                        ),
                        c"wasted_memory:".as_ptr(),
                    ),
                    BasePage::wasted_memory(chunk),
                ),
                c"}".as_ptr(),
            ),
            Some(endl),
        );
    }

    pub unsafe fn print_heap_layout(os: *mut basic_ostream, heap: *mut Heap) {
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            let range = Heap::paged_new_space(heap);
            let mut begin = PagedNewSpace::begin(range);
            let end = PagedNewSpace::end(range);
            while begin.ne(end) {
                let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin) as *const NormalPage;
                Self::print_memory_chunk(os, page as *const BasePage, c"new_space".as_ptr());
                PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
            }
        } else {
            let semi_space_new_space = SemiSpaceNewSpace::from(Heap::new_space(heap)) as *const SemiSpaceNewSpace;
            let range = SemiSpaceNewSpace::to_space_const(semi_space_new_space);
            let mut begin = SemiSpace::begin_const(range);
            let end = SemiSpace::end_const(range);
            while begin.ne_2(end) {
                let page = <PageIteratorImpl<NormalPage>>::deref(&raw mut begin);
                Self::print_memory_chunk(os, page as *const BasePage, c"to_space".as_ptr());
                <PageIteratorImpl<NormalPage>>::inc(&raw mut begin);
            }
            let range_2 = SemiSpaceNewSpace::from_space_const(semi_space_new_space);
            let mut begin_2 = SemiSpace::begin_const(range_2);
            let end_2 = SemiSpace::end_const(range_2);
            while begin_2.ne_2(end_2) {
                let page = <PageIteratorImpl<NormalPage>>::deref(&raw mut begin_2);
                Self::print_memory_chunk(os, page as *const BasePage, c"from_space".as_ptr());
                <PageIteratorImpl<NormalPage>>::inc(&raw mut begin_2);
            }
        }
        let mut it = OldGenerationMemoryChunkIterator::new(heap);
        let mut chunk = std::ptr::null_mut::<MutablePage>();
        while !({
            chunk = OldGenerationMemoryChunkIterator::next(&raw mut it);
            chunk
        })
        .is_null()
        {
            Self::print_memory_chunk(
                os,
                chunk as *const BasePage,
                to_string(BaseSpace::identity(MutablePage::owner(chunk) as *const BaseSpace)),
            );
        }
        let range = ReadOnlySpace::pages(Heap::read_only_space(heap));
        for page in rt::values(VectorReadOnlyPage::begin_const(range).__i, VectorReadOnlyPage::end_const(range).__i) {
            Self::print_memory_chunk(os, page as *const BasePage, c"ro_space".as_ptr());
        }
    }
}
