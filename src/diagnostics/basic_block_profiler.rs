// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/basic-block-profiler.cc, src/diagnostics/basic-block-profiler.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::experimental::redline::core_::tunable;
use crate::lib::algorithm::{__unwrap_iter_impl, all_of_wrap_iter, sort_with_comp};
use crate::lib::iterator::WrapIterUsizePairPtr_3;
use crate::lib::list::{ListBasicBlockProfilerData, __list_iterator, ne};
use crate::lib::memory::{UniquePtrBasicBlockProfilerData, UniquePtrI8Array};
use crate::lib::ostream::{basic_ostream, print_i8, print_str};
use crate::lib::set::SetI32Allocator;
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{UnorderedMapBuiltin, UnorderedMapI32UnorderedMap};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::{VectorI32Allocator, VectorI32PairAllocatorI32, VectorU32Allocator, VectorUsizePairAllocatorU32};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, check_eq_3};
use crate::src::base::platform::mutex::{Construct, LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::{BLOCK_COUNTER_MARKER, BLOCK_HINT_MARKER, BUILTIN_HASH_MARKER};
use crate::src::common::globals::AllocationType;
use crate::src::copies::lib::memory::make_unique_basic_block_profiler_data;
use crate::src::copies::lib::vector::VectorBoolAllocator;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleByteArrayFixedInt32Array, DirectHandleByteArrayFixedUInt32Array, HandleScope,
    direct_handle_tagged,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBaseArrayList};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, PrimitiveArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::pod_array::{PodArrayBaseI32, PodArrayI32};
use crate::src::objects::shared_function_info::OnHeapBasicBlockProfilerData;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedFixedInt32Array, TaggedFixedUInt32Array, TaggedObject};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerData {
    /// These vectors are indexed by reverse post-order block number.
    pub block_ids: VectorI32Allocator,
    pub counts: VectorU32Allocator,
    pub branches: VectorI32PairAllocatorI32,
    pub function_name: basic_string<i8>,
    pub schedule: basic_string<i8>,
    pub code: basic_string<i8>,
    pub hash: i32,
}

impl BasicBlockProfilerData {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).code);
        <basic_string<i8>>::destroy(&raw mut (*this).schedule);
        <basic_string<i8>>::destroy(&raw mut (*this).function_name);
        VectorI32PairAllocatorI32::destroy(&raw mut (*this).branches);
        VectorU32Allocator::destroy(&raw mut (*this).counts);
        VectorI32Allocator::destroy(&raw mut (*this).block_ids);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for BasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BasicBlockProfilerData::destroy(this) }
}

impl BasicBlockProfilerData {
    #[inline]
    pub unsafe fn n_blocks(this: *const Self) -> usize { VectorI32Allocator::size(&raw const (*this).block_ids) }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> *const u32 {
        VectorU32Allocator::index_const(&raw const (*this).counts, 0)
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

impl Construct for BasicBlockProfiler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BasicBlockProfiler::construct(this) }
}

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
            LeakyObject::<Self>::construct_3(BUILTINS_CALL_GRAPH_GET_OBJECT.p());
            BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD.end();
        }
        LeakyObject::<Self>::get(BUILTINS_CALL_GRAPH_GET_OBJECT.p())
    }
}

pub static BUILTINS_CALL_GRAPH_GET_OBJECT: rt::Global<LeakyObject<BuiltinsCallGraph>> = rt::Global::zeroed();

pub static BUILTINS_CALL_GRAPH_GET_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BasicBlockProfilerData {
    pub unsafe fn construct(this: *mut Self, n_blocks: usize) {
        VectorI32Allocator::construct(&raw mut (*this).block_ids, n_blocks);
        VectorU32Allocator::construct_with_x(&raw mut (*this).counts, n_blocks, &0);
        (*this).branches = VectorI32PairAllocatorI32::new();
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
        <basic_string<i8>>::construct(&raw mut (*this).schedule);
        <basic_string<i8>>::construct(&raw mut (*this).code);
        (*this).hash = 0;
    }

    pub unsafe fn set_code(this: *mut Self, os: *const basic_ostringstream) {
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), os);
            <basic_string<i8>>::assign_move(&raw mut (*this).code, t.live());
        }
    }

    pub unsafe fn set_function_name(this: *mut Self, mut name: UniquePtrI8Array) {
        let _name = rt::guard(&raw mut name);
        <basic_string<i8>>::assign_str_2(&raw mut (*this).function_name, name.get());
    }

    pub unsafe fn set_schedule(this: *mut Self, os: *const basic_ostringstream) {
        {
            rt::temp!(t, basic_string<i8>);
            basic_ostringstream::str(t.p(), os);
            <basic_string<i8>>::assign_move(&raw mut (*this).schedule, t.live());
        }
    }

    pub unsafe fn set_block_id(this: *mut Self, offset: usize, id: i32) {
        *VectorI32Allocator::index(&raw mut (*this).block_ids, offset) = id;
    }

    pub unsafe fn set_hash(this: *mut Self, hash: i32) { (*this).hash = hash; }

    pub unsafe fn reset_counts(this: *mut Self) {
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            *VectorU32Allocator::index(&raw mut (*this).counts, i) = 0;
            i += 1;
        }
    }

    pub unsafe fn add_branch(this: *mut Self, true_block_id: i32, false_block_id: i32) {
        VectorI32PairAllocatorI32::emplace_back::<i32, i32, *mut i32, *mut i32>(
            &raw mut (*this).branches,
            true_block_id,
            false_block_id,
        );
    }
}

impl BasicBlockProfiler {
    pub unsafe fn new_data(this: *mut Self, n_blocks: usize) -> *mut BasicBlockProfilerData {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).data_list_mutex));
        rt::scoped!(UniquePtrBasicBlockProfilerData, data = make_unique_basic_block_profiler_data(n_blocks));
        let data_ptr = data.get();
        ListBasicBlockProfilerData::push_back_move(&raw mut (*this).data_list, &raw mut data);
        data_ptr
    }
}

pub unsafe fn copy_string_to_js_heap(source: *const basic_string<i8>, isolate: *mut Isolate) -> DirectHandle<String> {
    DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        <basic_string<i8>>::c_str(source),
        AllocationType::Old,
    ))
}

impl BasicBlockProfilerData {
    pub unsafe fn construct_with_js_heap_data(
        this: *mut Self,
        js_heap_data: DirectHandle<OnHeapBasicBlockProfilerData>,
        isolate: *mut Isolate,
    ) {
        (*this).block_ids = VectorI32Allocator::new();
        (*this).counts = VectorU32Allocator::new();
        (*this).branches = VectorI32PairAllocatorI32::new();
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
        <basic_string<i8>>::construct(&raw mut (*this).schedule);
        <basic_string<i8>>::construct(&raw mut (*this).code);
        (*this).hash = 0;
        Self::copy_from_js_heap(this, js_heap_data.deref());
    }

    pub unsafe fn construct_from_on_heap_basic_block_profiler_data(
        this: *mut Self,
        js_heap_data: Tagged<OnHeapBasicBlockProfilerData>,
    ) {
        (*this).block_ids = VectorI32Allocator::new();
        (*this).counts = VectorU32Allocator::new();
        (*this).branches = VectorI32PairAllocatorI32::new();
        <basic_string<i8>>::construct(&raw mut (*this).function_name);
        <basic_string<i8>>::construct(&raw mut (*this).schedule);
        <basic_string<i8>>::construct(&raw mut (*this).code);
        (*this).hash = 0;
        Self::copy_from_js_heap(this, js_heap_data);
    }

    pub unsafe fn copy_from_js_heap(this: *mut Self, js_heap_data: Tagged<OnHeapBasicBlockProfilerData>) {
        {
            rt::temp!(t, basic_string<i8>);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::name(js_heap_data.arrow()).arrow());
            <basic_string<i8>>::assign_move(&raw mut (*this).function_name, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::schedule(js_heap_data.arrow()).arrow());
            <basic_string<i8>>::assign_move(&raw mut (*this).schedule, t.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            String::to_std_string(t.p(), OnHeapBasicBlockProfilerData::code(js_heap_data.arrow()).arrow());
            <basic_string<i8>>::assign_move(&raw mut (*this).code, t.live());
        }
        let counts = cast::<Tagged<ByteArray>, TaggedFixedUInt32Array, FixedIntegerArrayBase<u32, ByteArray>, ByteArray>(
            OnHeapBasicBlockProfilerData::counts(js_heap_data.arrow()),
        );
        let counts_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedIntegerArrayBase::<u32, ByteArray>::length::<
                FixedArrayBase,
            >(counts.arrow()));
        for i in 0..counts_len {
            VectorU32Allocator::push_back_move_move(
                &raw mut (*this).counts,
                FixedIntegerArrayBase::<u32, ByteArray>::get(counts.arrow(), i),
            );
        }
        let block_ids =
            cast::<Tagged<ByteArray>, TaggedFixedInt32Array, FixedIntegerArrayBase<i32, ByteArray>, ByteArray>(
                OnHeapBasicBlockProfilerData::block_ids(js_heap_data.arrow()),
            );
        let blocks_ids_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedIntegerArrayBase::<i32, ByteArray>::length::<
                FixedArrayBase,
            >(block_ids.arrow()));
        for i in 0..blocks_ids_len {
            VectorI32Allocator::push_back_move_move(
                &raw mut (*this).block_ids,
                FixedIntegerArrayBase::<i32, ByteArray>::get(block_ids.arrow(), i),
            );
        }
        let branches = cast::<Tagged<ByteArray>, Tagged<PodArrayI32>, PodArrayI32, ByteArray>(
            OnHeapBasicBlockProfilerData::branches(js_heap_data.arrow()),
        );
        let branches_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut PodArrayBaseI32::length::<FixedArrayBase>(
                branches.arrow() as *const PodArrayBaseI32,
            ));
        for i in 0..branches_len {
            VectorI32PairAllocatorI32::push_back_move_move(
                &raw mut (*this).branches,
                PodArrayBaseI32::get(branches.arrow() as *mut PodArrayBaseI32, i),
            );
        }
        check_eq_3!(
            VectorI32Allocator::size(&raw const (*this).block_ids),
            VectorU32Allocator::size(&raw const (*this).counts),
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
        let block_ids = DirectHandleByteArrayFixedInt32Array::from_handle(
            FixedIntegerArrayBase::<i32, ByteArray>::make(isolate, blocks_count, &mut AllocationType::Old),
        );
        for i in 0..blocks_count {
            FixedIntegerArrayBase::<i32, ByteArray>::set(
                block_ids.arrow().arrow().arrow(),
                i,
                *VectorI32Allocator::index(&raw mut (*this).block_ids, i as usize),
            );
        }
        let counts = DirectHandleByteArrayFixedUInt32Array::from_handle(FixedIntegerArrayBase::<u32, ByteArray>::make(
            isolate,
            blocks_count,
            &mut AllocationType::Old,
        ));
        for i in 0..blocks_count {
            FixedIntegerArrayBase::<u32, ByteArray>::set(
                counts.arrow().arrow().arrow(),
                i,
                *VectorU32Allocator::index(&raw mut (*this).counts, i as usize),
            );
        }
        let branches_size = VectorI32PairAllocatorI32::size(&raw const (*this).branches) as u32;
        let branches =
            DirectHandle::<PodArrayI32>::from_handle(PodArrayI32::make(isolate, branches_size, AllocationType::Old));
        for i in 0..branches_size {
            PodArrayBaseI32::set(
                branches.arrow().arrow().arrow() as *mut PodArrayBaseI32,
                i,
                VectorI32PairAllocatorI32::index(&raw mut (*this).branches, i as usize),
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
        let mut begin = ListBasicBlockProfilerData::begin(&raw mut (*this).data_list);
        let end = ListBasicBlockProfilerData::end(&raw mut (*this).data_list);
        while ne::<UniquePtrBasicBlockProfilerData>(begin, end) {
            let data = begin.deref() as *const UniquePtrBasicBlockProfilerData;
            BasicBlockProfilerData::reset_counts((*data).arrow());
            __list_iterator::<UniquePtrBasicBlockProfilerData>::inc(&raw mut begin);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list =
            DirectHandle::<ArrayList>::with_object(Heap::basic_block_profiling_data(Isolate::heap(isolate)), isolate);
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        for i in 0..list_length {
            let counts =
                DirectHandleByteArrayFixedUInt32Array::with_object(
                    cast::<Tagged<ByteArray>, TaggedFixedUInt32Array, FixedIntegerArrayBase<u32, ByteArray>, ByteArray>(
                        OnHeapBasicBlockProfilerData::counts(
                            cast::<
                                TaggedObject,
                                Tagged<OnHeapBasicBlockProfilerData>,
                                OnHeapBasicBlockProfilerData,
                                Object,
                            >(TaggedArrayBaseArrayList::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
                                i,
                            ))
                            .arrow(),
                        ),
                    ),
                    isolate,
                );
            let counts_len = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedIntegerArrayBase::<
                u32,
                ByteArray,
            >::length::<FixedArrayBase>(
                counts.arrow().arrow().arrow()
            ));
            for j in 0..counts_len {
                FixedIntegerArrayBase::<u32, ByteArray>::set(counts.arrow().arrow().arrow(), j, 0);
            }
        }
    }

    pub unsafe fn has_data(this: *mut Self, isolate: *mut Isolate) -> bool {
        !ListBasicBlockProfilerData::empty(&raw const (*this).data_list)
            || *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(
                Heap::basic_block_profiling_data(Isolate::heap(isolate)).arrow(),
            )) > 0
    }

    pub unsafe fn print(this: *mut Self, isolate: *mut Isolate, os: *mut basic_ostream) {
        print_i8(print_str(os, c"---- Start Profiling Data ----".as_ptr()), b'\n' as i8);
        let mut begin = ListBasicBlockProfilerData::begin(&raw mut (*this).data_list);
        let end = ListBasicBlockProfilerData::end(&raw mut (*this).data_list);
        while ne::<UniquePtrBasicBlockProfilerData>(begin, end) {
            let data = begin.deref() as *const UniquePtrBasicBlockProfilerData;
            print_basic_block_profiler_data(os, (*data).deref());
            __list_iterator::<UniquePtrBasicBlockProfilerData>::inc(&raw mut begin);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list =
            DirectHandle::<ArrayList>::with_object(Heap::basic_block_profiling_data(Isolate::heap(isolate)), isolate);
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged::<Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData>(
                        cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                            TaggedArrayBaseArrayList::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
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
                UnorderedSetString::insert_x(&raw mut builtin_names, &raw const (*data).function_name).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
        print_i8(print_str(os, c"---- End Profiling Data ----".as_ptr()), b'\n' as i8);
    }

    pub unsafe fn log(this: *mut Self, isolate: *mut Isolate, os: *mut basic_ostream) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list =
            DirectHandle::<ArrayList>::with_object(Heap::basic_block_profiling_data(Isolate::heap(isolate)), isolate);
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow().arrow().arrow()));
        rt::scoped!(UnorderedSetString, builtin_names = UnorderedSetString::new());
        for i in 0..list_length {
            rt::object!(
                data = BasicBlockProfilerData::construct_with_js_heap_data(
                    direct_handle_tagged::<Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData>(
                        cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                            TaggedArrayBaseArrayList::get(
                                list.arrow().arrow().arrow() as *const TaggedArrayBaseArrayList,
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
                UnorderedSetString::insert_x(&raw mut builtin_names, &raw const (*data).function_name).second,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
    }

    pub unsafe fn get_builtins_block_count(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow()));
        let mut total: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBaseArrayList::get(list.arrow() as *const TaggedArrayBaseArrayList, i),
                );
            let counts =
                cast::<Tagged<ByteArray>, TaggedFixedUInt32Array, FixedIntegerArrayBase<u32, ByteArray>, ByteArray>(
                    OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
                );
            total = total.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedIntegerArrayBase::<
                u32,
                ByteArray,
            >::length::<FixedArrayBase>(
                counts.arrow()
            )));
        }
        total
    }

    pub unsafe fn for_each_executed_block_and_reset(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: FunctionRef<unsafe fn(usize, u32)>,
    ) {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow()));
        let mut block_index: u32 = 0;
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBaseArrayList::get(list.arrow() as *const TaggedArrayBaseArrayList, i),
                );
            let counts =
                cast::<Tagged<ByteArray>, TaggedFixedUInt32Array, FixedIntegerArrayBase<u32, ByteArray>, ByteArray>(
                    OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
                );
            let counts_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                    &mut FixedIntegerArrayBase::<u32, ByteArray>::length::<FixedArrayBase>(counts.arrow()),
                );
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

    pub unsafe fn get_coverage_bitmap(ret: *mut VectorBoolAllocator, this: *mut Self, isolate: *mut Isolate) {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        *ret = VectorBoolAllocator::new();
        let _out = rt::guard(ret);
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut ArrayList::ulength(list.arrow()));
        for i in 0..list_length {
            let profiler_data =
                cast::<TaggedObject, Tagged<OnHeapBasicBlockProfilerData>, OnHeapBasicBlockProfilerData, Object>(
                    TaggedArrayBaseArrayList::get(list.arrow() as *const TaggedArrayBaseArrayList, i),
                );
            let counts =
                cast::<Tagged<ByteArray>, TaggedFixedUInt32Array, FixedIntegerArrayBase<u32, ByteArray>, ByteArray>(
                    OnHeapBasicBlockProfilerData::counts(profiler_data.arrow()),
                );
            let counts_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::value_2(
                    &mut FixedIntegerArrayBase::<u32, ByteArray>::length::<FixedArrayBase>(counts.arrow()),
                );
            let data =
                <PrimitiveArrayBase<ByteArray, u8>>::begin(counts.arrow() as *mut PrimitiveArrayBase<ByteArray, u8>)
                    as *mut u32;
            for j in 0..counts_len {
                VectorBoolAllocator::push_back(ret, &(*data.offset(j as isize) > 0));
            }
        }
        core::mem::forget(_out);
    }
}

impl BasicBlockProfilerData {
    pub unsafe fn log(this: *mut Self, isolate: *mut Isolate, os: *mut basic_ostream) {
        let mut any_nonzero_counter = false;
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            if *VectorU32Allocator::index(&raw mut (*this).counts, i) > 0 {
                any_nonzero_counter = true;
                print_i8(
                    basic_ostream::shl_u32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os, BLOCK_COUNTER_MARKER.p() as *const i8),
                                            LOG_NEXT.p() as *const i8,
                                        ),
                                        <basic_string<i8>>::c_str(&raw const (*this).function_name),
                                    ),
                                    LOG_NEXT.p() as *const i8,
                                ),
                                *VectorI32Allocator::index(&raw mut (*this).block_ids, i),
                            ),
                            LOG_NEXT.p() as *const i8,
                        ),
                        *VectorU32Allocator::index(&raw mut (*this).counts, i),
                    ),
                    b'\n' as i8,
                );
            }
            i += 1;
        }
        if any_nonzero_counter {
            let mut i: usize = 0;
            while i < VectorI32PairAllocatorI32::size(&raw const (*this).branches) {
                print_i8(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(os, BLOCK_HINT_MARKER.p() as *const i8),
                                            LOG_NEXT.p() as *const i8,
                                        ),
                                        <basic_string<i8>>::c_str(&raw const (*this).function_name),
                                    ),
                                    LOG_NEXT.p() as *const i8,
                                ),
                                (*VectorI32PairAllocatorI32::index(&raw mut (*this).branches, i)).first,
                            ),
                            LOG_NEXT.p() as *const i8,
                        ),
                        (*VectorI32PairAllocatorI32::index(&raw mut (*this).branches, i)).second,
                    ),
                    b'\n' as i8,
                );
                i += 1;
            }
            print_i8(
                basic_ostream::shl_i32(
                    print_str(
                        print_str(
                            print_str(print_str(os, BUILTIN_HASH_MARKER.p() as *const i8), LOG_NEXT.p() as *const i8),
                            <basic_string<i8>>::c_str(&raw const (*this).function_name),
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

pub unsafe fn print_basic_block_profiler_data(
    os: *mut basic_ostream,
    d: *const BasicBlockProfilerData,
) -> *mut basic_ostream {
    if all_of_wrap_iter::<u32, PrintBasicBlockProfilerDataClosure_2>(
        VectorU32Allocator::cbegin(&raw const (*d).counts),
        VectorU32Allocator::cend(&raw const (*d).counts),
        PrintBasicBlockProfilerDataClosure_2 { _empty: 0 },
    ) {
        // No data was collected for this function.
        return os;
    }
    let mut name: *const i8 = c"unknown function".as_ptr();
    if !<basic_string<i8>>::empty(&raw const (*d).function_name) {
        name = <basic_string<i8>>::c_str(&raw const (*d).function_name);
    }
    if !<basic_string<i8>>::empty(&raw const (*d).schedule) {
        print_i8(
            print_str(
                basic_ostream::shl_u32(
                    print_str(print_str(print_str(os, c"schedule for ".as_ptr()), name), c" (B0 entered ".as_ptr()),
                    *VectorU32Allocator::index_const(&raw const (*d).counts, 0),
                ),
                c" times)".as_ptr(),
            ),
            b'\n' as i8,
        );
        print_i8(print_str(os, <basic_string<i8>>::c_str(&raw const (*d).schedule)), b'\n' as i8);
    }
    print_i8(print_str(print_str(print_str(os, c"block counts for ".as_ptr()), name), c":".as_ptr()), b'\n' as i8);
    rt::scoped!(VectorUsizePairAllocatorU32, pairs = VectorUsizePairAllocatorU32::new());
    VectorUsizePairAllocatorU32::reserve(&raw mut pairs, BasicBlockProfilerData::n_blocks(d));
    let mut i: usize = 0;
    while i < BasicBlockProfilerData::n_blocks(d) {
        VectorUsizePairAllocatorU32::push_back_move_move(
            &raw mut pairs,
            make_pair::<usize, u32>(i, *VectorU32Allocator::index_const(&raw const (*d).counts, i)),
        );
        i = i.wrapping_add(1);
    }
    sort_with_comp::<
        WrapIterUsizePairPtr_3,
        PrintBasicBlockProfilerDataClosure,
        *mut pair<usize, u32>,
        (),
        __unwrap_iter_impl<WrapIterUsizePairPtr_3>,
    >(
        VectorUsizePairAllocatorU32::begin(&raw mut pairs),
        VectorUsizePairAllocatorU32::end(&raw mut pairs),
        PrintBasicBlockProfilerDataClosure { _empty: 0 },
    );
    for it in rt::values(
        VectorUsizePairAllocatorU32::begin(&raw mut pairs).__i,
        VectorUsizePairAllocatorU32::end(&raw mut pairs).__i,
    ) {
        if it.second == 0 {
            break;
        }
        print_i8(
            basic_ostream::shl_u32(
                print_str(basic_ostream::shl_usize(print_str(os, c"block B".as_ptr()), it.first), c" : ".as_ptr()),
                it.second,
            ),
            b'\n' as i8,
        );
    }
    print_i8(os, b'\n' as i8);
    if !<basic_string<i8>>::empty(&raw const (*d).code) {
        print_i8(print_str(os, <basic_string<i8>>::c_str(&raw const (*d).code)), b'\n' as i8);
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintBasicBlockProfilerDataClosure_2 {
    pub _empty: u8,
}

impl PrintBasicBlockProfilerDataClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, count: u32) -> bool { count == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintBasicBlockProfilerDataClosure {
    pub _empty: u8,
}

impl PrintBasicBlockProfilerDataClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, left: pair<usize, u32>, right: pair<usize, u32>) -> bool {
        if right.second == left.second {
            return left.first < right.first;
        }
        right.second < left.second
    }
}

impl Call<u32, bool, 0, (), 0> for PrintBasicBlockProfilerDataClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, count: u32) -> bool { PrintBasicBlockProfilerDataClosure_2::call(this, count) }
}

impl tunable::Call<pair<usize, u32>, pair<usize, u32>, bool> for PrintBasicBlockProfilerDataClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, left: pair<usize, u32>, right: pair<usize, u32>) -> bool {
        PrintBasicBlockProfilerDataClosure::call(this, left, right)
    }
}

impl BuiltinsCallGraph {
    pub unsafe fn construct(this: *mut Self) {
        (*this).builtin_call_map = UnorderedMapI32UnorderedMap::new();
        (*this).all_hash_matched = true;
    }
}

impl json_parser::Construct for BuiltinsCallGraph {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BuiltinsCallGraph::construct(this) }
}

impl BuiltinsCallGraph {
    pub unsafe fn add_builtin_call(this: *mut Self, mut caller: Builtin, mut callee: Builtin, mut block_id: i32) {
        if UnorderedMapI32UnorderedMap::count_builtin(&raw const (*this).builtin_call_map, &raw const caller) == 0 {
            UnorderedMapI32UnorderedMap::emplace_builtin_unordered_map(
                &raw mut (*this).builtin_call_map,
                &raw mut caller,
                &mut rt::scoped(UnorderedMapBuiltin::new()).0,
            );
        }
        let callees = UnorderedMapI32UnorderedMap::at_builtin(&raw mut (*this).builtin_call_map, &raw const caller);
        if UnorderedMapBuiltin::count(callees, &raw const block_id) == 0 {
            {
                rt::temp!(t, SetI32Allocator);
                SetI32Allocator::construct(t.p());
                UnorderedMapBuiltin::emplace::<*mut i32, *mut SetI32Allocator, *mut i32, SetI32Allocator>(
                    callees,
                    &raw mut block_id,
                    t.live(),
                );
            }
        }
        let block_callees = UnorderedMapBuiltin::at(callees, &raw const block_id);
        if SetI32Allocator::count_builtin(block_callees, &raw const callee) == 0 {
            SetI32Allocator::emplace(block_callees, &raw mut callee);
        }
    }

    pub unsafe fn get_builtin_callees(this: *mut Self, builtin: Builtin) -> *const UnorderedMapBuiltin {
        if UnorderedMapI32UnorderedMap::count_builtin(&raw const (*this).builtin_call_map, &raw const builtin) == 0 {
            return std::ptr::null::<UnorderedMapBuiltin>();
        }
        UnorderedMapI32UnorderedMap::at_builtin(&raw mut (*this).builtin_call_map, &raw const builtin)
    }
}
