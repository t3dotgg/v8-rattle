// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/binary-trees_perf.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::BasicMember_TreeNode_411a;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Benchmark;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::allocation::MakeGarbageCollected_TreeNode;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::unique_ptr::make_unique_BinaryTrees_V1_Benchmark_0;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::__Cr_source_location___impl_value_55df0;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, State_StateIterator};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::RegisterBenchmarkInternal;

// Implementation of the binary trees benchmark of the computer language
// benchmarks game. See
//   https://benchmarksgame-team.pages.debian.net/benchmarksgame/performance/binarytrees.html

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees {
    pub base: BenchmarkWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees_vtable {
    pub destroy: unsafe fn(*mut BinaryTrees),
    pub delete: unsafe fn(*mut BinaryTrees),
    pub Run: unsafe fn(*mut BinaryTrees, *mut State),
    pub SetUp: unsafe fn(*mut BinaryTrees, *const State),
    pub TearDown: unsafe fn(*mut BinaryTrees, *const State),
    pub SetUp_2: unsafe fn(*mut BinaryTrees, *mut State),
    pub TearDown_2: unsafe fn(*mut BinaryTrees, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BinaryTrees, *mut State),
}

pub static BinaryTrees_VTABLE: rt::Const<(rt::VTable<BinaryTrees_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinaryTrees_vtable {
        destroy: BinaryTrees::dtor,
        delete: |p0| unsafe {
            BinaryTrees::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
        SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
        TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
        SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
        TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
        BenchmarkCase: |p0, p1| rt::pure_virtual(),
    },
},));

impl BinaryTrees {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BenchmarkWithHeap::dtor(this as *mut BenchmarkWithHeap); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BenchmarkWithHeap::ctor(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = &raw const BinaryTrees_VTABLE.0.0.slots as *const rt::Table;
        Benchmark::Iterations(this as *mut Benchmark, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeNode {
    pub left_: BasicMember_TreeNode_411a,
    pub right_: BasicMember_TreeNode_411a,
}

impl TreeNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            left_: BasicMember_TreeNode_411a::internal_new_0c6a5(),
            right_: BasicMember_TreeNode_411a::internal_new_0c6a5(),
        }
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_TreeNode(visitor, &raw const (*this).left_);
        Visitor::Trace_TreeNode(visitor, &raw const (*this).right_);
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Self {
        BasicMember_TreeNode_411a::to_TreeNode_ptr(&raw const (*this).left_)
    }

    #[inline]
    pub unsafe fn set_left(this: *mut Self, node: *mut Self) {
        BasicMember_TreeNode_411a::internal_op_assign_T_b2b1d(&raw mut (*this).left_, node);
    }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Self {
        BasicMember_TreeNode_411a::to_TreeNode_ptr(&raw const (*this).right_)
    }

    #[inline]
    pub unsafe fn set_right(this: *mut Self, node: *mut Self) {
        BasicMember_TreeNode_411a::internal_op_assign_T_b2b1d(&raw mut (*this).right_, node);
    }

    #[inline]
    pub unsafe fn Check(this: *const Self) -> usize {
        if !Self::left(this).is_null() {
            Self::Check(Self::left(this)).wrapping_add(Self::Check(Self::right(this))).wrapping_add(1)
        } else {
            1
        }
    }
}

pub unsafe fn CreateTree(alloc_handle: *mut AllocationHandle, depth: usize) -> *mut TreeNode {
    let node = MakeGarbageCollected_TreeNode(alloc_handle);
    if depth > 0 {
        TreeNode::set_left(node, CreateTree(alloc_handle, depth.wrapping_sub(1)));
        TreeNode::set_right(node, CreateTree(alloc_handle, depth.wrapping_sub(1)));
    }
    node
}

pub unsafe fn Loop(alloc_handle: *mut AllocationHandle, iterations: usize, depth: usize) {
    let mut check: usize = 0;
    for _ in 0..iterations {
        check = check.wrapping_add(TreeNode::Check(CreateTree(alloc_handle, depth)));
    }
    ostream::__Cr_op_shl_fn_54236(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(cout.p(), iterations),
                        c"\t  trees of depth ".as_ptr(),
                    ),
                    depth,
                ),
                c"\t check: ".as_ptr(),
            ),
            check,
        ),
        Some(endl_i8_char_traits_i8),
    );
}

pub unsafe fn Trees(alloc_handle: *mut AllocationHandle, max_depth: usize) {
    // Keep the long-lived tree in a Persistent to allow for concurrent GC to
    // immediately find it.
    rt::local!(long_lived_tree, BasicPersistent<TreeNode, StrongPersistentPolicy>);
    BasicPersistent::<TreeNode, StrongPersistentPolicy>::ctor_TreeNode_ptr(
        long_lived_tree,
        CreateTree(alloc_handle, max_depth),
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_55df0.p() }),
    );
    let _long_lived_tree = rt::guard(long_lived_tree);
    let kMinDepth: usize = 4;
    let max_iterations = 16i32.wrapping_shl(max_depth as u32) as usize;
    let mut depth = kMinDepth;
    while depth <= max_depth {
        let iterations = max_iterations.wrapping_shr(depth as u32);
        Loop(alloc_handle, iterations, depth);
        depth = depth.wrapping_add(2);
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"long lived tree of depth ".as_ptr()),
                        max_depth,
                    ),
                    c"\t ".as_ptr(),
                ),
                c"check: ".as_ptr(),
            ),
            TreeNode::Check(BasicPersistent::<TreeNode, StrongPersistentPolicy>::op_arrow(long_lived_tree)),
        ),
        c"\n".as_ptr(),
    );
}

pub unsafe fn RunBinaryTrees(heap: *mut Heap) {
    let max_depth: usize = 21;
    let alloc_handle = Heap::GetAllocationHandle(heap);
    let stretch_depth = max_depth.wrapping_add(1);
    ostream::__Cr_op_shl_fn_54236(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"stretch tree of depth ".as_ptr()),
                        stretch_depth,
                    ),
                    c"\t ".as_ptr(),
                ),
                c"check: ".as_ptr(),
            ),
            TreeNode::Check(CreateTree(alloc_handle, stretch_depth)),
        ),
        Some(endl_i8_char_traits_i8),
    );
    Trees(alloc_handle, max_depth);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees_V1_Benchmark {
    pub base: BinaryTrees,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees_V1_Benchmark_vtable {
    pub destroy: unsafe fn(*mut BinaryTrees_V1_Benchmark),
    pub delete: unsafe fn(*mut BinaryTrees_V1_Benchmark),
    pub Run: unsafe fn(*mut BinaryTrees_V1_Benchmark, *mut State),
    pub SetUp: unsafe fn(*mut BinaryTrees_V1_Benchmark, *const State),
    pub TearDown: unsafe fn(*mut BinaryTrees_V1_Benchmark, *const State),
    pub SetUp_2: unsafe fn(*mut BinaryTrees_V1_Benchmark, *mut State),
    pub TearDown_2: unsafe fn(*mut BinaryTrees_V1_Benchmark, *mut State),
    pub BenchmarkCase: unsafe fn(*mut BinaryTrees_V1_Benchmark, *mut State),
}

pub static BinaryTrees_V1_Benchmark_VTABLE: rt::Const<(rt::VTable<BinaryTrees_V1_Benchmark_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BinaryTrees_V1_Benchmark_vtable {
            destroy: BinaryTrees_V1_Benchmark::dtor,
            delete: |p0| unsafe {
                BinaryTrees_V1_Benchmark::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0, p1| unsafe { Fixture::Run(p0 as *mut Fixture, p1) },
            SetUp: |p0, p1| unsafe { Fixture::benchmark_SetUp_State_ref_f0140(p0 as *mut Fixture, p1) },
            TearDown: |p0, p1| unsafe { Fixture::benchmark_TearDown_State_ref_170b5(p0 as *mut Fixture, p1) },
            SetUp_2: |p0, p1| unsafe { BenchmarkWithHeap::SetUp(p0 as *mut BenchmarkWithHeap, p1) },
            TearDown_2: |p0, p1| unsafe { BenchmarkWithHeap::TearDown(p0 as *mut BenchmarkWithHeap, p1) },
            BenchmarkCase: BinaryTrees_V1_Benchmark::BenchmarkCase,
        },
    },));

impl BinaryTrees_V1_Benchmark {
    pub unsafe fn BenchmarkCase(this: *mut Self, st: *mut State) {
        let mut begin_1 = State::begin(st);
        let end_1 = State::end(st);
        while begin_1.op_ne(&raw const end_1) {
            RunBinaryTrees(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap));
            State_StateIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BinaryTrees::ctor(this as *mut BinaryTrees);
        *(this as *mut *const rt::Table) = &raw const BinaryTrees_V1_Benchmark_VTABLE.0.0.slots as *const rt::Table;
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BinaryTrees/V1".as_ptr(), rt::zeroed!(allocator<i8>));
            Benchmark::SetName(this as *mut Benchmark, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BinaryTrees::dtor(this as *mut BinaryTrees); }
}

pub static benchmark_uniq_2BinaryTrees_V1_Benchmark: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2BinaryTrees_V1_Benchmark() {
    *benchmark_uniq_2BinaryTrees_V1_Benchmark.start() = {
        RegisterBenchmarkInternal(unique_ptr_Benchmark::__Cr_new_T_192_5224d::<BinaryTrees_V1_Benchmark>(
            &mut rt::scoped(make_unique_BinaryTrees_V1_Benchmark_0()).0,
        ))
    };
}
