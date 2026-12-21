// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/basic-block-profiler.cc, src/diagnostics/basic-block-profiler.h

use crate::lib::algorithm::{__unwrap_iter_impl, all_of, sort_with_comp_2};
use crate::lib::iterator::__wrap_iter;
use crate::lib::list::{ListBasicBlockProfilerData, ne};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::SetI32AllocatorI32;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapBuiltin, UnorderedMapI32UnorderedMap};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairU32, vector};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::{BLOCK_COUNTER_MARKER, BLOCK_HINT_MARKER, BUILTIN_HASH_MARKER};
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::memory::make_unique_basic_block_profiler_data;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::ArrayList;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedInt32Array, FixedUInt32Array, PrimitiveArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::PodArray;
use crate::src::objects::shared_function_info::OnHeapBasicBlockProfilerData;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerData {
    /// These vectors are indexed by reverse post-order block number.
    pub block_ids: vector<i32, allocator<i32>>,
    pub counts: vector<u32, allocator<u32>>,
    pub branches: VectorI32PairI32,
    pub function_name: string,
    pub schedule: string,
    pub code: string,
    pub hash: i32,
}

impl BasicBlockProfilerData {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.code.destroy();
        self.schedule.destroy();
        self.function_name.destroy();
        self.branches.destroy();
        self.counts.destroy();
        self.block_ids.destroy();
    }

    #[inline]
    // DCHECK_EQ(block_ids.size(), counts.size());
    pub unsafe fn n_blocks(&self) -> usize { self.block_ids.size() }

    #[inline]
    pub unsafe fn counts(&self) -> Ptr<u32> { self.counts.index(0) }
}

impl rt::Destroy for BasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicBlockProfilerData) { BasicBlockProfilerData::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfiler {
    pub data_list: ListBasicBlockProfilerData,
    pub data_list_mutex: Mutex,
}

impl BasicBlockProfiler {
    #[inline]
    pub unsafe fn construct(&self) {
        self.data_list.construct();
        self.data_list_mutex.construct();
    }

    #[inline]
    pub unsafe fn data_list(&self) -> Ptr<ListBasicBlockProfilerData> { self.data_list.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsCallGraph {
    pub builtin_call_map: UnorderedMapI32UnorderedMap,
    pub all_hash_matched: bool,
}

impl BuiltinsCallGraph {
    #[inline(always)]
    pub unsafe fn all_hash_matched(&self) -> bool { self.all_hash_matched }

    #[inline(always)]
    pub unsafe fn set_all_hash_matched(&self, all_hash_matched: bool) { self.m().all_hash_matched = all_hash_matched; }
}

impl BasicBlockProfiler {
    pub unsafe fn get() -> Ptr<Self> {
        if GET_OBJECT_GUARD.begin() {
            GET_OBJECT.p().construct_basic_block_profiler();
            GET_OBJECT_GUARD.end();
        }
        GET_OBJECT.p().get()
    }
}

pub static GET_OBJECT: rt::Global<LeakyObject<BasicBlockProfiler>> = rt::Global::zeroed();

pub static GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BuiltinsCallGraph {
    pub unsafe fn get() -> Ptr<Self> {
        if BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD.begin() {
            BUILTINS_CALL_GRAPH_GET_OBJECT.p().construct_builtins_call_graph();
            BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD.end();
        }
        BUILTINS_CALL_GRAPH_GET_OBJECT.p().get()
    }
}

pub static BUILTINS_CALL_GRAPH_GET_OBJECT: rt::Global<LeakyObject<BuiltinsCallGraph>> = rt::Global::zeroed();

pub static BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BasicBlockProfilerData {
    pub unsafe fn construct(&self, n_blocks: usize) {
        self.m().block_ids = vector::<i32, allocator<i32>>::with_n(n_blocks);
        self.m().counts = vector::<u32, allocator<u32>>::with_n_and_value_2(n_blocks, Ptr::to(&mut 0));
        self.m().branches = VectorI32PairI32::new();
        self.m().function_name = string::new();
        self.m().schedule = string::new();
        self.m().code = string::new();
        self.m().hash = 0;
    }

    pub unsafe fn set_code(&self, os: Ptr<ostringstream>) {
        rt::object!(string, t = os.str());
        self.code.assign_move(t);
    }

    pub unsafe fn set_function_name(&self, mut name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>) {
        let _name = rt::guard(name.p());
        self.function_name.assign_str_2(name.get());
    }

    pub unsafe fn set_schedule(&self, os: Ptr<ostringstream>) {
        rt::object!(string, t = os.str());
        self.schedule.assign_move(t);
    }

    pub unsafe fn set_block_id(&self, offset: usize, id: i32) {
        rt::dcheck!(offset < self.n_blocks());
        *self.block_ids.index_mut(offset).m() = id;
    }

    pub unsafe fn set_hash(&self, hash: i32) { self.m().hash = hash; }

    pub unsafe fn reset_counts(&self) {
        let mut i: usize = 0;
        while i < self.n_blocks() {
            *self.counts.index_mut(i).m() = 0;
            i += 1;
        }
    }

    pub unsafe fn add_branch(&self, true_block_id: i32, false_block_id: i32) {
        self.branches.emplace_back_with_2_args::<Ptr<i32>, Ptr<i32>, _, _>(true_block_id, false_block_id);
    }
}

impl BasicBlockProfiler {
    pub unsafe fn new_data(&self, n_blocks: usize) -> Ptr<BasicBlockProfilerData> {
        let _lock = rt::scoped(MutexGuard::new(self.data_list_mutex.p()));
        rt::scoped!(unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, data = make_unique_basic_block_profiler_data(n_blocks));
        let data_ptr = data.get();
        self.data_list.push_back(data.p());
        data_ptr
    }
}

pub unsafe fn copy_string_to_js_heap(source: Ptr<string>, isolate: Ptr<Isolate>) -> DirectHandle<String> {
    DirectHandle::from_handle(isolate.factory().new_string_from_ascii_checked(source.c_str(), AllocationType::Old))
}

impl BasicBlockProfilerData {
    pub unsafe fn construct_with_js_heap_data(
        &self,
        js_heap_data: DirectHandle<OnHeapBasicBlockProfilerData>,
        isolate: Ptr<Isolate>,
    ) {
        self.m().block_ids = vector::<i32, allocator<i32>>::new();
        self.m().counts = vector::<u32, allocator<u32>>::new();
        self.m().branches = VectorI32PairI32::new();
        self.m().function_name = string::new();
        self.m().schedule = string::new();
        self.m().code = string::new();
        self.m().hash = 0;
        self.copy_from_js_heap(js_heap_data.deref());
    }

    pub unsafe fn construct_from_on_heap_basic_block_profiler_data(
        &self,
        js_heap_data: Tagged<OnHeapBasicBlockProfilerData>,
    ) {
        self.m().block_ids = vector::<i32, allocator<i32>>::new();
        self.m().counts = vector::<u32, allocator<u32>>::new();
        self.m().branches = VectorI32PairI32::new();
        self.m().function_name = string::new();
        self.m().schedule = string::new();
        self.m().code = string::new();
        self.m().hash = 0;
        self.copy_from_js_heap(js_heap_data);
    }

    pub unsafe fn copy_from_js_heap(&self, js_heap_data: Tagged<OnHeapBasicBlockProfilerData>) {
        {
            rt::object!(string, t = js_heap_data.name().to_std_string());
            self.function_name.assign_move(t);
        }
        {
            rt::object!(string, t = js_heap_data.schedule().to_std_string());
            self.schedule.assign_move(t);
        }
        {
            rt::object!(string, t = js_heap_data.code().to_std_string());
            self.code.assign_move(t);
        }
        let counts = cast::<FixedUInt32Array, ByteArray, _, Tagged<FixedUInt32Array>>(js_heap_data.counts());
        let counts_len = *Ptr::to(&mut counts.length()).value_move();
        for i in 0..counts_len {
            self.counts.push_back_move(counts.get(i));
        }
        let block_ids = cast::<FixedInt32Array, ByteArray, _, Tagged<FixedInt32Array>>(js_heap_data.block_ids());
        let blocks_ids_len = *Ptr::to(&mut block_ids.length()).value_move();
        for i in 0..blocks_ids_len {
            self.block_ids.push_back_move(block_ids.get(i));
        }
        let branches =
            cast::<PodArray<pair<i32, i32>>, ByteArray, _, Tagged<PodArray<pair<i32, i32>>>>(js_heap_data.branches());
        let branches_len = *Ptr::to(&mut branches.length()).value_move();
        for i in 0..branches_len {
            self.branches.push_back_move(branches.get(i));
        }
        check_eq!(self.block_ids.size(), self.counts.size(), c"block_ids_.size() == counts_.size()");
        self.m().hash = js_heap_data.hash().value();
    }

    /// Copy the data from this object into an equivalent object stored on the JS
    /// heap, so that it can survive snapshotting and relocation. This must
    /// happen on the main thread during finalization of the compilation.
    pub unsafe fn copy_to_js_heap(&self, isolate: Ptr<Isolate>) -> DirectHandle<OnHeapBasicBlockProfilerData> {
        let blocks_count = self.n_blocks() as u32;
        let block_ids = <DirectHandle<FixedInt32Array>>::from_handle(FixedInt32Array::make(
            isolate,
            blocks_count,
            Ptr::to(&mut AllocationType::Old),
        ));
        for i in 0..blocks_count {
            block_ids.set(i, *self.block_ids.index_mut(i as usize));
        }
        let counts = <DirectHandle<FixedUInt32Array>>::from_handle(FixedUInt32Array::make(
            isolate,
            blocks_count,
            Ptr::to(&mut AllocationType::Old),
        ));
        for i in 0..blocks_count {
            counts.set(i, *self.counts.index_mut(i as usize));
        }
        let branches_size = self.branches.size() as u32;
        let branches = <DirectHandle<PodArray<pair<i32, i32>>>>::from_handle(PodArray::<pair<i32, i32>>::make(
            isolate,
            branches_size,
            AllocationType::Old,
        ));
        for i in 0..branches_size {
            branches.set(i, self.branches.index_mut(i as usize));
        }
        let name = copy_string_to_js_heap(self.function_name.p(), isolate);
        let schedule = copy_string_to_js_heap(self.schedule.p(), isolate);
        let code = copy_string_to_js_heap(self.code.p(), isolate);
        DirectHandle::from_handle(isolate.factory().new_on_heap_basic_block_profiler_data(
            block_ids,
            counts,
            branches,
            name,
            schedule,
            code,
            self.hash,
            AllocationType::Old,
        ))
    }
}

impl BasicBlockProfiler {
    pub unsafe fn reset_counts(&self, isolate: Ptr<Isolate>) {
        let begin = self.data_list.begin_mut();
        let end = self.data_list.end_mut();
        while ne(begin, end) {
            let data = begin.deref();
            data.reset_counts();
            begin.inc();
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = <DirectHandle<ArrayList>>::with_object(isolate.heap_mut().basic_block_profiling_data(), isolate);
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        for i in 0..list_length {
            let counts = <DirectHandle<FixedUInt32Array>>::with_object(
                cast::<FixedUInt32Array, ByteArray, _, Tagged<FixedUInt32Array>>(
                    cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(list.get(i))
                        .counts(),
                ),
                isolate,
            );
            let counts_len = *Ptr::to(&mut counts.length()).value_move();
            for j in 0..counts_len {
                counts.set(j, 0);
            }
        }
    }

    pub unsafe fn has_data(&self, isolate: Ptr<Isolate>) -> bool {
        !self.data_list.empty()
            || *Ptr::to(&mut isolate.heap_mut().basic_block_profiling_data().ulength()).value_move() > 0
    }

    pub unsafe fn print(&self, isolate: Ptr<Isolate>, os: Ptr<ostream>) {
        print_i8(print_str(os, c"---- Start Profiling Data ----".p()), b'\n' as i8);
        let begin = self.data_list.begin_mut();
        let end = self.data_list.end_mut();
        while ne(begin, end) {
            let data = begin.deref();
            print_basic_block_profiler_data(os, (*data).deref());
            begin.inc();
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = <DirectHandle<ArrayList>>::with_object(isolate.heap_mut().basic_block_profiling_data(), isolate);
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged(
                        cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(
                            list.get(i)
                        ),
                        isolate
                    ),
                    isolate
                )
            );
            print_basic_block_profiler_data(os, data);
            // Ensure that all builtin names are unique; otherwise profile-guided
            // optimization might get confused.
            check!(
                builtin_names.insert_copy_2(data.function_name.p()).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
        print_i8(print_str(os, c"---- End Profiling Data ----".p()), b'\n' as i8);
    }

    pub unsafe fn log(&self, isolate: Ptr<Isolate>, os: Ptr<ostream>) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = <DirectHandle<ArrayList>>::with_object(isolate.heap_mut().basic_block_profiling_data(), isolate);
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged(
                        cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(
                            list.get(i)
                        ),
                        isolate
                    ),
                    isolate
                )
            );
            data.log(isolate, os);
            // Ensure that all builtin names are unique; otherwise profile-guided
            // optimization might get confused.
            check!(
                builtin_names.insert_copy_2(data.function_name.p()).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
    }

    pub unsafe fn get_builtins_block_count(&self, isolate: Ptr<Isolate>) -> u32 {
        let list = isolate.heap_mut().basic_block_profiling_data();
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        let mut total: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(list.get(i));
            let counts = cast::<FixedUInt32Array, ByteArray, _, Tagged<FixedUInt32Array>>(profiler_data.counts());
            total = total.wrapping_add(*Ptr::to(&mut counts.length()).value_move());
        }
        total
    }

    pub unsafe fn for_each_executed_block_and_reset(
        &self,
        isolate: Ptr<Isolate>,
        callback: FunctionRef<unsafe fn(usize, u32)>,
    ) {
        let list = isolate.heap_mut().basic_block_profiling_data();
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        let mut block_index: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(list.get(i));
            let counts = cast::<FixedUInt32Array, ByteArray, _, Tagged<FixedUInt32Array>>(profiler_data.counts());
            let counts_len = *Ptr::to(&mut counts.length()).value_move();
            let data = <PrimitiveArrayBase<ByteArray, u8>>::begin(&counts).cast::<u32>();
            let mut j: u32 = 0;
            while j < counts_len {
                if *data.offset(j as isize) > 0 {
                    callback.call_u32(block_index);
                    *data.offset(j as isize).m() = 0;
                }
                j += 1;
                block_index = block_index.wrapping_add(1);
            }
        }
    }

    pub unsafe fn get_coverage_bitmap(&self, ret: Ptr<VectorBool>, isolate: Ptr<Isolate>) {
        let list = isolate.heap_mut().basic_block_profiling_data();
        *ret.m() = VectorBool::new();
        let _out = rt::guard(ret);
        let list_length = *Ptr::to(&mut list.ulength()).value_move();
        for i in 0..list_length {
            let profiler_data =
                cast::<OnHeapBasicBlockProfilerData, Object, _, Tagged<OnHeapBasicBlockProfilerData>>(list.get(i));
            let counts = cast::<FixedUInt32Array, ByteArray, _, Tagged<FixedUInt32Array>>(profiler_data.counts());
            let counts_len = *Ptr::to(&mut counts.length()).value_move();
            let data = <PrimitiveArrayBase<ByteArray, u8>>::begin(&counts).cast::<u32>();
            for j in 0..counts_len {
                ret.push_back(Ptr::to(&mut (*data.offset(j as isize) > 0)));
            }
        }
        core::mem::forget(_out);
    }
}

impl BasicBlockProfilerData {
    pub unsafe fn log(&self, isolate: Ptr<Isolate>, os: Ptr<ostream>) {
        let mut any_nonzero_counter = false;
        let mut i: usize = 0;
        while i < self.n_blocks() {
            if *self.counts.index_mut(i) > 0 {
                any_nonzero_counter = true;
                print_i8(
                    print_str(
                        print_str(
                            print_str(
                                print_str(print_str(os, BLOCK_COUNTER_MARKER.p().cast()), LOG_NEXT.p().cast()),
                                self.function_name.c_str(),
                            ),
                            LOG_NEXT.p().cast(),
                        )
                        .shl_i32(*self.block_ids.index_mut(i)),
                        LOG_NEXT.p().cast(),
                    )
                    .shl_u32(*self.counts.index_mut(i)),
                    b'\n' as i8,
                );
            }
            i += 1;
        }
        if any_nonzero_counter {
            let mut i: usize = 0;
            while i < self.branches.size() {
                print_i8(
                    print_str(
                        print_str(
                            print_str(
                                print_str(print_str(os, BLOCK_HINT_MARKER.p().cast()), LOG_NEXT.p().cast()),
                                self.function_name.c_str(),
                            ),
                            LOG_NEXT.p().cast(),
                        )
                        .shl_i32(self.branches.index_mut(i).first),
                        LOG_NEXT.p().cast(),
                    )
                    .shl_i32(self.branches.index_mut(i).second),
                    b'\n' as i8,
                );
                i += 1;
            }
            print_i8(
                print_str(
                    print_str(
                        print_str(print_str(os, BUILTIN_HASH_MARKER.p().cast()), LOG_NEXT.p().cast()),
                        self.function_name.c_str(),
                    ),
                    LOG_NEXT.p().cast(),
                )
                .shl_i32(self.hash),
                b'\n' as i8,
            );
        }
    }
}

pub static LOG_NEXT: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\t"));

pub unsafe fn print_basic_block_profiler_data(os: Ptr<ostream>, d: Ptr<BasicBlockProfilerData>) -> Ptr<ostream> {
    if all_of::<_, u32>(d.counts.cbegin(), d.counts.cend(), |count: u32| count == 0) {
        // No data was collected for this function.
        return os;
    }
    let mut name = c"unknown function".p();
    if !d.function_name.empty() {
        name = d.function_name.c_str();
    }
    if !d.schedule.empty() {
        print_i8(
            print_str(
                print_str(print_str(print_str(os, c"schedule for ".p()), name), c" (B0 entered ".p())
                    .shl_u32(*d.counts.index(0)),
                c" times)".p(),
            ),
            b'\n' as i8,
        );
        print_i8(print_str(os, d.schedule.c_str()), b'\n' as i8);
    }
    print_i8(print_str(print_str(print_str(os, c"block counts for ".p()), name), c":".p()), b'\n' as i8);
    rt::scoped!(VectorUsizePairU32, pairs = VectorUsizePairU32::new());
    pairs.reserve(d.n_blocks());
    let mut i: usize = 0;
    while i < d.n_blocks() {
        pairs.push_back_move(make_pair::<Ptr<usize>, Ptr<u32>, _, _, usize, u32>(i, *d.counts.index(i)));
        i = i.wrapping_add(1);
    }
    sort_with_comp_2::<
        _,
        pair<usize, u32>,
        Ptr<pair<usize, u32>>,
        __unwrap_iter_impl<__wrap_iter<Ptr<pair<usize, u32>>>>,
    >(pairs.begin_mut(), pairs.end_mut(), |left: pair<usize, u32>, right: pair<usize, u32>| -> bool {
        if right.second == left.second {
            return left.first < right.first;
        }
        right.second < left.second
    });
    for it in rt::values(pairs.begin_mut().__i, pairs.end_mut().__i) {
        if it.second == 0 {
            break;
        }
        print_i8(
            print_str(print_str(os, c"block B".p()).shl_usize(it.first), c" : ".p()).shl_u32(it.second),
            b'\n' as i8,
        );
    }
    print_i8(os, b'\n' as i8);
    if !d.code.empty() {
        print_i8(print_str(os, d.code.c_str()), b'\n' as i8);
    }
    os
}

impl BuiltinsCallGraph {
    pub unsafe fn construct(&self) {
        self.m().builtin_call_map = UnorderedMapI32UnorderedMap::new();
        self.m().all_hash_matched = true;
    }

    pub unsafe fn add_builtin_call(&self, mut caller: Builtin, mut callee: Builtin, mut block_id: i32) {
        if self.builtin_call_map.count_2(caller.p()) == 0 {
            self.builtin_call_map.emplace_ref(caller.p(), Ptr::to(&mut rt::scoped(UnorderedMapBuiltin::new()).0));
        }
        let callees = self.builtin_call_map.at_mut(caller.p());
        if callees.count_2(block_id.p()) == 0 {
            rt::object!(t = SetI32AllocatorI32::construct());
            callees.emplace_ref(block_id.p(), t);
        }
        let block_callees = callees.at_mut(block_id.p());
        if block_callees.count_builtin(callee.p()) == 0 {
            block_callees.emplace(callee.p());
        }
    }

    pub unsafe fn get_builtin_callees(&self, builtin: Builtin) -> Ptr<UnorderedMapBuiltin> {
        if self.builtin_call_map.count_2(builtin.p()) == 0 {
            return Ptr::null();
        }
        self.builtin_call_map.at_mut(builtin.p())
    }
}
