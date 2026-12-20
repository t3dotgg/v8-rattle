// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/statistics-extension.cc, src/extensions/statistics-extension.h

use crate::experimental::redline::base::json_parser::Construct;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{Name, NewStringType, Number, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::atomic::AtomicBaseI32;
use crate::lib::tuple::{IGNORE_STATIC, __ignore_type};
use crate::opaque::{HeapObjectSizeTag, PerformHeapLimitCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{ACQUIRE_LOAD, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::heap::base_space::{BaseSpace, BaseSpaceVtable};
use crate::src::heap::heap::{GCFlag, Heap, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::heap::large_spaces::LargeObjectSpace;
use crate::src::heap::memory_allocator::MemoryAllocator;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::{Space, SpaceVtable};
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::objects;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::{PrimitiveArrayBaseTrustedByteArray, TrustedByteArray};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsCode, CastTraitsTrustedByteArray};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::src::sandbox::check::sbxcheck;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension {
    pub base: Extension,
}

impl StatisticsExtension {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            c"v8/statistics".as_ptr(),
            *STATISTICS_EXTENSION_SOURCE.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const STATISTICS_EXTENSION_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtensionVtable {
    pub destroy: unsafe fn(*mut StatisticsExtension),
    pub delete: unsafe fn(*mut StatisticsExtension),
    pub get_native_function_template:
        unsafe fn(*mut StatisticsExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static STATISTICS_EXTENSION_VTABLE: rt::Const<(rt::VTable<StatisticsExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StatisticsExtensionVtable {
            destroy: StatisticsExtension::destroy,
            delete: |p0| unsafe {
                StatisticsExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                StatisticsExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl Construct for StatisticsExtension {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StatisticsExtension::construct(this) }
}

pub static STATISTICS_EXTENSION_SOURCE: rt::Const<*const i8> =
    rt::Const::new(c"native function getV8Statistics();".as_ptr());

impl StatisticsExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        FunctionTemplate::make(
            isolate,
            Some(Self::get_counters),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        )
    }
}

pub unsafe fn add_counter(isolate: *mut Isolate, object: Local<Object>, counter: *mut StatsCounter, name: *const i8) {
    if StatsCounter::enabled(counter) {
        let context = Isolate::get_current_context(isolate);
        let key = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            name,
            NewStringType::Normal,
            -1,
        ));
        let value = Number::make_f64(
            isolate,
            AtomicBaseI32::to_i32(&raw const (*StatsCounter::get_internal_pointer(counter)).base.base) as f64,
        );
        // Ignore failure due to throwing setters.
        __ignore_type::assign::<Maybe<bool>>(
            IGNORE_STATIC.p(),
            &Object::create_data_property(
                Local::<Object>::arrow(&raw const object),
                context,
                Local::<Name>::from_local(key),
                Local::<Value>::from_local_number(value),
            ),
        );
    }
}

pub unsafe fn add_number(isolate: *mut Isolate, object: Local<Object>, value: f64, name: *const i8) {
    let context = Isolate::get_current_context(isolate);
    let key =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1));
    let val = Number::make_f64(isolate, value);
    // Ignore failure due to throwing setters.
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::create_data_property(
            Local::<Object>::arrow(&raw const object),
            context,
            Local::<Name>::from_local(key),
            Local::<Value>::from_local_number(val),
        ),
    );
}

pub unsafe fn add_number64(isolate: *mut Isolate, object: Local<Object>, value: isize, name: *const i8) {
    let context = Isolate::get_current_context(isolate);
    let key =
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1));
    let val = Number::make_f64(isolate, value as f64);
    // Ignore failure due to throwing setters.
    __ignore_type::assign::<Maybe<bool>>(
        IGNORE_STATIC.p(),
        &Object::create_data_property(
            Local::<Object>::arrow(&raw const object),
            context,
            Local::<Name>::from_local(key),
            Local::<Value>::from_local_number(val),
        ),
    );
}

impl StatisticsExtension {
    pub unsafe fn get_counters(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate;
        let heap = isolate::Isolate::heap(isolate);
        if FunctionCallbackInfo::<Value>::length(info) > 0 {
            // GC if first argument evaluates to true.
            if Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
                && Value::boolean_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                    FunctionCallbackInfo::<Value>::get_isolate(info),
                )
            {
                Heap::collect_all_garbage(
                    heap,
                    <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::CountersExtension,
                    NO_GC_CALLBACK_FLAGS,
                    StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                );
            }
        }
        let counters = isolate::Isolate::counters(isolate);
        let result = Object::make(FunctionCallbackInfo::<Value>::get_isolate(info));
        Heap::free_main_thread_linear_allocation_areas(heap);
        // clang-format off
        let counter_list: [StatisticsCounter; 46] = [
            StatisticsCounter { counter: Counters::global_handles(counters), name: c"global_handles".as_ptr() },
            StatisticsCounter {
                counter: Counters::alive_after_last_gc(counters),
                name: c"alive_after_last_gc".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::compilation_cache_hits(counters),
                name: c"compilation_cache_hits".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::compilation_cache_misses(counters),
                name: c"compilation_cache_misses".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::compilation_cache_partial_hits(counters),
                name: c"compilation_cache_partial_hits".as_ptr(),
            },
            StatisticsCounter { counter: Counters::deopts(counters), name: c"deopts".as_ptr() },
            StatisticsCounter { counter: Counters::utility_deopts(counters), name: c"utility_deopts".as_ptr() },
            StatisticsCounter {
                counter: Counters::objs_since_last_young(counters),
                name: c"objs_since_last_young".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::objs_since_last_full(counters),
                name: c"objs_since_last_full".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_request(counters),
                name: c"gc_compactor_caused_by_request".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_promoted_data(counters),
                name: c"gc_compactor_caused_by_promoted_data".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::gc_compactor_caused_by_oldspace_exhaustion(counters),
                name: c"gc_compactor_caused_by_oldspace_exhaustion".as_ptr(),
            },
            StatisticsCounter { counter: Counters::enum_cache_hits(counters), name: c"enum_cache_hits".as_ptr() },
            StatisticsCounter { counter: Counters::enum_cache_misses(counters), name: c"enum_cache_misses".as_ptr() },
            StatisticsCounter { counter: Counters::maps_created(counters), name: c"maps_created".as_ptr() },
            StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_updates(counters),
                name: c"megamorphic_stub_cache_updates".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::regexp_entry_runtime(counters),
                name: c"regexp_entry_runtime".as_ptr(),
            },
            StatisticsCounter { counter: Counters::stack_interrupts(counters), name: c"stack_interrupts".as_ptr() },
            StatisticsCounter {
                counter: Counters::new_space_bytes_available(counters),
                name: c"new_space_bytes_available".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::new_space_bytes_committed(counters),
                name: c"new_space_bytes_committed".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::new_space_bytes_used(counters),
                name: c"new_space_bytes_used".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::old_space_bytes_available(counters),
                name: c"old_space_bytes_available".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::old_space_bytes_committed(counters),
                name: c"old_space_bytes_committed".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::old_space_bytes_used(counters),
                name: c"old_space_bytes_used".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::code_space_bytes_available(counters),
                name: c"code_space_bytes_available".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::code_space_bytes_committed(counters),
                name: c"code_space_bytes_committed".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::code_space_bytes_used(counters),
                name: c"code_space_bytes_used".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::map_space_bytes_available(counters),
                name: c"map_space_bytes_available".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::map_space_bytes_committed(counters),
                name: c"map_space_bytes_committed".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::map_space_bytes_used(counters),
                name: c"map_space_bytes_used".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::lo_space_bytes_available(counters),
                name: c"lo_space_bytes_available".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::lo_space_bytes_committed(counters),
                name: c"lo_space_bytes_committed".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::lo_space_bytes_used(counters),
                name: c"lo_space_bytes_used".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::wasm_generated_code_size(counters),
                name: c"wasm_generated_code_size".as_ptr(),
            },
            StatisticsCounter { counter: Counters::wasm_reloc_size(counters), name: c"wasm_reloc_size".as_ptr() },
            StatisticsCounter {
                counter: Counters::wasm_deopt_data_size(counters),
                name: c"wasm_deopt_data_size".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::wasm_lazily_compiled_functions(counters),
                name: c"wasm_lazily_compiled_functions".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::wasm_compiled_export_wrapper(counters),
                name: c"wasm_compiled_export_wrapper".as_ptr(),
            },
            StatisticsCounter { counter: Counters::write_barriers(counters), name: c"write_barriers".as_ptr() },
            StatisticsCounter {
                counter: Counters::regexp_entry_native(counters),
                name: c"regexp_entry_native".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_probes(counters),
                name: c"megamorphic_stub_cache_probes".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::megamorphic_stub_cache_misses(counters),
                name: c"megamorphic_stub_cache_misses".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::number_string_cache_smi_probes(counters),
                name: c"number_string_cache_smi_probes".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::number_string_cache_smi_misses(counters),
                name: c"number_string_cache_smi_misses".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::number_string_cache_double_probes(counters),
                name: c"number_string_cache_double_probes".as_ptr(),
            },
            StatisticsCounter {
                counter: Counters::number_string_cache_double_misses(counters),
                name: c"number_string_cache_double_misses".as_ptr(),
            },
        ]; // End counter_list array.
        // clang-format on

        let mut i: usize = 0;
        while i < arraysize!(counter_list) {
            add_counter(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                result,
                (*(&raw const counter_list as *const StatisticsCounter).add(i)).counter,
                (*(&raw const counter_list as *const StatisticsCounter).add(i)).name,
            );
            i += 1;
        }
        let mut new_space_size: usize = 0;
        let mut new_space_available: usize = 0;
        let mut new_space_committed_memory: usize = 0;
        if !Heap::new_space(heap).is_null() {
            let object = Heap::new_space(heap) as *const BaseSpace;
            new_space_size = ((**(object as *const *const BaseSpaceVtable)).size)(object);
            let object_2 = Heap::new_space(heap) as *const Space;
            new_space_available = ((**(object_2 as *const *const SpaceVtable)).available)(object_2);
            let object_3 = Heap::new_space(heap) as *const BaseSpace;
            new_space_committed_memory = ((**(object_3 as *const *const BaseSpaceVtable)).committed_memory)(object_3);
        }
        let numbers: [StatisticNumber; 22] = [
            StatisticNumber {
                number: MemoryAllocator::size(Heap::memory_allocator(heap)),
                name: c"total_committed_bytes".as_ptr(),
            },
            StatisticNumber { number: new_space_size, name: c"new_space_live_bytes".as_ptr() },
            StatisticNumber { number: new_space_available, name: c"new_space_available_bytes".as_ptr() },
            StatisticNumber { number: new_space_committed_memory, name: c"new_space_commited_bytes".as_ptr() },
            StatisticNumber {
                number: {
                    let object = Heap::old_space(heap) as *const PagedSpaceBase;
                    PagedSpaceBase::size(object)
                },
                name: c"old_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::old_space(heap) as *const PagedSpaceBase;
                    PagedSpaceBase::available(object)
                },
                name: c"old_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::old_space(heap) as *const BaseSpace;
                    BaseSpace::committed_memory(object)
                },
                name: c"old_space_commited_bytes".as_ptr(),
            },
            StatisticNumber {
                number: PagedSpaceBase::size(Heap::code_space(heap) as *const PagedSpaceBase),
                name: c"code_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: PagedSpaceBase::available(Heap::code_space(heap) as *const PagedSpaceBase),
                name: c"code_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: BaseSpace::committed_memory(Heap::code_space(heap) as *const BaseSpace),
                name: c"code_space_commited_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::size(object)
                },
                name: c"lo_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::available(object)
                },
                name: c"lo_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::lo_space(heap) as *const BaseSpace;
                    BaseSpace::committed_memory(object)
                },
                name: c"lo_space_commited_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::code_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::size(object)
                },
                name: c"code_lo_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::code_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::available(object)
                },
                name: c"code_lo_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::code_lo_space(heap) as *const BaseSpace;
                    BaseSpace::committed_memory(object)
                },
                name: c"code_lo_space_commited_bytes".as_ptr(),
            },
            StatisticNumber {
                number: PagedSpaceBase::size(Heap::trusted_space(heap) as *const PagedSpaceBase),
                name: c"trusted_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: PagedSpaceBase::available(Heap::trusted_space(heap) as *const PagedSpaceBase),
                name: c"trusted_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: BaseSpace::committed_memory(Heap::trusted_space(heap) as *const BaseSpace),
                name: c"trusted_space_commited_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::trusted_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::size(object)
                },
                name: c"trusted_lo_space_live_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::trusted_lo_space(heap) as *const LargeObjectSpace;
                    LargeObjectSpace::available(object)
                },
                name: c"trusted_lo_space_available_bytes".as_ptr(),
            },
            StatisticNumber {
                number: {
                    let object = Heap::trusted_lo_space(heap) as *const BaseSpace;
                    BaseSpace::committed_memory(object)
                },
                name: c"trusted_lo_space_commited_bytes".as_ptr(),
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(numbers) {
            add_number(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                result,
                (*(&raw const numbers as *const StatisticNumber).add(i)).number as f64,
                (*(&raw const numbers as *const StatisticNumber).add(i)).name,
            );
            i += 1;
        }
        add_number64(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            result,
            Heap::external_memory(heap) as isize,
            c"amount_of_external_allocated_memory".as_ptr(),
        );
        let mut reloc_info_total: i32 = 0;
        let mut source_position_table_total: i32 = 0;
        {
            rt::object!(
                iterator = HeapObjectIterator::construct(
                    isolate::Isolate::heap(FunctionCallbackInfo::<Value>::get_isolate(info) as *mut isolate::Isolate),
                    HeapObjectsFiltering::NoFiltering
                )
            );
            let mut obj = HeapObjectIterator::next(iterator);
            while !obj.is_null() {
                'next: {
                    let mut maybe_source_positions = TaggedObject::new();
                    if is::<
                        TaggedHeapObject,
                        CastTraitsImpl<Code>,
                        HeapObject,
                        CastTraitsCode,
                        (),
                        false,
                        (),
                        CastTraitsCode,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(obj)
                    {
                        sbxcheck!(TrustedHeapLayout::in_trusted_space(obj), c"TrustedHeapLayout::InTrustedSpace(obj)");
                        let code = trusted_cast::<TaggedHeapObject, Tagged<Code>, Code, HeapObject>(obj);
                        reloc_info_total = reloc_info_total.wrapping_add(Code::relocation_size(code.arrow()));
                        if !Code::has_source_position_table(code.arrow()) {
                            break 'next;
                        }
                        TaggedObject::assign(
                            &raw mut maybe_source_positions,
                            Code::source_position_table(code.arrow()).base.base,
                        );
                    } else if is::<
                        TaggedHeapObject,
                        CastTraitsImpl<BytecodeArray>,
                        HeapObject,
                        CastTraitsBytecodeArray,
                        (),
                        false,
                        (),
                        CastTraitsBytecodeArray,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(obj)
                    {
                        sbxcheck!(TrustedHeapLayout::in_trusted_space(obj), c"TrustedHeapLayout::InTrustedSpace(obj)");
                        let bytecode_array =
                            trusted_cast::<TaggedHeapObject, Tagged<BytecodeArray>, BytecodeArray, HeapObject>(obj);
                        maybe_source_positions =
                            BytecodeArray::raw_source_position_table(bytecode_array.arrow(), ACQUIRE_LOAD).base;
                    } else {
                        break 'next;
                    }
                    if !is::<
                        TaggedObject,
                        CastTraitsImpl<TrustedByteArray>,
                        objects::Object,
                        CastTraitsTrustedByteArray,
                        (),
                        false,
                        (),
                        CastTraitsTrustedByteArray,
                        (),
                        false,
                        (),
                        (),
                        (),
                        (),
                    >(maybe_source_positions)
                    {
                        break 'next;
                    }
                    let source_positions =
                        trusted_cast::<TaggedObject, Tagged<TrustedByteArray>, TrustedByteArray, objects::Object>(
                            maybe_source_positions,
                        );
                    if *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::ulength(
                        source_positions.arrow() as *const TrustedFixedArrayBase,
                    )) == 0
                    {
                        break 'next;
                    }
                    source_position_table_total =
                        source_position_table_total.wrapping_add(PrimitiveArrayBaseTrustedByteArray::allocated_size(
                            source_positions.arrow() as *const PrimitiveArrayBaseTrustedByteArray,
                        ));
                }
                obj = HeapObjectIterator::next(iterator);
            }
        }
        add_number(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            result,
            reloc_info_total as f64,
            c"reloc_info_total_size".as_ptr(),
        );
        add_number(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            result,
            source_position_table_total as f64,
            c"source_position_table_total_size".as_ptr(),
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsCounter {
    pub counter: *mut StatsCounter,
    pub name: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticNumber {
    pub number: usize,
    pub name: *const i8,
}
