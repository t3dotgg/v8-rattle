// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/basic-block-profiler.cc, src/diagnostics/basic-block-profiler.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::sort::sort_2e5d;
use crate::lib::__memory::unique_ptr::{unique_ptr_BasicBlockProfilerData, unique_ptr_i8_array};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__vector::vector::{vector_BigO, vector_i32, vector_pair_i32_i32, vector_pair_usize_u32};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::list::{__Cr_op_ne_T_T_62e59, __list_iterator, list_d9b3};
use crate::lib::set::set_i32;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{unordered_map_Builtin_f708, unordered_map_i32_set_Builtin};
use crate::lib::unordered_set::unordered_set_string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::Builtin;
use crate::src::builtins::profile_data_reader::{kBlockCounterMarker, kBlockHintMarker, kBuiltinHashMarker};
use crate::src::common::globals::allocation_type;
use crate::src::copies::lib::__algorithm::all_of::all_of___wrap_iter_const_u32_ptr_Lambda;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_BasicBlockProfilerData_0;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_FixedInt32Array, DirectHandle_FixedUInt32Array, HandleScope,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_d1ea1, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::fixed_array::{ArrayList, TaggedArrayBase_ArrayList_Object_HeapObject};
use crate::src::objects::fixed_primitive_array::{ByteArray, FixedIntegerArrayBase, PrimitiveArrayBase};
use crate::src::objects::pod_array::{PodArrayBase_pair_i32_i32_ByteArray, PodArray_pair_i32_i32};
use crate::src::objects::shared_function_info::OnHeapBasicBlockProfilerData;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::internal_Tagged_c3d49;

pub static BasicBlockProfiler_Get_object: rt::Global<LeakyObject<BasicBlockProfiler, 32>> = rt::Global::zeroed();

pub static BasicBlockProfiler_Get_object_guard: rt::StaticGuard = rt::StaticGuard::new();

impl BasicBlockProfiler {
    pub unsafe fn Get() -> *mut Self {
        if BasicBlockProfiler_Get_object_guard.begin() {
            LeakyObject::<Self, 32>::base_ctor_233_a9f09(BasicBlockProfiler_Get_object.p());
            BasicBlockProfiler_Get_object_guard.end();
        }
        LeakyObject::<Self, 32>::base_get_79fc9(BasicBlockProfiler_Get_object.p())
    }
}

pub static BuiltinsCallGraph_Get_object: rt::Global<LeakyObject<BuiltinsCallGraph, 48>> = rt::Global::zeroed();

pub static BuiltinsCallGraph_Get_object_guard: rt::StaticGuard = rt::StaticGuard::new();

impl BuiltinsCallGraph {
    pub unsafe fn Get() -> *mut Self {
        if BuiltinsCallGraph_Get_object_guard.begin() {
            LeakyObject::<Self, 48>::base_ctor_233_59a36(BuiltinsCallGraph_Get_object.p());
            BuiltinsCallGraph_Get_object_guard.end();
        }
        LeakyObject::<Self, 48>::base_get_79fc9(BuiltinsCallGraph_Get_object.p())
    }
}

impl BasicBlockProfilerData {
    pub unsafe fn ctor(this: *mut Self, n_blocks: usize) {
        vector_i32::__Cr_ctor_usize_b679f(&raw mut (*this).block_ids_, n_blocks);
        vector_BigO::__Cr_ctor_usize_T_653eb(&raw mut (*this).counts_, n_blocks, &0);
        (*this).branches_ = vector_pair_i32_i32::new();
        <basic_string<i8>>::ctor(&raw mut (*this).function_name_);
        <basic_string<i8>>::ctor(&raw mut (*this).schedule_);
        <basic_string<i8>>::ctor(&raw mut (*this).code_);
        (*this).hash_ = 0;
    }

    pub unsafe fn SetCode(this: *mut Self, os: *const ostringstream) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ostringstream::str__const(t_1.p(), os);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).code_, t_1.live());
        }
    }

    pub unsafe fn SetFunctionName(this: *mut Self, mut name: unique_ptr_i8_array) {
        let _name = rt::guard(&raw mut name);
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*this).function_name_, name.get());
    }

    pub unsafe fn SetSchedule(this: *mut Self, os: *const ostringstream) {
        {
            rt::temp!(t_1, basic_string<i8>);
            ostringstream::str__const(t_1.p(), os);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).schedule_, t_1.live());
        }
    }

    pub unsafe fn SetBlockId(this: *mut Self, offset: usize, id: i32) {
        *vector_i32::op_index(&raw mut (*this).block_ids_, offset) = id;
    }

    pub unsafe fn SetHash(this: *mut Self, hash: i32) { (*this).hash_ = hash; }

    pub unsafe fn ResetCounts(this: *mut Self) {
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            *vector_BigO::op_index(&raw mut (*this).counts_, i) = 0;
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn AddBranch(this: *mut Self, true_block_id: i32, false_block_id: i32) {
        vector_pair_i32_i32::__Cr_emplace_back_T_T_1091_e37cb(
            &raw mut (*this).branches_,
            true_block_id,
            false_block_id,
        );
    }
}

impl BasicBlockProfiler {
    pub unsafe fn NewData(this: *mut Self, n_blocks: usize) -> *mut BasicBlockProfilerData {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).data_list_mutex_));
        let mut data = make_unique_BasicBlockProfilerData_0(n_blocks);
        let _data = rt::guard(&raw mut data);
        let data_ptr = data.get();
        list_d9b3::push_back_unique_ptr_BasicBlockProfilerData_ref(&raw mut (*this).data_list_, &raw mut data);
        data_ptr
    }
}

pub unsafe fn CopyStringToJSHeap(source: *const basic_string<i8>, isolate: *mut Isolate) -> DirectHandle<String_> {
    DirectHandle::<String_>::internal_new_T_674_f08ef(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            <basic_string<i8>>::__Cr_c_str_const_e0295(source),
            allocation_type::kOld,
        ),
    )
}

impl BasicBlockProfilerData {
    pub unsafe fn ctor_DirectHandle_OnHeapBasicBlockProfilerData(
        this: *mut Self,
        js_heap_data: DirectHandle<OnHeapBasicBlockProfilerData>,
        isolate: *mut Isolate,
    ) {
        (*this).block_ids_ = vector_i32::new();
        (*this).counts_ = vector_BigO::new();
        (*this).branches_ = vector_pair_i32_i32::new();
        <basic_string<i8>>::ctor(&raw mut (*this).function_name_);
        <basic_string<i8>>::ctor(&raw mut (*this).schedule_);
        <basic_string<i8>>::ctor(&raw mut (*this).code_);
        (*this).hash_ = 0;
        Self::CopyFromJSHeap(this, js_heap_data.internal_op_deref_const_6bcd5());
    }

    pub unsafe fn ctor_Tagged_OnHeapBasicBlockProfilerData(
        this: *mut Self,
        js_heap_data: internal_Tagged_c3d49<OnHeapBasicBlockProfilerData>,
    ) {
        (*this).block_ids_ = vector_i32::new();
        (*this).counts_ = vector_BigO::new();
        (*this).branches_ = vector_pair_i32_i32::new();
        <basic_string<i8>>::ctor(&raw mut (*this).function_name_);
        <basic_string<i8>>::ctor(&raw mut (*this).schedule_);
        <basic_string<i8>>::ctor(&raw mut (*this).code_);
        (*this).hash_ = 0;
        Self::CopyFromJSHeap(this, js_heap_data);
    }

    pub unsafe fn CopyFromJSHeap(this: *mut Self, js_heap_data: internal_Tagged_c3d49<OnHeapBasicBlockProfilerData>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            String_::ToStdString(t_1.p(), OnHeapBasicBlockProfilerData::name(js_heap_data.op_arrow()).op_arrow());
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).function_name_, t_1.live());
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            String_::ToStdString(t_2.p(), OnHeapBasicBlockProfilerData::schedule(js_heap_data.op_arrow()).op_arrow());
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).schedule_, t_2.live());
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            String_::ToStdString(t_3.p(), OnHeapBasicBlockProfilerData::code(js_heap_data.op_arrow()).op_arrow());
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).code_, t_3.live());
        }
        let counts = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<u32, ByteArray>>(
            OnHeapBasicBlockProfilerData::counts(js_heap_data.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let counts_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedIntegerArrayBase::<u32, ByteArray>::internal_length_const_2ac3f(counts.op_arrow()),
            );
        for i in 0..counts_len {
            vector_BigO::__Cr_push_back_T_780bf(
                &raw mut (*this).counts_,
                FixedIntegerArrayBase::<u32, ByteArray>::internal_get_u32_const_3915d(counts.op_arrow(), i),
            );
        }
        let block_ids = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<i32, ByteArray>>(
            OnHeapBasicBlockProfilerData::block_ids(js_heap_data.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let blocks_ids_len =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedIntegerArrayBase::<i32, ByteArray>::internal_length_const_2ac3f(block_ids.op_arrow()),
            );
        for i in 0..blocks_ids_len {
            vector_i32::__Cr_push_back_T_780bf(
                &raw mut (*this).block_ids_,
                FixedIntegerArrayBase::<i32, ByteArray>::internal_get_u32_const_3915d(block_ids.op_arrow(), i),
            );
        }
        let branches = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, PodArray_pair_i32_i32>(
            OnHeapBasicBlockProfilerData::branches(js_heap_data.op_arrow()),
            SourceLocation::CurrentIfDebug(),
        );
        let branches_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut PodArrayBase_pair_i32_i32_ByteArray::internal_length_const_e3235(
                branches.op_arrow() as *const PodArrayBase_pair_i32_i32_ByteArray
            ),
        );
        for i in 0..branches_len {
            vector_pair_i32_i32::__Cr_push_back_T_780bf(
                &raw mut (*this).branches_,
                PodArrayBase_pair_i32_i32_ByteArray::internal_get_u32_16a2c(
                    branches.op_arrow() as *mut PodArrayBase_pair_i32_i32_ByteArray,
                    i,
                ),
            );
        }
        let _cmp = CmpEQImpl_usize_usize(
            vector_i32::size(&raw const (*this).block_ids_),
            vector_BigO::size(&raw const (*this).counts_),
        );
        rt::check!(_cmp, V8_Fatal, c"block_ids_.size() == counts_.size()");
        (*this).hash_ = OnHeapBasicBlockProfilerData::hash(js_heap_data.op_arrow()).value();
    }

    /// Copy the data from this object into an equivalent object stored on the JS
    /// heap, so that it can survive snapshotting and relocation. This must
    /// happen on the main thread during finalization of the compilation.
    pub unsafe fn CopyToJSHeap(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<OnHeapBasicBlockProfilerData> {
        let blocks_count = Self::n_blocks(this) as u32;
        let block_ids = DirectHandle_FixedInt32Array::internal_new_T_674_f08ef(
            FixedIntegerArrayBase::<i32, ByteArray>::New(isolate, blocks_count, &mut allocation_type::kOld),
        );
        for i in 0..blocks_count {
            FixedIntegerArrayBase::<i32, ByteArray>::set(
                block_ids.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                *vector_i32::op_index(&raw mut (*this).block_ids_, i as usize),
            );
        }
        let counts = DirectHandle_FixedUInt32Array::internal_new_T_674_f08ef(
            FixedIntegerArrayBase::<u32, ByteArray>::New(isolate, blocks_count, &mut allocation_type::kOld),
        );
        for i in 0..blocks_count {
            FixedIntegerArrayBase::<u32, ByteArray>::set(
                counts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                i,
                *vector_BigO::op_index(&raw mut (*this).counts_, i as usize),
            );
        }
        let branches_size = vector_pair_i32_i32::size(&raw const (*this).branches_) as u32;
        let branches = DirectHandle::<PodArray_pair_i32_i32>::internal_new_T_674_f08ef(PodArray_pair_i32_i32::New(
            isolate,
            branches_size,
            allocation_type::kOld,
        ));
        for i in 0..branches_size {
            PodArrayBase_pair_i32_i32_ByteArray::internal_set_u32_T_1f921(
                branches.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                    as *mut PodArrayBase_pair_i32_i32_ByteArray,
                i,
                vector_pair_i32_i32::op_index(&raw mut (*this).branches_, i as usize),
            );
        }
        let name = CopyStringToJSHeap(&raw const (*this).function_name_, isolate);
        let schedule = CopyStringToJSHeap(&raw const (*this).schedule_, isolate);
        let code = CopyStringToJSHeap(&raw const (*this).code_, isolate);
        DirectHandle::<OnHeapBasicBlockProfilerData>::internal_new_T_674_f08ef(
            Factory::NewOnHeapBasicBlockProfilerData(
                Isolate::factory(isolate),
                block_ids,
                counts,
                branches,
                name,
                schedule,
                code,
                (*this).hash_,
                allocation_type::kOld,
            ),
        )
    }
}

impl BasicBlockProfiler {
    pub unsafe fn ResetCounts(this: *mut Self, isolate: *mut Isolate) {
        let mut begin_1 = list_d9b3::begin(&raw mut (*this).data_list_);
        let end_1 = list_d9b3::end(&raw mut (*this).data_list_);
        while __Cr_op_ne_T_T_62e59::<unique_ptr_BasicBlockProfilerData>(begin_1, end_1) {
            let data = begin_1.op_deref() as *const unique_ptr_BasicBlockProfilerData;
            BasicBlockProfilerData::ResetCounts((*data).op_arrow());
            __list_iterator::<unique_ptr_BasicBlockProfilerData>::op_inc(&raw mut begin_1);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            Heap::basic_block_profiling_data(Isolate::heap(isolate)),
            isolate,
        );
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        for i in 0..list_length {
            let counts = DirectHandle_FixedUInt32Array::internal_new_T_Isolate_ptr_439a9(
                internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<u32, ByteArray>>(
                    OnHeapBasicBlockProfilerData::counts(
                        internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                            TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                                list.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                    as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                                i,
                            ),
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
            let counts_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedIntegerArrayBase::<
                u32,
                ByteArray,
            >::internal_length_const_2ac3f(
                counts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            ));
            for j in 0..counts_len {
                FixedIntegerArrayBase::<u32, ByteArray>::set(
                    counts.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    j,
                    0,
                );
            }
        }
    }

    pub unsafe fn HasData(this: *mut Self, isolate: *mut Isolate) -> bool {
        !list_d9b3::empty(&raw const (*this).data_list_)
            || *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
                Heap::basic_block_profiling_data(Isolate::heap(isolate)).op_arrow(),
            )) > 0
    }

    pub unsafe fn Print(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(os, c"---- Start Profiling Data ----".as_ptr()),
            b'\n' as i8,
        );
        let mut begin_1 = list_d9b3::begin(&raw mut (*this).data_list_);
        let end_1 = list_d9b3::end(&raw mut (*this).data_list_);
        while __Cr_op_ne_T_T_62e59::<unique_ptr_BasicBlockProfilerData>(begin_1, end_1) {
            let data = begin_1.op_deref() as *const unique_ptr_BasicBlockProfilerData;
            op_shl(os, (*data).op_deref());
            __list_iterator::<unique_ptr_BasicBlockProfilerData>::op_inc(&raw mut begin_1);
        }
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            Heap::basic_block_profiling_data(Isolate::heap(isolate)),
            isolate,
        );
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let mut builtin_names = unordered_set_string::new();
        let _builtin_names = rt::guard(&raw mut builtin_names);
        for i in 0..list_length {
            rt::local!(data, BasicBlockProfilerData);
            BasicBlockProfilerData::ctor_DirectHandle_OnHeapBasicBlockProfilerData(
                data,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<OnHeapBasicBlockProfilerData>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                        TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                            list.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
                isolate,
            );
            let _data = rt::guard(data);
            op_shl(os, data);
            // Ensure that all builtin names are unique; otherwise profile-guided
            // optimization might get confused.
            rt::check!(
                unordered_set_string::__Cr_insert_string_ref_26f79(
                    &raw mut builtin_names,
                    &raw const (*data).function_name_
                )
                .second,
                V8_Fatal,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
        op_shl_char_traits_i8(op_shl_char_traits_i8_i8_ptr(os, c"---- End Profiling Data ----".as_ptr()), b'\n' as i8);
    }

    pub unsafe fn Log(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        let _scope = rt::scoped(HandleScope::new(isolate));
        let list = DirectHandle::<ArrayList>::internal_new_T_Isolate_ptr_439a9(
            Heap::basic_block_profiling_data(Isolate::heap(isolate)),
            isolate,
        );
        let list_length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(
            list.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
        ));
        let mut builtin_names = unordered_set_string::new();
        let _builtin_names = rt::guard(&raw mut builtin_names);
        for i in 0..list_length {
            rt::local!(data, BasicBlockProfilerData);
            BasicBlockProfilerData::ctor_DirectHandle_OnHeapBasicBlockProfilerData(
                data,
                internal_direct_handle_T_Isolate_ptr_140_6c2a3::<OnHeapBasicBlockProfilerData>(
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                        TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                            list.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                                as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                            i,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                ),
                isolate,
            );
            let _data = rt::guard(data);
            BasicBlockProfilerData::Log(data, isolate, os);
            // Ensure that all builtin names are unique; otherwise profile-guided
            // optimization might get confused.
            rt::check!(
                unordered_set_string::__Cr_insert_string_ref_26f79(
                    &raw mut builtin_names,
                    &raw const (*data).function_name_
                )
                .second,
                V8_Fatal,
                c"builtin_names.insert(data.function_name_).second"
            );
        }
    }

    pub unsafe fn GetBuiltinsBlockCount(this: *mut Self, isolate: *mut Isolate) -> u32 {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(list.op_arrow()));
        let mut total: u32 = 0;
        for i in 0..list_length {
            let profiler_data = internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    list.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let counts = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<u32, ByteArray>>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            total = total.wrapping_add(*StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                &mut FixedIntegerArrayBase::<u32, ByteArray>::internal_length_const_2ac3f(counts.op_arrow()),
            ));
        }
        total
    }

    pub unsafe fn ForEachExecutedBlockAndReset(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: FunctionRef<unsafe fn(usize, u32)>,
    ) {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(list.op_arrow()));
        let mut block_index: u32 = 0;
        for i in 0..list_length {
            let profiler_data = internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    list.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let counts = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<u32, ByteArray>>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let counts_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedIntegerArrayBase::<u32, ByteArray>::internal_length_const_2ac3f(counts.op_arrow()),
                );
            let data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
                counts.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut u32;
            let mut j: u32 = 0;
            while j < counts_len {
                if *data.offset(j as isize) > 0 {
                    callback.call_u32(block_index);
                    *data.offset(j as isize) = 0;
                }
                j = j.wrapping_add(1);
                block_index = block_index.wrapping_add(1);
            }
        }
    }

    pub unsafe fn GetCoverageBitmap(ret: *mut vector_bool, this: *mut Self, isolate: *mut Isolate) {
        let list = Heap::basic_block_profiling_data(Isolate::heap(isolate));
        *ret = vector_bool::new();
        let _out = rt::guard(ret);
        let list_length =
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut ArrayList::ulength(list.op_arrow()));
        for i in 0..list_length {
            let profiler_data = internal_Cast_Tagged_Object_SourceLocation_520_19179::<OnHeapBasicBlockProfilerData>(
                TaggedArrayBase_ArrayList_Object_HeapObject::internal_get_u32_const_0ad11(
                    list.op_arrow() as *const TaggedArrayBase_ArrayList_Object_HeapObject,
                    i,
                ),
                SourceLocation::CurrentIfDebug(),
            );
            let counts = internal_Cast_T_SourceLocation_520_d1ea1::<ByteArray, FixedIntegerArrayBase<u32, ByteArray>>(
                OnHeapBasicBlockProfilerData::counts(profiler_data.op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let counts_len =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut FixedIntegerArrayBase::<u32, ByteArray>::internal_length_const_2ac3f(counts.op_arrow()),
                );
            let data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
                counts.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
            ) as *mut u32;
            for j in 0..counts_len {
                vector_bool::push_back(ret, &(*data.offset(j as isize) > 0));
            }
        }
        core::mem::forget(_out);
    }
}

impl BasicBlockProfilerData {
    pub unsafe fn Log(this: *mut Self, isolate: *mut Isolate, os: *mut ostream) {
        let mut any_nonzero_counter = false;
        let mut i: usize = 0;
        while i < Self::n_blocks(this) {
            if *vector_BigO::op_index(&raw mut (*this).counts_, i) > 0 {
                any_nonzero_counter = true;
                op_shl_char_traits_i8(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(os, kBlockCounterMarker.p() as *const i8),
                                            BasicBlockProfilerData_Log_kNext.p() as *const i8,
                                        ),
                                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).function_name_),
                                    ),
                                    BasicBlockProfilerData_Log_kNext.p() as *const i8,
                                ),
                                *vector_i32::op_index(&raw mut (*this).block_ids_, i),
                            ),
                            BasicBlockProfilerData_Log_kNext.p() as *const i8,
                        ),
                        *vector_BigO::op_index(&raw mut (*this).counts_, i),
                    ),
                    b'\n' as i8,
                );
            }
            i = i.wrapping_add(1);
        }
        if any_nonzero_counter {
            let mut i: usize = 0;
            while i < vector_pair_i32_i32::size(&raw const (*this).branches_) {
                op_shl_char_traits_i8(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(os, kBlockHintMarker.p() as *const i8),
                                            BasicBlockProfilerData_Log_kNext.p() as *const i8,
                                        ),
                                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).function_name_),
                                    ),
                                    BasicBlockProfilerData_Log_kNext.p() as *const i8,
                                ),
                                (*vector_pair_i32_i32::op_index(&raw mut (*this).branches_, i)).first,
                            ),
                            BasicBlockProfilerData_Log_kNext.p() as *const i8,
                        ),
                        (*vector_pair_i32_i32::op_index(&raw mut (*this).branches_, i)).second,
                    ),
                    b'\n' as i8,
                );
                i = i.wrapping_add(1);
            }
            op_shl_char_traits_i8(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(os, kBuiltinHashMarker.p() as *const i8),
                                BasicBlockProfilerData_Log_kNext.p() as *const i8,
                            ),
                            <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).function_name_),
                        ),
                        BasicBlockProfilerData_Log_kNext.p() as *const i8,
                    ),
                    (*this).hash_,
                ),
                b'\n' as i8,
            );
        }
    }
}

pub static BasicBlockProfilerData_Log_kNext: rt::Const<[i8; 2]> = rt::Const::new(rt::chars(b"\t"));

pub unsafe fn op_shl(os: *mut ostream, d: *const BasicBlockProfilerData) -> *mut ostream {
    if all_of___wrap_iter_const_u32_ptr_Lambda(
        vector_BigO::cbegin(&raw const (*d).counts_),
        vector_BigO::cend(&raw const (*d).counts_),
        op_shl_Lambda_286 { _empty: 0 },
    ) {
        // No data was collected for this function.
        return os;
    }
    let mut name: *const i8 = c"unknown function".as_ptr();
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*d).function_name_) {
        name = <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*d).function_name_);
    }
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*d).schedule_) {
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"schedule for ".as_ptr()), name),
                        c" (B0 entered ".as_ptr(),
                    ),
                    *vector_BigO::op_index_const(&raw const (*d).counts_, 0),
                ),
                c" times)".as_ptr(),
            ),
            b'\n' as i8,
        );
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(os, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*d).schedule_)),
            b'\n' as i8,
        );
    }
    op_shl_char_traits_i8(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"block counts for ".as_ptr()), name),
            c":".as_ptr(),
        ),
        b'\n' as i8,
    );
    let mut pairs = vector_pair_usize_u32::new();
    let _pairs = rt::guard(&raw mut pairs);
    vector_pair_usize_u32::__Cr_reserve_usize_4df19(&raw mut pairs, BasicBlockProfilerData::n_blocks(d));
    let mut i: usize = 0;
    while i < BasicBlockProfilerData::n_blocks(d) {
        vector_pair_usize_u32::__Cr_push_back_T_780bf(
            &raw mut pairs,
            __Cr_make_pair_T_T_525_9be21::<usize, u32>(i, *vector_BigO::op_index_const(&raw const (*d).counts_, i)),
        );
        i = i.wrapping_add(1);
    }
    sort_2e5d(
        vector_pair_usize_u32::begin(&raw mut pairs),
        vector_pair_usize_u32::end(&raw mut pairs),
        op_shl_Lambda_307 { _empty: 0 },
    );
    for it in
        rt::values(vector_pair_usize_u32::begin(&raw mut pairs).__i_, vector_pair_usize_u32::end(&raw mut pairs).__i_)
    {
        if it.second == 0 {
            break;
        }
        op_shl_char_traits_i8(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"block B".as_ptr()), it.first),
                    c" : ".as_ptr(),
                ),
                it.second,
            ),
            b'\n' as i8,
        );
    }
    op_shl_char_traits_i8(os, b'\n' as i8);
    if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*d).code_) {
        op_shl_char_traits_i8(
            op_shl_char_traits_i8_i8_ptr(os, <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*d).code_)),
            b'\n' as i8,
        );
    }
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda_286 {
    pub _empty: u8,
}

impl op_shl_Lambda_286 {
    #[inline]
    pub unsafe fn call(this: *const Self, count: u32) -> bool { count == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda_307 {
    pub _empty: u8,
}

impl op_shl_Lambda_307 {
    #[inline]
    pub unsafe fn call(this: *const Self, left: pair<usize, u32>, right: pair<usize, u32>) -> bool {
        if right.second == left.second {
            return left.first < right.first;
        }
        right.second < left.second
    }
}

impl BuiltinsCallGraph {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).builtin_call_map_ = unordered_map_Builtin_f708::new();
        (*this).all_hash_matched_ = true;
    }

    pub unsafe fn AddBuiltinCall(this: *mut Self, mut caller: Builtin, mut callee: Builtin, mut block_id: i32) {
        if unordered_map_Builtin_f708::__Cr_count_Builtin_ref_const_80583(
            &raw const (*this).builtin_call_map_,
            &raw const caller,
        ) == 0
        {
            unordered_map_Builtin_f708::emplace_Builtin_ref(
                &raw mut (*this).builtin_call_map_,
                &raw mut caller,
                &mut rt::scoped(unordered_map_i32_set_Builtin::new()).0,
            );
        }
        let callees = unordered_map_Builtin_f708::__Cr_at_Builtin_ref_ad42f(
            &raw mut (*this).builtin_call_map_,
            &raw const caller,
        );
        if unordered_map_i32_set_Builtin::count(callees, &raw const block_id) == 0 {
            {
                rt::temp!(t_1, set_i32);
                set_i32::ctor(t_1.p());
                unordered_map_i32_set_Builtin::emplace_i32_ref_set_Builtin(callees, &raw mut block_id, t_1.live());
            }
        }
        let block_callees = unordered_map_i32_set_Builtin::at(callees, &raw const block_id);
        if set_i32::count_Builtin_ref(block_callees, &raw const callee) == 0 {
            set_i32::emplace_Builtin_ref(block_callees, &raw mut callee);
        }
    }

    pub unsafe fn GetBuiltinCallees(this: *mut Self, builtin: Builtin) -> *const unordered_map_i32_set_Builtin {
        if unordered_map_Builtin_f708::__Cr_count_Builtin_ref_const_80583(
            &raw const (*this).builtin_call_map_,
            &raw const builtin,
        ) == 0
        {
            return std::ptr::null::<unordered_map_i32_set_Builtin>();
        }
        unordered_map_Builtin_f708::__Cr_at_Builtin_ref_ad42f(&raw mut (*this).builtin_call_map_, &raw const builtin)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfilerData {
    /// These vectors are indexed by reverse post-order block number.
    pub block_ids_: vector_i32,
    pub counts_: vector_BigO,
    pub branches_: vector_pair_i32_i32,
    pub function_name_: basic_string<i8>,
    pub schedule_: basic_string<i8>,
    pub code_: basic_string<i8>,
    pub hash_: i32,
}

impl rt::Destroy for BasicBlockProfilerData {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicBlockProfilerData) { BasicBlockProfilerData::dtor(this) }
}

impl BasicBlockProfilerData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).code_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).schedule_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).function_name_);
        vector_pair_i32_i32::__Cr_dtor_6810b(&raw mut (*this).branches_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).counts_);
        vector_i32::__Cr_dtor_6810b(&raw mut (*this).block_ids_);
    }

    #[inline]
    pub unsafe fn n_blocks(this: *const Self) -> usize { vector_i32::size(&raw const (*this).block_ids_) }

    #[inline]
    pub unsafe fn counts(this: *const Self) -> *const u32 { vector_BigO::op_index_const(&raw const (*this).counts_, 0) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockProfiler {
    pub data_list_: list_d9b3,
    pub data_list_mutex_: Mutex,
}

impl BasicBlockProfiler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        list_d9b3::ctor(&raw mut (*this).data_list_);
        Mutex::ctor(&raw mut (*this).data_list_mutex_);
    }

    #[inline]
    pub unsafe fn data_list(this: *mut Self) -> *const list_d9b3 { &raw const (*this).data_list_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinsCallGraph {
    pub builtin_call_map_: unordered_map_Builtin_f708,
    pub all_hash_matched_: bool,
}

impl BuiltinsCallGraph {
    #[inline(always)]
    pub unsafe fn all_hash_matched(this: *const Self) -> bool { (*this).all_hash_matched_ }

    #[inline(always)]
    pub unsafe fn set_all_hash_matched(this: *mut Self, all_hash_matched: bool) {
        (*this).all_hash_matched_ = all_hash_matched;
    }
}
