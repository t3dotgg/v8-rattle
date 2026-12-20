// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/binary-trees_perf.cc

use crate::imports::cout;
use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, New, make_garbage_collected};
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::base::lazy_instance::Construct;
use crate::src::copies::lib::ostream::endl;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::SOURCE_LOCATION_IMPL_3_VALUE;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::{State, StateIterator};
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;

// Implementation of the binary trees benchmark of the computer language
// benchmarks game. See
//   https://benchmarksgame-team.pages.debian.net/benchmarksgame/performance/binarytrees.html

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees {
    pub base: BenchmarkWithHeap,
}

impl BinaryTrees {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BenchmarkWithHeap::destroy(this as *mut BenchmarkWithHeap); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BenchmarkWithHeap::construct(this as *mut BenchmarkWithHeap);
        *(this as *mut *const rt::Table) = rt::table!(BINARY_TREES_VTABLE);
        Benchmark::iterations(this as *mut Benchmark, 1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTreesVtable {
    pub destroy: unsafe fn(*mut BinaryTrees),
    pub delete: unsafe fn(*mut BinaryTrees),
    pub run: unsafe fn(*mut BinaryTrees, *mut State),
    pub set_up: unsafe fn(*mut BinaryTrees, *const State),
    pub tear_down: unsafe fn(*mut BinaryTrees, *const State),
    pub set_up_2: unsafe fn(*mut BinaryTrees, *mut State),
    pub tear_down_2: unsafe fn(*mut BinaryTrees, *mut State),
    pub benchmark_case: unsafe fn(*mut BinaryTrees, *mut State),
}

pub static BINARY_TREES_VTABLE: rt::Const<(rt::VTable<BinaryTreesVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BinaryTreesVtable {
        destroy: BinaryTrees::destroy,
        delete: |p0| unsafe {
            BinaryTrees::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
        set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
        tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
        set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
        tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
        benchmark_case: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TreeNode {
    pub left: BasicMember<TreeNode, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub right: BasicMember<TreeNode, StrongMemberTag, DijkstraWriteBarrierPolicy>,
}

impl TreeNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            left: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
            right: <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::new(),
        }
    }
}

rt::forward!(TreeNode as New: new() -> Self = Self::new);

impl TreeNode {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace::<Self>(visitor, &raw const (*this).left);
        Visitor::trace::<Self>(visitor, &raw const (*this).right);
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *const Self {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_tree_node_ptr(&raw const (*this).left)
    }

    #[inline]
    pub unsafe fn set_left(this: *mut Self, node: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).left, node);
    }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const Self {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::to_tree_node_ptr(&raw const (*this).right)
    }

    #[inline]
    pub unsafe fn set_right(this: *mut Self, node: *mut Self) {
        <BasicMember<Self, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_ptr(&raw mut (*this).right, node);
    }

    #[inline]
    pub unsafe fn check(this: *const Self) -> usize {
        if !Self::left(this).is_null() {
            Self::check(Self::left(this)).wrapping_add(Self::check(Self::right(this))).wrapping_add(1)
        } else {
            1
        }
    }
}

pub unsafe fn create_tree(alloc_handle: *mut AllocationHandle, depth: usize) -> *mut TreeNode {
    let node = make_garbage_collected::<TreeNode, AllocationDispatcher<TreeNode, { CanContainMixins::No as i32 }>, 0>(
        alloc_handle,
    );
    if depth > 0 {
        TreeNode::set_left(node, create_tree(alloc_handle, depth - 1));
        TreeNode::set_right(node, create_tree(alloc_handle, depth - 1));
    }
    node
}

pub unsafe fn loop_(alloc_handle: *mut AllocationHandle, iterations: usize, depth: usize) {
    let mut check: usize = 0;
    for _ in 0..iterations {
        check = check.wrapping_add(TreeNode::check(create_tree(alloc_handle, depth)));
    }
    ostream::shl(
        ostream::shl_usize(
            print_str(
                ostream::shl_usize(
                    print_str(ostream::shl_usize(cout.p(), iterations), c"\t  trees of depth ".as_ptr()),
                    depth,
                ),
                c"\t check: ".as_ptr(),
            ),
            check,
        ),
        Some(endl),
    );
}

pub unsafe fn trees(alloc_handle: *mut AllocationHandle, max_depth: usize) {
    // Keep the long-lived tree in a Persistent to allow for concurrent GC to
    // immediately find it.
    rt::object!(
        long_lived_tree = BasicPersistent::<TreeNode, StrongPersistentPolicy>::construct_tree_node(
            create_tree(alloc_handle, max_depth),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_3_VALUE.p() })
        )
    );
    let min_depth: usize = 4;
    let max_iterations = 16i32.wrapping_shl(max_depth as u32) as usize;
    let mut depth = min_depth;
    while depth <= max_depth {
        let iterations = max_iterations.wrapping_shr(depth as u32);
        loop_(alloc_handle, iterations, depth);
        depth = depth.wrapping_add(2);
    }
    print_str(
        ostream::shl_usize(
            print_str(
                print_str(
                    ostream::shl_usize(print_str(cout.p(), c"long lived tree of depth ".as_ptr()), max_depth),
                    c"\t ".as_ptr(),
                ),
                c"check: ".as_ptr(),
            ),
            TreeNode::check(BasicPersistent::<TreeNode, StrongPersistentPolicy>::arrow(long_lived_tree)),
        ),
        c"\n".as_ptr(),
    );
}

pub unsafe fn run_binary_trees(heap: *mut Heap) {
    let max_depth: usize = 21;
    let alloc_handle = Heap::get_allocation_handle(heap);
    let stretch_depth = max_depth + 1;
    ostream::shl(
        ostream::shl_usize(
            print_str(
                print_str(
                    ostream::shl_usize(print_str(cout.p(), c"stretch tree of depth ".as_ptr()), stretch_depth),
                    c"\t ".as_ptr(),
                ),
                c"check: ".as_ptr(),
            ),
            TreeNode::check(create_tree(alloc_handle, stretch_depth)),
        ),
        Some(endl),
    );
    trees(alloc_handle, max_depth);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTreesV1Benchmark {
    pub base: BinaryTrees,
}

impl BinaryTreesV1Benchmark {
    pub unsafe fn benchmark_case(this: *mut Self, st: *mut State) {
        let mut begin = State::begin(st);
        let end = State::end(st);
        while begin.ne(&raw const end) {
            run_binary_trees(BenchmarkWithHeap::heap(this as *const BenchmarkWithHeap));
            StateIterator::inc(&raw mut begin);
        }
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const BinaryTreesV1BenchmarkVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BinaryTrees::destroy(this as *mut BinaryTrees); }
}

pub static BENCHMARK_UNIQ_2_BINARY_TREES_V1_BENCHMARK: rt::Late<*const Benchmark> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_binary_trees_v1_benchmark() {
    *BENCHMARK_UNIQ_2_BINARY_TREES_V1_BENCHMARK.start() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr::<
            unique_ptr<BinaryTreesV1Benchmark, default_delete<BinaryTreesV1Benchmark>>,
            BinaryTreesV1Benchmark,
        >(&mut rt::scoped(make_unique_2::<BinaryTreesV1Benchmark>()).0))
    };
}

rt::forward!(BinaryTreesV1Benchmark as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(BinaryTreesV1Benchmark as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl BinaryTreesV1Benchmark {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BinaryTrees::construct(this as *mut BinaryTrees);
        *(this as *mut *const rt::Table) = rt::table!(BINARY_TREES_V1_BENCHMARK_VTABLE);
        Benchmark::set_name(
            this as *mut Benchmark,
            &rt::scoped(string::with_s(c"BinaryTrees/V1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTreesV1BenchmarkVtable {
    pub destroy: unsafe fn(*mut BinaryTreesV1Benchmark),
    pub delete: unsafe fn(*mut BinaryTreesV1Benchmark),
    pub run: unsafe fn(*mut BinaryTreesV1Benchmark, *mut State),
    pub set_up: unsafe fn(*mut BinaryTreesV1Benchmark, *const State),
    pub tear_down: unsafe fn(*mut BinaryTreesV1Benchmark, *const State),
    pub set_up_2: unsafe fn(*mut BinaryTreesV1Benchmark, *mut State),
    pub tear_down_2: unsafe fn(*mut BinaryTreesV1Benchmark, *mut State),
    pub benchmark_case: unsafe fn(*mut BinaryTreesV1Benchmark, *mut State),
}

pub static BINARY_TREES_V1_BENCHMARK_VTABLE: rt::Const<(rt::VTable<BinaryTreesV1BenchmarkVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BinaryTreesV1BenchmarkVtable {
            destroy: BinaryTreesV1Benchmark::destroy,
            delete: |p0| unsafe {
                BinaryTreesV1Benchmark::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: |p0, p1| unsafe { Fixture::run(p0 as *mut Fixture, p1) },
            set_up: |p0, p1| unsafe { Fixture::set_up(p0 as *mut Fixture, p1) },
            tear_down: |p0, p1| unsafe { Fixture::tear_down(p0 as *mut Fixture, p1) },
            set_up_2: |p0, p1| unsafe { BenchmarkWithHeap::set_up(p0 as *mut BenchmarkWithHeap, p1) },
            tear_down_2: |p0, p1| unsafe { BenchmarkWithHeap::tear_down(p0 as *mut BenchmarkWithHeap, p1) },
            benchmark_case: BinaryTreesV1Benchmark::benchmark_case,
        },
    },));
