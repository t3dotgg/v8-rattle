// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-tracer.cc, src/heap/heap-layout-tracer.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::v8_callbacks::{
    GCCallbackFlags, GCType, kGCTypeMarkSweepCompact, kGCTypeMinorMarkSweep, kGCTypeScavenge,
};
use crate::include::v8_isolate::Isolate;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__vector::vector::vector_ReadOnlyPage_ptr;
use crate::opaque::GCEpochTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::ToString_AllocationSpace;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{PagedNewSpace, SemiSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::OldGenerationMemoryChunkIterator;
use crate::src::heap::read_only_spaces::ReadOnlySpace;
use crate::src::heap::spaces::PageIteratorImpl;
use crate::src::utils::utils::PrintF;

#[inline]
pub unsafe fn TypeToCollectorName(gc_type: GCType) -> *const i8 {
    match gc_type {
        kGCTypeScavenge => return c"Scavenger".as_ptr(),
        kGCTypeMarkSweepCompact => return c"Mark-Compact".as_ptr(),
        kGCTypeMinorMarkSweep => return c"Minor Mark-Sweep".as_ptr(),
        _ => {}
    }
    c"Unknown collector".as_ptr()
}

impl HeapLayoutTracer {
    // static
    pub unsafe fn GCProloguePrintHeapLayout(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let heap =
            crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
        // gc_count_ will increase after this callback, manually add 1.
        PrintF(
            c"Before GC:%d,".as_ptr(),
            rt::va!((*StrongAlias::<GCEpochTag, u32>::base_value_c69e5(&mut Heap::gc_count(heap))).wrapping_add(1)),
        );
        PrintF(c"collector_name:%s\n".as_ptr(), rt::va!(TypeToCollectorName(gc_type)));
        Self::PrintHeapLayout(cout.p(), heap);
    }

    // static
    pub unsafe fn GCEpiloguePrintHeapLayout(
        isolate: *mut Isolate,
        gc_type: GCType,
        flags: GCCallbackFlags,
        data: *mut rt::c_void,
    ) {
        let heap =
            crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
        PrintF(
            c"After GC:%d,".as_ptr(),
            rt::va!(*StrongAlias::<GCEpochTag, u32>::base_value_c69e5(&mut Heap::gc_count(heap))),
        );
        PrintF(c"collector_name:%s\n".as_ptr(), rt::va!(TypeToCollectorName(gc_type)));
        Self::PrintHeapLayout(cout.p(), heap);
    }

    // static
    pub unsafe fn PrintMemoryChunk(os: *mut ostream, chunk: *const BasePage, owner_name: *const i8) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_usize(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    ostream::op_shl_void_ptr(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    op_shl_char_traits_i8_i8_ptr(
                                                                        os,
                                                                        c"{owner:".as_ptr(),
                                                                    ),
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
            Some(endl_i8_char_traits_i8),
        );
    }

    // static
    pub unsafe fn PrintHeapLayout(os: *mut ostream, heap: *mut Heap) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            let range_1 = Heap::paged_new_space(heap);
            let mut begin_1 = PagedNewSpace::begin(range_1);
            let end_1 = PagedNewSpace::end(range_1);
            while begin_1.internal_op_ne_T_const_55b61(end_1) {
                let page =
                    PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1) as *const NormalPage;
                Self::PrintMemoryChunk(os, page as *const BasePage, c"new_space".as_ptr());
                PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
            }
        } else {
            let semi_space_new_space = SemiSpaceNewSpace::From(Heap::new_space(heap)) as *const SemiSpaceNewSpace;
            let range_2 = SemiSpaceNewSpace::to_space_const(semi_space_new_space);
            let mut begin_2 = SemiSpace::begin_const(range_2);
            let end_2 = SemiSpace::end_const(range_2);
            while begin_2.internal_op_ne_T_const_fff1b(end_2) {
                let page = PageIteratorImpl::<NormalPage, *const NormalPage>::op_deref(&raw mut begin_2);
                Self::PrintMemoryChunk(os, page as *const BasePage, c"to_space".as_ptr());
                PageIteratorImpl::<NormalPage, *const NormalPage>::internal_op_inc_91afd(&raw mut begin_2);
            }
            let range_3 = SemiSpaceNewSpace::from_space_const(semi_space_new_space);
            let mut begin_3 = SemiSpace::begin_const(range_3);
            let end_3 = SemiSpace::end_const(range_3);
            while begin_3.internal_op_ne_T_const_fff1b(end_3) {
                let page = PageIteratorImpl::<NormalPage, *const NormalPage>::op_deref(&raw mut begin_3);
                Self::PrintMemoryChunk(os, page as *const BasePage, c"from_space".as_ptr());
                PageIteratorImpl::<NormalPage, *const NormalPage>::internal_op_inc_91afd(&raw mut begin_3);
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
            Self::PrintMemoryChunk(
                os,
                chunk as *const BasePage,
                ToString_AllocationSpace(BaseSpace::identity(MutablePage::owner(chunk) as *const BaseSpace)),
            );
        }
        let range_4 = ReadOnlySpace::pages(Heap::read_only_space(heap));
        for page in rt::values(
            vector_ReadOnlyPage_ptr::begin_const(range_4).__i_,
            vector_ReadOnlyPage_ptr::end_const(range_4).__i_,
        ) {
            Self::PrintMemoryChunk(os, page as *const BasePage, c"ro_space".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapLayoutTracer {
    pub _empty: u8,
}
