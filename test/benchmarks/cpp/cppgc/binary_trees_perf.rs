// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/benchmarks/cpp/cppgc/binary-trees_perf.cc

use std::ptr;
use crate::imports::cout;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::{DijkstraWriteBarrierPolicy, StrongPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::print_str;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::opaque::StrongMemberTag;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::heap::cppgc_internal::object_allocator::AllocationHandle;
use crate::test_::benchmarks::cpp::cppgc::benchmark_utils::BenchmarkWithHeap;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::memory::make_unique_binary_trees_v1_benchmark;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::source_location::SOURCE_LOCATION_IMPL_3_VALUE;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::{Benchmark, Fixture};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_register::register_benchmark_internal;
use rt::{Place as _, Ptr, Text as _};

// Implementation of the binary trees benchmark of the computer language
// benchmarks game. See
//   https://benchmarksgame-team.pages.debian.net/benchmarksgame/performance/binarytrees.html

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTrees {
    pub base: BenchmarkWithHeap,
}

rt::derives!(BinaryTrees, base: BenchmarkWithHeap);

impl BinaryTrees {
    #[inline]
    pub unsafe fn destroy(&self) { BenchmarkWithHeap::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        BenchmarkWithHeap::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BINARY_TREES_VTABLE));
        self.iterations(1);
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
    type_info: ptr::null(),
    slots: BinaryTreesVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
        set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
        tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
        set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).set_up(Ptr::new(p1)) },
        tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).tear_down(Ptr::new(p1)) },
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
    pub unsafe fn new() -> Self { Self { left: BasicMember::new(), right: BasicMember::new() } }
}

rt::forward!(TreeNode as New: new() -> Self = Self::new);

impl TreeNode {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace(self.left.p());
        visitor.trace(self.right.p());
    }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Self> { self.left.to_ptr() }

    #[inline]
    pub unsafe fn set_left(&self, node: Ptr<Self>) { self.left.assign_ptr(node); }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<Self> { self.right.to_ptr() }

    #[inline]
    pub unsafe fn set_right(&self, node: Ptr<Self>) { self.right.assign_ptr(node); }

    #[inline]
    pub unsafe fn check(&self) -> usize {
        if !self.left().is_null() { self.left().check().wrapping_add(self.right().check()).wrapping_add(1) } else { 1 }
    }
}

pub unsafe fn create_tree(alloc_handle: Ptr<AllocationHandle>, depth: usize) -> Ptr<TreeNode> {
    let node = make_garbage_collected::<TreeNode>(alloc_handle);
    if depth > 0 {
        node.set_left(create_tree(alloc_handle, depth - 1));
        node.set_right(create_tree(alloc_handle, depth - 1));
    }
    node
}

pub unsafe fn loop_(alloc_handle: Ptr<AllocationHandle>, iterations: usize, depth: usize) {
    let mut check: usize = 0;
    for _ in 0..iterations {
        check = check.wrapping_add(create_tree(alloc_handle, depth).check());
    }
    print_str(
        print_str(cout.p().shl_usize(iterations), c"\t  trees of depth ".p()).shl_usize(depth),
        c"\t check: ".p(),
    )
    .shl_usize(check)
    .shl(Some(endl_plain));
}

pub unsafe fn trees(alloc_handle: Ptr<AllocationHandle>, max_depth: usize) {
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
        print_str(
            print_str(print_str(cout.p(), c"long lived tree of depth ".p()).shl_usize(max_depth), c"\t ".p()),
            c"check: ".p(),
        )
        .shl_usize(long_lived_tree.check()),
        c"\n".p(),
    );
}

pub unsafe fn run_binary_trees(heap: Ptr<Heap>) {
    let max_depth: usize = 21;
    let alloc_handle = heap.get_allocation_handle();
    let stretch_depth = max_depth + 1;
    print_str(
        print_str(print_str(cout.p(), c"stretch tree of depth ".p()).shl_usize(stretch_depth), c"\t ".p()),
        c"check: ".p(),
    )
    .shl_usize(create_tree(alloc_handle, stretch_depth).check())
    .shl(Some(endl_plain));
    trees(alloc_handle, max_depth);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryTreesV1Benchmark {
    pub base: BinaryTrees,
}

rt::derives!(BinaryTreesV1Benchmark, base: BinaryTrees);

impl BinaryTreesV1Benchmark {
    pub unsafe fn benchmark_case(&self, st: Ptr<State>) {
        let begin = st.begin();
        let end = st.end();
        while begin.ne(end.p()) {
            run_binary_trees(self.heap());
            begin.inc();
        }
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<BinaryTreesV1BenchmarkVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { BinaryTrees::destroy(self); }
}

pub static BENCHMARK_UNIQ_2_BINARY_TREES_V1_BENCHMARK: rt::Late<Ptr<Benchmark>> = rt::Late::zeroed();

pub unsafe fn start_benchmark_uniq_2_binary_trees_v1_benchmark() {
    *BENCHMARK_UNIQ_2_BINARY_TREES_V1_BENCHMARK.start().m() = {
        register_benchmark_internal(unique_ptr::<Benchmark, default_delete<Benchmark>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_binary_trees_v1_benchmark()).0,
        )))
    };
}

impl BinaryTreesV1Benchmark {
    #[inline]
    pub unsafe fn construct(&self) {
        BinaryTrees::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BINARY_TREES_V1_BENCHMARK_VTABLE));
        self.set_name(Ptr::to(
            &mut rt::scoped(string::with_value(c"BinaryTrees/V1".p(), rt::zeroed!(allocator<i8>))).0,
        ));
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
        type_info: ptr::null(),
        slots: BinaryTreesV1BenchmarkVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).run(Ptr::new(p1)) },
            set_up: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).set_up(Ptr::new(p1)) },
            tear_down: |p0, p1| unsafe { Ptr::new(p0 as *mut Fixture).tear_down(Ptr::new(p1)) },
            set_up_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).set_up(Ptr::new(p1)) },
            tear_down_2: |p0, p1| unsafe { Ptr::new(p0 as *mut BenchmarkWithHeap).tear_down(Ptr::new(p1)) },
            benchmark_case: |p0, p1| unsafe { (*p0).benchmark_case(Ptr::new(p1)) },
        },
    },));
