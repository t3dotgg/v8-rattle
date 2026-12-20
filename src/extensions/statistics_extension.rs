// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/statistics-extension.cc, src/extensions/statistics-extension.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_primitive::{Name, Number, String_, new_string_type};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::__Cr___atomic_base_65f19;
use crate::lib::__tuple::ignore::{__ignore_type, ignore_};
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{garbage_collection_reason, kAcquireLoad};
use crate::src::heap::base_space::{BaseSpace, BaseSpace_vtable};
use crate::src::heap::heap::{Heap, HeapObjectIterator, gc_flag};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::{Space, Space_vtable};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    Is_BytecodeArray_HeapObject, Is_Code_HeapObject, Is_TrustedByteArray_Object, TrustedCast_Tagged_HeapObject,
    internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb,
};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBase_TrustedByteArray_4388, TrustedByteArray};
use crate::src::objects::tagged::Tagged_Object;

pub static StatisticsExtension_kSource: rt::Const<*const i8> =
    rt::Const::new(c"native function getV8Statistics();".as_ptr());

impl StatisticsExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String_>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::New(
            isolate,
            Some(Self::GetCounters),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }
}

pub unsafe fn AddCounter(isolate: *mut Isolate, object: Local<Object>, counter: *mut StatsCounter, name: *const i8) {
    if StatsCounter::Enabled(counter) {
        let context = Isolate::GetCurrentContext(isolate);
        let key = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            name,
            new_string_type::kNormal,
            -1,
        ));
        let value = Number::New(
            isolate,
            <__Cr___atomic_base_65f19<i32>>::to_i32(&raw const (*StatsCounter::GetInternalPointer(counter)).base.base)
                as f64,
        );
        // Ignore failure due to throwing setters.
        __ignore_type::op_assign::<Maybe<bool>>(
            ignore_.p(),
            &Object::CreateDataProperty_Local_Name(
                Local::<Object>::op_arrow(&raw const object),
                context,
                Local::<Name>::new_T_373::<String_>(key),
                Local::<Value>::new_T_373::<Number>(value),
            ),
        );
    }
}

pub unsafe fn AddNumber(isolate: *mut Isolate, object: Local<Object>, value: f64, name: *const i8) {
    let context = Isolate::GetCurrentContext(isolate);
    let key =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, name, new_string_type::kNormal, -1));
    let val = Number::New(isolate, value);
    // Ignore failure due to throwing setters.
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::CreateDataProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const object),
            context,
            Local::<Name>::new_T_373::<String_>(key),
            Local::<Value>::new_T_373::<Number>(val),
        ),
    );
}

pub unsafe fn AddNumber64(isolate: *mut Isolate, object: Local<Object>, value: isize, name: *const i8) {
    let context = Isolate::GetCurrentContext(isolate);
    let key =
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, name, new_string_type::kNormal, -1));
    let val = Number::New(isolate, value as f64);
    // Ignore failure due to throwing setters.
    __ignore_type::op_assign::<Maybe<bool>>(
        ignore_.p(),
        &Object::CreateDataProperty_Local_Name(
            Local::<Object>::op_arrow(&raw const object),
            context,
            Local::<Name>::new_T_373::<String_>(key),
            Local::<Value>::new_T_373::<Number>(val),
        ),
    );
}

impl StatisticsExtension {
    pub unsafe fn GetCounters(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info) as *mut crate::src::execution::isolate::Isolate;
        let heap = crate::src::execution::isolate::Isolate::heap(isolate);
        if FunctionCallbackInfo::<Value>::Length(info) > 0 {
            // GC if first argument evaluates to true.
            if Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
                && Value::BooleanValue(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 0)),
                    FunctionCallbackInfo::<Value>::GetIsolate::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info),
                )
            {
                Heap::CollectAllGarbage(
                    heap,
                    <Flags<u8>>::base_new_T_a7beb(gc_flag::kNoFlags),
                    garbage_collection_reason::kCountersExtension,
                    kNoGCCallbackFlags,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
                );
            }
        }
        let counters = crate::src::execution::isolate::Isolate::counters(isolate);
        let result = Object::New(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        Heap::FreeMainThreadLinearAllocationAreas(heap);
        // clang-format off
        let counter_list: [StatisticsExtension_GetCounters_StatisticsCounter; 46] = [
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::global_handles(counters),
                name: c"global_handles".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::alive_after_last_gc(counters),
                name: c"alive_after_last_gc".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::compilation_cache_hits(counters),
                name: c"compilation_cache_hits".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::compilation_cache_misses(counters),
                name: c"compilation_cache_misses".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::compilation_cache_partial_hits(counters),
                name: c"compilation_cache_partial_hits".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::deopts(counters),
                name: c"deopts".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::utility_deopts(counters),
                name: c"utility_deopts".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::objs_since_last_young(counters),
                name: c"objs_since_last_young".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::objs_since_last_full(counters),
                name: c"objs_since_last_full".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_request(counters),
                name: c"gc_compactor_caused_by_request".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_promoted_data(counters),
                name: c"gc_compactor_caused_by_promoted_data".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_oldspace_exhaustion(counters),
                name: c"gc_compactor_caused_by_oldspace_exhaustion".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::enum_cache_hits(counters),
                name: c"enum_cache_hits".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::enum_cache_misses(counters),
                name: c"enum_cache_misses".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::maps_created(counters),
                name: c"maps_created".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_updates(counters),
                name: c"megamorphic_stub_cache_updates".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::regexp_entry_runtime(counters),
                name: c"regexp_entry_runtime".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::stack_interrupts(counters),
                name: c"stack_interrupts".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::new_space_bytes_available(counters),
                name: c"new_space_bytes_available".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::new_space_bytes_committed(counters),
                name: c"new_space_bytes_committed".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::new_space_bytes_used(counters),
                name: c"new_space_bytes_used".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::old_space_bytes_available(counters),
                name: c"old_space_bytes_available".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::old_space_bytes_committed(counters),
                name: c"old_space_bytes_committed".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::old_space_bytes_used(counters),
                name: c"old_space_bytes_used".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::code_space_bytes_available(counters),
                name: c"code_space_bytes_available".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::code_space_bytes_committed(counters),
                name: c"code_space_bytes_committed".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::code_space_bytes_used(counters),
                name: c"code_space_bytes_used".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::map_space_bytes_available(counters),
                name: c"map_space_bytes_available".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::map_space_bytes_committed(counters),
                name: c"map_space_bytes_committed".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::map_space_bytes_used(counters),
                name: c"map_space_bytes_used".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::lo_space_bytes_available(counters),
                name: c"lo_space_bytes_available".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::lo_space_bytes_committed(counters),
                name: c"lo_space_bytes_committed".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::lo_space_bytes_used(counters),
                name: c"lo_space_bytes_used".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::wasm_generated_code_size(counters),
                name: c"wasm_generated_code_size".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::wasm_reloc_size(counters),
                name: c"wasm_reloc_size".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::wasm_deopt_data_size(counters),
                name: c"wasm_deopt_data_size".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::wasm_lazily_compiled_functions(counters),
                name: c"wasm_lazily_compiled_functions".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::wasm_compiled_export_wrapper(counters),
                name: c"wasm_compiled_export_wrapper".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::write_barriers(counters),
                name: c"write_barriers".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::regexp_entry_native(counters),
                name: c"regexp_entry_native".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_probes(counters),
                name: c"megamorphic_stub_cache_probes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_misses(counters),
                name: c"megamorphic_stub_cache_misses".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::number_string_cache_smi_probes(counters),
                name: c"number_string_cache_smi_probes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::number_string_cache_smi_misses(counters),
                name: c"number_string_cache_smi_misses".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::number_string_cache_double_probes(counters),
                name: c"number_string_cache_double_probes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticsCounter {
                counter: Counters::number_string_cache_double_misses(counters),
                name: c"number_string_cache_double_misses".as_ptr(),
            },
        ]; // End counter_list array.
        // clang-format on

        let mut i: usize = 0;
        while i < rt::len(&raw const counter_list) {
            AddCounter(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                result,
                (*(&raw const counter_list as *const StatisticsExtension_GetCounters_StatisticsCounter).add(i)).counter,
                (*(&raw const counter_list as *const StatisticsExtension_GetCounters_StatisticsCounter).add(i)).name,
            );
            i = i.wrapping_add(1);
        }
        let mut new_space_size: usize = 0;
        let mut new_space_available: usize = 0;
        let mut new_space_committed_memory: usize = 0;
        if !Heap::new_space(heap).is_null() {
            let this_1 = Heap::new_space(heap) as *const BaseSpace;
            new_space_size = ((**(this_1 as *const *const BaseSpace_vtable)).Size)(this_1);
            let this_2 = Heap::new_space(heap) as *const Space;
            new_space_available = ((**(this_2 as *const *const Space_vtable)).Available)(this_2);
            let this_3 = Heap::new_space(heap) as *const BaseSpace;
            new_space_committed_memory = ((**(this_3 as *const *const BaseSpace_vtable)).CommittedMemory)(this_3);
        }
        let numbers: [StatisticsExtension_GetCounters_StatisticNumber; 22] = [
            StatisticsExtension_GetCounters_StatisticNumber {
                number: MemoryAllocator::Size(Heap::memory_allocator(heap)),
                name: c"total_committed_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: new_space_size,
                name: c"new_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: new_space_available,
                name: c"new_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: new_space_committed_memory,
                name: c"new_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_4 = Heap::old_space(heap) as *const PagedSpaceBase;
                    PagedSpaceBase::Size(this_4)
                },
                name: c"old_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_5 = Heap::old_space(heap) as *const PagedSpaceBase;
                    PagedSpaceBase::Available(this_5)
                },
                name: c"old_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_6 = Heap::old_space(heap) as *const BaseSpace;
                    BaseSpace::CommittedMemory(this_6)
                },
                name: c"old_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: PagedSpaceBase::Size(Heap::code_space(heap) as *const PagedSpaceBase),
                name: c"code_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: PagedSpaceBase::Available(Heap::code_space(heap) as *const PagedSpaceBase),
                name: c"code_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: BaseSpace::CommittedMemory(Heap::code_space(heap) as *const BaseSpace),
                name: c"code_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_7 = Heap::lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Size(this_7)
                },
                name: c"lo_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_8 = Heap::lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Available(this_8)
                },
                name: c"lo_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_9 = Heap::lo_space(heap) as *const BaseSpace;
                    BaseSpace::CommittedMemory(this_9)
                },
                name: c"lo_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_10 = Heap::code_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Size(this_10)
                },
                name: c"code_lo_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_11 = Heap::code_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Available(this_11)
                },
                name: c"code_lo_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_12 = Heap::code_lo_space(heap) as *const BaseSpace;
                    BaseSpace::CommittedMemory(this_12)
                },
                name: c"code_lo_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: PagedSpaceBase::Size(Heap::trusted_space(heap) as *const PagedSpaceBase),
                name: c"trusted_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: PagedSpaceBase::Available(Heap::trusted_space(heap) as *const PagedSpaceBase),
                name: c"trusted_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: BaseSpace::CommittedMemory(Heap::trusted_space(heap) as *const BaseSpace),
                name: c"trusted_space_commited_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_13 = Heap::trusted_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Size(this_13)
                },
                name: c"trusted_lo_space_live_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_14 = Heap::trusted_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::Available(this_14)
                },
                name: c"trusted_lo_space_available_bytes".as_ptr(),
            },
            StatisticsExtension_GetCounters_StatisticNumber {
                number: {
                    let this_15 = Heap::trusted_lo_space(heap) as *const BaseSpace;
                    BaseSpace::CommittedMemory(this_15)
                },
                name: c"trusted_lo_space_commited_bytes".as_ptr(),
            },
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const numbers) {
            AddNumber(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                result,
                (*(&raw const numbers as *const StatisticsExtension_GetCounters_StatisticNumber).add(i)).number as f64,
                (*(&raw const numbers as *const StatisticsExtension_GetCounters_StatisticNumber).add(i)).name,
            );
            i = i.wrapping_add(1);
        }
        AddNumber64(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            result,
            Heap::external_memory(heap) as isize,
            c"amount_of_external_allocated_memory".as_ptr(),
        );
        let mut reloc_info_total: i32 = 0;
        let mut source_position_table_total: i32 = 0;
        {
            rt::local!(iterator, HeapObjectIterator);
            HeapObjectIterator::ctor(
                iterator,
                crate::src::execution::isolate::Isolate::heap(FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info)
                    as *mut crate::src::execution::isolate::Isolate),
                HeapObjectIterator::kNoFiltering,
            );
            let _iterator = rt::guard(iterator);
            let mut obj = HeapObjectIterator::Next(iterator);
            while !obj.is_null() {
                'next: {
                    let mut maybe_source_positions = Tagged_Object::new();
                    if Is_Code_HeapObject(obj) {
                        rt::check!(
                            TrustedHeapLayout::InTrustedSpace(obj),
                            V8_Fatal,
                            c"TrustedHeapLayout::InTrustedSpace(obj)"
                        );
                        let code = TrustedCast_Tagged_HeapObject::<Code>(obj, SourceLocation::CurrentIfDebug());
                        reloc_info_total = reloc_info_total.wrapping_add(Code::relocation_size(code.op_arrow()));
                        if !Code::has_source_position_table(code.op_arrow()) {
                            break 'next;
                        }
                        Tagged_Object::op_assign(
                            &raw mut maybe_source_positions,
                            Code::source_position_table(code.op_arrow()).base.base,
                        );
                    } else if Is_BytecodeArray_HeapObject(obj) {
                        rt::check!(
                            TrustedHeapLayout::InTrustedSpace(obj),
                            V8_Fatal,
                            c"TrustedHeapLayout::InTrustedSpace(obj)"
                        );
                        let bytecode_array =
                            TrustedCast_Tagged_HeapObject::<BytecodeArray>(obj, SourceLocation::CurrentIfDebug());
                        maybe_source_positions =
                            BytecodeArray::raw_source_position_table(bytecode_array.op_arrow(), kAcquireLoad).base;
                    } else {
                        break 'next;
                    }
                    if !Is_TrustedByteArray_Object(maybe_source_positions) {
                        break 'next;
                    }
                    let source_positions = internal_TrustedCast_Tagged_Object_SourceLocation_390_e77cb::<
                        TrustedByteArray,
                    >(
                        maybe_source_positions, SourceLocation::CurrentIfDebug()
                    );
                    if *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::ulength(
                        source_positions.op_arrow() as *const TrustedFixedArrayBase,
                    )) == 0
                    {
                        break 'next;
                    }
                    source_position_table_total = source_position_table_total.wrapping_add(
                        PrimitiveArrayBase_TrustedByteArray_4388::internal_AllocatedSize_const_ccfa3(
                            source_positions.op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
                        ),
                    );
                }
                obj = HeapObjectIterator::Next(iterator);
            }
        }
        AddNumber(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            result,
            reloc_info_total as f64,
            c"reloc_info_total_size".as_ptr(),
        );
        AddNumber(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            result,
            source_position_table_total as f64,
            c"source_position_table_total_size".as_ptr(),
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            result,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension_GetCounters_StatisticsCounter {
    pub counter: *mut StatsCounter,
    pub name: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension_GetCounters_StatisticNumber {
    pub number: usize,
    pub name: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension_vtable {
    pub destroy: unsafe fn(*mut StatisticsExtension),
    pub delete: unsafe fn(*mut StatisticsExtension),
    pub GetNativeFunctionTemplate: unsafe fn(*mut StatisticsExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static StatisticsExtension_VTABLE: rt::Const<(rt::VTable<StatisticsExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatisticsExtension_vtable {
            destroy: StatisticsExtension::dtor,
            delete: |p0| unsafe {
                StatisticsExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
                StatisticsExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl StatisticsExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            c"v8/statistics".as_ptr(),
            *StatisticsExtension_kSource.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const StatisticsExtension_VTABLE.0.0.slots as *const rt::Table;
    }
}
