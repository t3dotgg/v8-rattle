// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/basic-block-profiler.cc, src/diagnostics/basic-block-profiler.h

use crate::include::v8_maybe::Destroy;
use crate::lib::list::{ListBasicBlockProfilerData, __list_iterator, ne};
use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{ostream, print_i8, print_str};
use crate::lib::set::SetI32Allocator;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapBuiltin, UnorderedMapI32UnorderedMap};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorI32PairI32, VectorUsizePairU32, vector};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::{Construct, Construct_2, LeakyObject};
use crate::src::base::logging::{check, check_eq_3};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::{BLOCK_COUNTER_MARKER, BLOCK_HINT_MARKER, BUILTIN_HASH_MARKER};
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::algorithm::{all_of, sort_with_comp_usize};
use crate::src::copies::lib::memory::make_unique_basic_block_profiler_data;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedInt32Array, FixedUInt32Array, PrimitiveArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::{PodArray, PodArrayBase};
use crate::src::objects::shared_function_info::OnHeapBasicBlockProfilerData;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};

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
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).code);
        string::destroy(&raw mut (*this).schedule);
        string::destroy(&raw mut (*this).function_name);
        VectorI32PairI32::destroy(&raw mut (*this).branches);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).counts);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).block_ids);
    }
}

rt::forward!(BasicBlockProfilerData as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BasicBlockProfilerData {
    #[inline]
    pub unsafe fn n_blocks(this: *const Self) -> usize {
        vector::<i32, allocator<i32>>::size(&raw const (*this).block_ids)
    }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> *const u32 {
        vector::<u32, allocator<u32>>::index(&raw const (*this).counts, 0)
    }
}

impl rt::Destroy for BasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicBlockProfilerData) { BasicBlockProfilerData::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfiler {
    pub data_list: ListBasicBlockProfilerData,
    pub data_list_mutex: Mutex,
}

impl BasicBlockProfiler {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ListBasicBlockProfilerData::construct(&raw mut (*this).data_list);
        Mutex::construct(&raw mut (*this).data_list_mutex);
    }

    #[inline]
    pub unsafe fn data_list(this: *mut Self) -> *const ListBasicBlockProfilerData { &raw const (*this).data_list }
}

rt::forward!(BasicBlockProfiler as Construct_2: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsCallGraph {
    pub builtin_call_map: UnorderedMapI32UnorderedMap,
    pub all_hash_matched: bool,
}

impl BuiltinsCallGraph {
    #[inline(always)]
    pub unsafe fn all_hash_matched(this: *const Self) -> bool { (*this).all_hash_matched }

    #[inline(always)]
    pub unsafe fn set_all_hash_matched(this: *mut Self, all_hash_matched: bool) {
        (*this).all_hash_matched = all_hash_matched;
    }
}

impl BasicBlockProfiler {
    pub unsafe fn get() -> *mut Self {
        if GET_OBJECT_GUARD.begin() {
            LeakyObject::<Self>::construct(GET_OBJECT.p());
            GET_OBJECT_GUARD.end();
        }
        LeakyObject::<Self>::get(GET_OBJECT.p())
    }
}

pub static GET_OBJECT: rt::Global<LeakyObject<BasicBlockProfiler>> = rt::Global::zeroed();

pub static GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BuiltinsCallGraph {
    pub unsafe fn get() -> *mut Self {
        if BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD.begin() {
            LeakyObject::<Self>::construct_2(BUILTINS_CALL_GRAPH_GET_OBJECT.p());
            BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD.end();
        }
        LeakyObject::<Self>::get(BUILTINS_CALL_GRAPH_GET_OBJECT.p())
    }
}

pub static BUILTINS_CALL_GRAPH_GET_OBJECT: rt::Global<LeakyObject<BuiltinsCallGraph>> = rt::Global::zeroed();

pub static BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BasicBlockProfilerData {
    pub unsafe fn construct(this: *mut Self, n_blocks: usize) {
        (*this).block_ids = vector::<i32, allocator<i32>>::with_n(n_blocks);
        (*this).counts = vector::<u32, allocator<u32>>::with_n_and_x(n_blocks, &0);
        (*this).branches = VectorI32PairI32::new();
        (*this).function_name = string::new();
        (*this).schedule = string::new();
        (*this).code = string::new();
        (*this).hash = 0;
    }

    pub unsafe fn set_code(this: *mut Self, os: *const ostringstream) {
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), os);
            string::assign_move(&raw mut (*this).code, t.live());
        }
    }

    pub unsafe fn set_function_name(this: *mut Self, mut name: UniquePtrArray_2<[i8; 0], *mut i8>) {
        let _name = rt::guard(&raw mut name);
        string::assign_str_2(&raw mut (*this).function_name, name.get());
    }

    pub unsafe fn set_schedule(this: *mut Self, os: *const ostringstream) {
        {
            rt::temp!(t, string);
            ostringstream::str(t.p(), os);
            string::assign_move(&raw mut (*this).schedule, t.live());
        }
    }

    pub unsafe fn set_block_id(this: *mut Self, offset: usize, id: i32) {
        *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).block_ids, offset) = id;
    }

    pub unsafe fn set_hash(this: *mut Self, hash: i32) { (*this).hash = hash; }

    pub unsafe fn reset_counts(this: *mut Self) {
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).counts, i) = 0;
            i += 1;
        }
    }

    pub unsafe fn add_branch(this: *mut Self, true_block_id: i32, false_block_id: i32) {
        VectorI32PairI32::emplace_back::<i32, i32, *mut i32, *mut i32>(
            &raw mut (*this).branches,
            true_block_id,
            false_block_id,
        );
    }
}

impl BasicBlockProfiler {
    pub unsafe fn new_data(this: *mut Self, n_blocks: usize) -> *mut BasicBlockProfilerData {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).data_list_mutex));
        rt::scoped!(unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>, data = make_unique_basic_block_profiler_data(n_blocks));
        let data_ptr = data.get();
        ListBasicBlockProfilerData::push_back(&raw mut (*this).data_list, &raw mut data);
        data_ptr
    }
}

pub unsafe fn copy_string_to_js_heap(source: *const string, isolate: *mut Isolate) -> DirectHandle<String> {
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        string::c_str(source),
        AllocationType::Old,
    ))
}

impl BasicBlockProfilerData {
    pub unsafe fn construct_with_js_heap_data(
        this: *mut Self,
        js_heap_data: DirectHandle<OnHeapBasicBlockProfilerData>,
        isolate: *mut Isolate,
    ) {
        (*this).block_ids = vector::<i32, allocator<i32>>::new();
        (*this).counts = vector::<u32, allocator<u32>>::new();
        (*this).branches = VectorI32PairI32::new();
        (*this).function_name = string::new();
        (*this).schedule = string::new();
        (*this).code = string::new();
        (*this).hash = 0;
        Self::copy_from_js_heap(this, js_heap_data.deref());
    }

    pub unsafe fn construct_from_on_heap_basic_block_profiler_data(
        this: *mut Self,
        js_heap_data: Tagged<OnHeapBasicBlockProfilerData>,
    ) {
        (*this).block_ids = vector::<i32, allocator<i32>>::new();
        (*this).counts = vector::<u32, allocator<u32>>::new();
        (*this).branches = VectorI32PairI32::new();
        (*this).function_name = string::new();
        (*this).schedule = string::new();
        (*this).code = string::new();
        (*this).hash = 0;
        Self::copy_from_js_heap(this, js_heap_data);
    }

    pub unsafe fn copy_from_js_heap(this: *mut Self, js_heap_data: Tagged<OnHeapBasicBlockProfilerData>) {
        {
            rt::temp!(t, string);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::name(js_heap_data.arrow()).arrow());
            string::assign_move(&raw mut (*this).function_name, t.live());
        }
        {
            rt::temp!(t, string);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::schedule(js_heap_data.arrow()).arrow());
            string::assign_move(&raw mut (*this).schedule, t.live());
        }
        {
            rt::temp!(t, string);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::code(js_heap_data.arrow()).arrow());
            string::assign_move(&raw mut (*this).code, t.live());
        }
        let counts = cast::<Tagged<ByteArray>, Tagged<FixedUInt32Array>, FixedUInt32Array, ByteArray>(
            OnHeapBasicBlockProfilerData::counts(js_heap_data.arrow()),
        );
        let counts_len =
            *SafeHeapObjectSize::value_move(&mut FixedUInt32Array::length::<FixedArrayBase>(counts.arrow()));
        for i in 0..counts_len {
            vector::<u32, allocator<u32>>::push_back_move(
                &raw mut (*this).counts,
                FixedUInt32Array::get(counts.arrow(), i),
            );
        }
        let block_ids = cast::<Tagged<ByteArray>, Tagged<FixedInt32Array>, FixedInt32Array, ByteArray>(
            OnHeapBasicBlockProfilerData::block_ids(js_heap_data.arrow()),
        );
        let blocks_ids_len =
            *SafeHeapObjectSize::value_move(&mut FixedInt32Array::length::<FixedArrayBase>(block_ids.arrow()));
        for i in 0..blocks_ids_len {
            vector::<i32, allocator<i32>>::push_back_move(
                &raw mut (*this).block_ids,
                FixedInt32Array::get(block_ids.arrow(), i),
            );
        }
        let branches = cast::<Tagged<ByteArray>, Tagged<PodArray<pair<i32, i32>>>, PodArray<pair<i32, i32>>, ByteArray>(
            OnHeapBasicBlockProfilerData::branches(js_heap_data.arrow()),
        );
        let branches_len =
            *SafeHeapObjectSize::value_move(&mut PodArrayBase::<pair<i32, i32>, ByteArray>::length::<FixedArrayBase>(
                branches.arrow() as *const PodArrayBase<pair<i32, i32>, ByteArray>,
            ));
        for i in 0..branches_len {
            VectorI32PairI32::push_back_move(
                &raw mut (*this).branches,
                PodArrayBase::<pair<i32, i32>, ByteArray>::get(
                    branches.arrow() as *mut PodArrayBase<pair<i32, i32>, ByteArray>,
                    i,
                ),
            );
        }
        check_eq_3!(
            vector::<i32, allocator<i32>>::size(&raw const (*this).block_ids),
            vector::<u32, allocator<u32>>::size(&raw const (*this).counts),
            c"block_ids_.size() == counts_.size()"
        );
        (*this).hash = OnHeapBasicBlockProfilerData::hash(js_heap_data.arrow()).value();
    }

    /// Copy the data from this object into an equivalent object stored on the JS
    /// heap, so that it can survive snapshotting and relocation. This must
    /// happen on the main thread during finalization of the compilation.
    pub unsafe fn copy_to_js_heap(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> DirectHandle<OnHeapBasicBlockProfilerData> {
        let blocks_count = Self::n_blocks(this) as u32;
        let block_ids = DirectHandle::<FixedInt32Array>::from_handle(FixedInt32Array::make(
            isolate,
            blocks_count,
            &mut AllocationType::Old,
        ));
        for i in 0..blocks_count {
            FixedInt32Array::set(
                block_ids.arrow().arrow().arrow(),
                i,
                *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).block_ids, i as usize),
            );
        }
        let counts = DirectHandle::<FixedUInt32Array>::from_handle(FixedUInt32Array::make(
            isolate,
            blocks_count,
            &mut AllocationType::Old,
        ));
        for i in 0..blocks_count {
            FixedUInt32Array::set(
                counts.arrow().arrow().arrow(),
                i,
                *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).counts, i as usize),
            );
        }
        let branches_size = VectorI32PairI32::size(&raw const (*this).branches) as u32;
        let branches = DirectHandle::<PodArray<pair<i32, i32>>>::from_handle(PodArray::<pair<i32, i32>>::make(
            isolate,
            branches_size,
            AllocationType::Old,
        ));
        for i in 0..branches_size {
            PodArrayBase::<pair<i32, i32>, ByteArray>::set(
                branches.arrow().arrow().arrow() as *mut PodArrayBase<pair<i32, i32>, ByteArray>,
                i,
                VectorI32PairI32::index_mut(&raw mut (*this).branches, i as usize),
            );
        }
        let name = copy_string_to_js_heap(&raw const (*this).function_name, isolate);
        let schedule = copy_string_to_js_heap(&raw const (*this).schedule, isolate);
        let code = copy_string_to_js_heap(&raw const (*this).code, isolate);
        DirectHandle::from_handle(Factory::new_on_heap_basic_block_profiler_data(
            Isolate::factory(isolate),
            block_ids,
            counts,
            branches,
            name,
            schedule,
            code,
            (*this).hash,
            AllocationType::Old,
        ))
    }
}

impl BasicBlockProfiler {
    pub unsafe fn reset_counts(this: *mut Self, isolate: *mut Isolate) {
        let mut begin = ListBasicBlockProfilerData::begin_mut(&raw mut (*this).data_list);
        let end = ListBasicBlockProfilerData::end_mut(&raw mut (*this).data_list);
        while ne::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>(begin, end) {
            let data =
                begin.deref() as *const unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>;
            BasicBlockProfilerData::reset_counts((*data).arrow());
            __list_iterator::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>::inc(
                &raw mut begin,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::with_object(
            Heap::basic_block_profiling_data(Isolate::heap_mut(isolate)),
            isolate,
        );
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        for i in 0..list_length {
            let counts =
                DirectHandle::<FixedUInt32Array>::with_object(
                    cast::<Tagged<ByteArray>, Tagged<FixedUInt32Array>, FixedUInt32Array, ByteArray>(
                        OnHeapBasicBlockProfilerData::counts(
                            cast::<
                                TaggedObject,
                                Tagged<OnHeapBasicBlockProfilerData>,
                                OnHeapBasicBlockProfilerData,
                                Object,
                            >(TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                                i,
                            ))
                            .arrow(),
                        ),
                    ),
                    isolate,
                );
            let counts_len = *SafeHeapObjectSize::value_move(&mut FixedUInt32Array::length::<FixedArrayBase>(
                counts.arrow().arrow().arrow(),
            ));
            for j in 0..counts_len {
                FixedUInt32Array::set(counts.arrow().arrow().arrow(), j, 0);
            }
        }
    }

    pub unsafe fn has_data(this: *mut Self, isolate: *mut Isolate) -> bool {
        !ListBasicBlockProfilerData::empty(&raw const (*this).data_list)
            || *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(
                Heap::basic_block_profiling_data(Isolate::heap_mut(isolate)).arrow(),
            )) > 0
    }

    pub unsafe fn print(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        print_i8(print_str(os, c"---- Start Profiling Data ----".as_ptr()), b'\n' as i8);
        let mut begin = ListBasicBlockProfilerData::begin_mut(&raw mut (*this).data_list);
        let end = ListBasicBlockProfilerData::end_mut(&raw mut (*this).data_list);
        while ne::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>(begin, end) {
            let data =
                begin.deref() as *const unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>;
            print_basic_block_profiler_data(os, (*data).deref());
            __list_iterator::<unique_ptr<BasicBlockProfilerData, default_delete<BasicBlockProfilerData>>>::inc(
                &raw mut begin,
            );
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::with_object(
            Heap::basic_block_profiling_data(Isolate::heap_mut(isolate)),
            isolate,
        );
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged::<Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData>(
                        cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                            TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                                i
                            )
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
                UnorderedSetString::insert_copy_2(&raw mut builtin_names, &raw const (*data).function_name).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
        print_i8(print_str(os, c"---- End Profiling Data ----".as_ptr()), b'\n' as i8);
    }

    pub unsafe fn log(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::with_object(
            Heap::basic_block_profiling_data(Isolate::heap_mut(isolate)),
            isolate,
        );
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged::<Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData>(
                        cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                            TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                                i
                            )
                        ),
                        isolate
                    ),
                    isolate
                )
            );
            BasicBlockProfilerData::log(data, isolate, os);
            // Ensure that all builtin names are unique; otherwise profile-guided
            // optimization might get confused.
            check!(
                UnorderedSetString::insert_copy_2(&raw mut builtin_names, &raw const (*data).function_name).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
    }

    pub unsafe fn get_builtins_block_count(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let list = Heap::basic_block_profiling_data(Isolate::heap_mut(isolate));
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow()));
        let mut total: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        list.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i,
                    ),
                );
            let counts = cast::<Tagged<ByteArray>, Tagged<FixedUInt32Array>, FixedUInt32Array, ByteArray>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
            );
            total = total.wrapping_add(*SafeHeapObjectSize::value_move(
                &mut FixedUInt32Array::length::<FixedArrayBase>(counts.arrow()),
            ));
        }
        total
    }

    pub unsafe fn for_each_executed_block_and_reset(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: FunctionRef<unsafe fn(usize, u32)>,
    ) {
        let list = Heap::basic_block_profiling_data(Isolate::heap_mut(isolate));
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow()));
        let mut block_index: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        list.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i,
                    ),
                );
            let counts = cast::<Tagged<ByteArray>, Tagged<FixedUInt32Array>, FixedUInt32Array, ByteArray>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
            );
            let counts_len =
                *SafeHeapObjectSize::value_move(&mut FixedUInt32Array::length::<FixedArrayBase>(counts.arrow()));
            let data =
                <PrimitiveArrayBase<ByteArray, u8>>::begin(counts.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>)
                    as *mut u32;
            let mut j: u32 = 0;
            while j < counts_len {
                if *data.offset(j as isize) > 0 {
                    callback.call_u32(block_index);
                    *data.offset(j as isize) = 0;
                }
                j += 1;
                block_index = block_index.wrapping_add(1);
            }
        }
    }

    pub unsafe fn get_coverage_bitmap(ret: *mut VectorBool, this: *mut Self, isolate: *mut Isolate) {
        let list = Heap::basic_block_profiling_data(Isolate::heap_mut(isolate));
        *ret = VectorBool::new();
        let _out = rt::guard(ret);
        let list_length = *SafeHeapObjectSize::value_move(&mut ArrayList::ulength(list.arrow()));
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBase::<ArrayList, Object, HeapObject>::get(
                        list.arrow() as *const TaggedArrayBase<ArrayList, Object, HeapObject>,
                        i,
                    ),
                );
            let counts = cast::<Tagged<ByteArray>, Tagged<FixedUInt32Array>, FixedUInt32Array, ByteArray>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
            );
            let counts_len =
                *SafeHeapObjectSize::value_move(&mut FixedUInt32Array::length::<FixedArrayBase>(counts.arrow()));
            let data =
                <PrimitiveArrayBase<ByteArray, u8>>::begin(counts.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>)
                    as *mut u32;
            for j in 0..counts_len {
                VectorBool::push_back(ret, &(*data.offset(j as isize) > 0));
            }
        }
        core::mem::forget(_out);
    }
}

impl BasicBlockProfilerData {
    pub unsafe fn log(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        let mut any_nonzero_counter = false;
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            if *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).counts, i) > 0 {
                any_nonzero_counter = true;
                print_i8(
                    ostream::shl_u32(
                        print_str(
                            ostream::shl_i32(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os, BLOCK_COUNTER_MARKER.p() as *const i8),
                                            LOG_NEXT.p() as *const i8,
                                        ),
                                        string::c_str(&raw const (*this).function_name),
                                    ),
                                    LOG_NEXT.p() as *const i8,
                                ),
                                *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).block_ids, i),
                            ),
                            LOG_NEXT.p() as *const i8,
                        ),
                        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).counts, i),
                    ),
                    b'\n' as i8,
                );
            }
            i += 1;
        }
        if any_nonzero_counter {
            let mut i: usize = 0;
            while i < VectorI32PairI32::size(&raw const (*this).branches) {
                print_i8(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_i32(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os, BLOCK_HINT_MARKER.p() as *const i8),
                                            LOG_NEXT.p() as *const i8,
                                        ),
                                        string::c_str(&raw const (*this).function_name),
                                    ),
                                    LOG_NEXT.p() as *const i8,
                                ),
                                (*VectorI32PairI32::index_mut(&raw mut (*this).branches, i)).first,
                            ),
                            LOG_NEXT.p() as *const i8,
                        ),
                        (*VectorI32PairI32::index_mut(&raw mut (*this).branches, i)).second,
                    ),
                    b'\n' as i8,
                );
                i += 1;
            }
            print_i8(
                ostream::shl_i32(
                    print_str(
                        print_str(
                            print_str(print_str(os, BUILTIN_HASH_MARKER.p() as *const i8), LOG_NEXT.p() as *const i8),
                            string::c_str(&raw const (*this).function_name),
                        ),
                        LOG_NEXT.p() as *const i8,
                    ),
                    (*this).hash,
                ),
                b'\n' as i8,
            );
        }
    }
}

pub static LOG_NEXT: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\t"));

pub unsafe fn print_basic_block_profiler_data(os: *mut ostream, d: *const BasicBlockProfilerData) -> *mut ostream {
    if all_of(
        vector::<u32, allocator<u32>>::cbegin(&raw const (*d).counts),
        vector::<u32, allocator<u32>>::cend(&raw const (*d).counts),
        |count: u32| count == 0,
    ) {
        // No data was collected for this function.
        return os;
    }
    let mut name: *const i8 = c"unknown function".as_ptr();
    if !string::empty(&raw const (*d).function_name) {
        name = string::c_str(&raw const (*d).function_name);
    }
    if !string::empty(&raw const (*d).schedule) {
        print_i8(
            print_str(
                ostream::shl_u32(
                    print_str(print_str(print_str(os, c"schedule for ".as_ptr()), name), c" (B0 entered ".as_ptr()),
                    *vector::<u32, allocator<u32>>::index(&raw const (*d).counts, 0),
                ),
                c" times)".as_ptr(),
            ),
            b'\n' as i8,
        );
        print_i8(print_str(os, string::c_str(&raw const (*d).schedule)), b'\n' as i8);
    }
    print_i8(print_str(print_str(print_str(os, c"block counts for ".as_ptr()), name), c":".as_ptr()), b'\n' as i8);
    rt::scoped!(VectorUsizePairU32, pairs = VectorUsizePairU32::new());
    VectorUsizePairU32::reserve(&raw mut pairs, BasicBlockProfilerData::n_blocks(d));
    let mut i: usize = 0;
    while i < BasicBlockProfilerData::n_blocks(d) {
        VectorUsizePairU32::push_back_move(
            &raw mut pairs,
            make_pair::<usize, u32>(i, *vector::<u32, allocator<u32>>::index(&raw const (*d).counts, i)),
        );
        i = i.wrapping_add(1);
    }
    sort_with_comp_usize(
        VectorUsizePairU32::begin_mut(&raw mut pairs),
        VectorUsizePairU32::end_mut(&raw mut pairs),
        |left: pair<usize, u32>, right: pair<usize, u32>| -> bool {
            if right.second == left.second {
                return left.first < right.first;
            }
            right.second < left.second
        },
    );
    for it in
        rt::values(VectorUsizePairU32::begin_mut(&raw mut pairs).__i, VectorUsizePairU32::end_mut(&raw mut pairs).__i)
    {
        if it.second == 0 {
            break;
        }
        print_i8(
            ostream::shl_u32(
                print_str(ostream::shl_usize(print_str(os, c"block B".as_ptr()), it.first), c" : ".as_ptr()),
                it.second,
            ),
            b'\n' as i8,
        );
    }
    print_i8(os, b'\n' as i8);
    if !string::empty(&raw const (*d).code) {
        print_i8(print_str(os, string::c_str(&raw const (*d).code)), b'\n' as i8);
    }
    os
}

impl BuiltinsCallGraph {
    pub unsafe fn construct(this: *mut Self) {
        (*this).builtin_call_map = UnorderedMapI32UnorderedMap::new();
        (*this).all_hash_matched = true;
    }
}

rt::forward!(BuiltinsCallGraph as Construct: construct(this: *mut Self) = Self::construct);

impl BuiltinsCallGraph {
    pub unsafe fn add_builtin_call(this: *mut Self, mut caller: Builtin, mut callee: Builtin, mut block_id: i32) {
        if UnorderedMapI32UnorderedMap::count_builtin(&raw const (*this).builtin_call_map, &raw const caller) == 0 {
            UnorderedMapI32UnorderedMap::emplace_unordered_map(
                &raw mut (*this).builtin_call_map,
                &raw mut caller,
                &mut rt::scoped(UnorderedMapBuiltin::new()).0,
            );
        }
        let callees = UnorderedMapI32UnorderedMap::at_mut_builtin(&raw mut (*this).builtin_call_map, &raw const caller);
        if UnorderedMapBuiltin::count(callees, &raw const block_id) == 0 {
            {
                rt::temp!(t, SetI32Allocator);
                SetI32Allocator::construct(t.p());
                UnorderedMapBuiltin::emplace::<
                    *mut i32,
                    *mut SetI32Allocator,
                    *mut i32,
                    SetI32Allocator,
                    *mut i32,
                    *mut SetI32Allocator,
                >(callees, &raw mut block_id, t.live());
            }
        }
        let block_callees = UnorderedMapBuiltin::at_mut(callees, &raw const block_id);
        if SetI32Allocator::count_builtin(block_callees, &raw const callee) == 0 {
            SetI32Allocator::emplace(block_callees, &raw mut callee);
        }
    }

    pub unsafe fn get_builtin_callees(this: *mut Self, builtin: Builtin) -> *const UnorderedMapBuiltin {
        if UnorderedMapI32UnorderedMap::count_builtin(&raw const (*this).builtin_call_map, &raw const builtin) == 0 {
            return std::ptr::null::<UnorderedMapBuiltin>();
        }
        UnorderedMapI32UnorderedMap::at_mut_builtin(&raw mut (*this).builtin_call_map, &raw const builtin)
    }
}
