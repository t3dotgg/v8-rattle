// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/statistics-extension.cc, src/extensions/statistics-extension.h

use std::ptr;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_primitive::{NewStringType, Number, String};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::tuple::IGNORE_STATIC;
use crate::src::base::flags::GCFlags;
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::PerformHeapLimitCheck;
use crate::src::common::globals::{ACQUIRE_LOAD, GarbageCollectionReason};
use crate::src::execution::isolate;
use crate::src::heap::heap::{GCFlag, HeapObjectIterator, HeapObjectsFiltering};
use crate::src::heap::heap_layout::TrustedHeapLayout;
use crate::src::logging::counters::StatsCounter;
use crate::src::objects::objects;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{CastTraitsImpl, is, trusted_cast};
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{CastTraitsBytecodeArray, CastTraitsCode, CastTraitsTrustedByteArray};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::check::sbxcheck;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtension {
    pub base: Extension,
}

rt::derives!(StatisticsExtension, base: Extension);

impl StatisticsExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StatisticsExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Extension::construct(self, c"v8/statistics".p(), *STATISTICS_EXTENSION_SOURCE.p(), 0, Ptr::null(), -1);
        self.m().vptr = Ptr::new(rt::table!(STATISTICS_EXTENSION_VTABLE));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn get_counters_plain(p0: *const FunctionCallbackInfo<Value>) { Self::get_counters(Ptr::new(p0)) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsExtensionVtable {
    pub destroy: unsafe fn(*mut StatisticsExtension),
    pub delete: unsafe fn(*mut StatisticsExtension),
    pub get_native_function_template:
        unsafe fn(*mut StatisticsExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static STATISTICS_EXTENSION_VTABLE: rt::Const<(rt::VTable<StatisticsExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StatisticsExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
            },
        },
    },));

pub static STATISTICS_EXTENSION_SOURCE: rt::Const<Ptr<i8>> =
    rt::Const::new(Ptr::new(c"native function getV8Statistics();".as_ptr()));

#[cfg(not(feature = "libv8.so"))]
impl StatisticsExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        // DCHECK_EQ(strcmp(*v8::String::Utf8Value(isolate, str), "getV8Statistics"), 0);
        FunctionTemplate::make(
            isolate,
            Some(Self::get_counters_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        )
    }
}

pub unsafe fn add_counter(isolate: Ptr<Isolate>, object: Local<Object>, counter: Ptr<StatsCounter>, name: Ptr<i8>) {
    if counter.enabled() {
        let context = isolate.get_current_context();
        let key = Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1)).to_local_checked();
        let value = Number::make_f64(isolate, counter.get_internal_pointer().to_value() as f64);
        // Ignore failure due to throwing setters.
        IGNORE_STATIC.p().assign(Ptr::to(&mut object.create_data_property(
            context,
            Local::from_local(key),
            Local::from_local_number(value),
        )));
    }
}

pub unsafe fn add_number(isolate: Ptr<Isolate>, object: Local<Object>, value: f64, name: Ptr<i8>) {
    let context = isolate.get_current_context();
    let key = Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1)).to_local_checked();
    let val = Number::make_f64(isolate, value);
    // Ignore failure due to throwing setters.
    IGNORE_STATIC.p().assign(Ptr::to(&mut object.create_data_property(
        context,
        Local::from_local(key),
        Local::from_local_number(val),
    )));
}

pub unsafe fn add_number64(isolate: Ptr<Isolate>, object: Local<Object>, value: isize, name: Ptr<i8>) {
    let context = isolate.get_current_context();
    let key = Ptr::to(&mut String::new_from_utf8(isolate, name, NewStringType::Normal, -1)).to_local_checked();
    let val = Number::make_f64(isolate, value as f64);
    // Ignore failure due to throwing setters.
    IGNORE_STATIC.p().assign(Ptr::to(&mut object.create_data_property(
        context,
        Local::from_local(key),
        Local::from_local_number(val),
    )));
}

impl StatisticsExtension {
    pub unsafe fn get_counters(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate().cast::<isolate::Isolate>();
        let heap = isolate.heap_mut();
        if info.length() > 0 {
            // GC if first argument evaluates to true.
            if info.index(0).is_boolean() && info.index(0).boolean_value(info.get_isolate()) {
                heap.collect_all_garbage(
                    GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                    GarbageCollectionReason::CountersExtension,
                    NO_GC_CALLBACK_FLAGS,
                    PerformHeapLimitCheck::new(true),
                );
            }
        }
        let counters = isolate.counters();
        let result = Object::make(info.get_isolate());
        heap.free_main_thread_linear_allocation_areas();
        // clang-format off
        let counter_list: [StatisticsCounter; 46] = [
            StatisticsCounter { counter: counters.global_handles(), name: c"global_handles".p() },
            StatisticsCounter { counter: counters.alive_after_last_gc(), name: c"alive_after_last_gc".p() },
            StatisticsCounter { counter: counters.compilation_cache_hits(), name: c"compilation_cache_hits".p() },
            StatisticsCounter { counter: counters.compilation_cache_misses(), name: c"compilation_cache_misses".p() },
            StatisticsCounter {
                counter: counters.compilation_cache_partial_hits(),
                name: c"compilation_cache_partial_hits".p(),
            },
            StatisticsCounter { counter: counters.deopts(), name: c"deopts".p() },
            StatisticsCounter { counter: counters.utility_deopts(), name: c"utility_deopts".p() },
            StatisticsCounter { counter: counters.objs_since_last_young(), name: c"objs_since_last_young".p() },
            StatisticsCounter { counter: counters.objs_since_last_full(), name: c"objs_since_last_full".p() },
            StatisticsCounter {
                counter: counters.gc_compactor_caused_by_request(),
                name: c"gc_compactor_caused_by_request".p(),
            },
            StatisticsCounter {
                counter: counters.gc_compactor_caused_by_promoted_data(),
                name: c"gc_compactor_caused_by_promoted_data".p(),
            },
            StatisticsCounter {
                counter: counters.gc_compactor_caused_by_oldspace_exhaustion(),
                name: c"gc_compactor_caused_by_oldspace_exhaustion".p(),
            },
            StatisticsCounter { counter: counters.enum_cache_hits(), name: c"enum_cache_hits".p() },
            StatisticsCounter { counter: counters.enum_cache_misses(), name: c"enum_cache_misses".p() },
            StatisticsCounter { counter: counters.maps_created(), name: c"maps_created".p() },
            StatisticsCounter {
                counter: counters.megamorphic_stub_cache_updates(),
                name: c"megamorphic_stub_cache_updates".p(),
            },
            StatisticsCounter { counter: counters.regexp_entry_runtime(), name: c"regexp_entry_runtime".p() },
            StatisticsCounter { counter: counters.stack_interrupts(), name: c"stack_interrupts".p() },
            StatisticsCounter { counter: counters.new_space_bytes_available(), name: c"new_space_bytes_available".p() },
            StatisticsCounter { counter: counters.new_space_bytes_committed(), name: c"new_space_bytes_committed".p() },
            StatisticsCounter { counter: counters.new_space_bytes_used(), name: c"new_space_bytes_used".p() },
            StatisticsCounter { counter: counters.old_space_bytes_available(), name: c"old_space_bytes_available".p() },
            StatisticsCounter { counter: counters.old_space_bytes_committed(), name: c"old_space_bytes_committed".p() },
            StatisticsCounter { counter: counters.old_space_bytes_used(), name: c"old_space_bytes_used".p() },
            StatisticsCounter {
                counter: counters.code_space_bytes_available(),
                name: c"code_space_bytes_available".p(),
            },
            StatisticsCounter {
                counter: counters.code_space_bytes_committed(),
                name: c"code_space_bytes_committed".p(),
            },
            StatisticsCounter { counter: counters.code_space_bytes_used(), name: c"code_space_bytes_used".p() },
            StatisticsCounter { counter: counters.map_space_bytes_available(), name: c"map_space_bytes_available".p() },
            StatisticsCounter { counter: counters.map_space_bytes_committed(), name: c"map_space_bytes_committed".p() },
            StatisticsCounter { counter: counters.map_space_bytes_used(), name: c"map_space_bytes_used".p() },
            StatisticsCounter { counter: counters.lo_space_bytes_available(), name: c"lo_space_bytes_available".p() },
            StatisticsCounter { counter: counters.lo_space_bytes_committed(), name: c"lo_space_bytes_committed".p() },
            StatisticsCounter { counter: counters.lo_space_bytes_used(), name: c"lo_space_bytes_used".p() },
            StatisticsCounter { counter: counters.wasm_generated_code_size(), name: c"wasm_generated_code_size".p() },
            StatisticsCounter { counter: counters.wasm_reloc_size(), name: c"wasm_reloc_size".p() },
            StatisticsCounter { counter: counters.wasm_deopt_data_size(), name: c"wasm_deopt_data_size".p() },
            StatisticsCounter {
                counter: counters.wasm_lazily_compiled_functions(),
                name: c"wasm_lazily_compiled_functions".p(),
            },
            StatisticsCounter {
                counter: counters.wasm_compiled_export_wrapper(),
                name: c"wasm_compiled_export_wrapper".p(),
            },
            StatisticsCounter { counter: counters.write_barriers(), name: c"write_barriers".p() },
            StatisticsCounter { counter: counters.regexp_entry_native(), name: c"regexp_entry_native".p() },
            StatisticsCounter {
                counter: counters.megamorphic_stub_cache_probes(),
                name: c"megamorphic_stub_cache_probes".p(),
            },
            StatisticsCounter {
                counter: counters.megamorphic_stub_cache_misses(),
                name: c"megamorphic_stub_cache_misses".p(),
            },
            StatisticsCounter {
                counter: counters.number_string_cache_smi_probes(),
                name: c"number_string_cache_smi_probes".p(),
            },
            StatisticsCounter {
                counter: counters.number_string_cache_smi_misses(),
                name: c"number_string_cache_smi_misses".p(),
            },
            StatisticsCounter {
                counter: counters.number_string_cache_double_probes(),
                name: c"number_string_cache_double_probes".p(),
            },
            StatisticsCounter {
                counter: counters.number_string_cache_double_misses(),
                name: c"number_string_cache_double_misses".p(),
            },
        ]; // End counter_list array.
        // clang-format on

        let mut i: usize = 0;
        while i < arraysize!(counter_list) {
            add_counter(
                info.get_isolate(),
                result,
                counter_list.p().cast::<StatisticsCounter>().add(i).counter,
                counter_list.p().cast::<StatisticsCounter>().add(i).name,
            );
            i += 1;
        }
        let mut new_space_size: usize = 0;
        let mut new_space_available: usize = 0;
        let mut new_space_committed_memory: usize = 0;
        if !heap.new_space().is_null() {
            new_space_size = heap.new_space().size();
            new_space_available = heap.new_space().available();
            new_space_committed_memory = heap.new_space().dyn_committed_memory();
        }
        let numbers: [StatisticNumber; 22] = [
            StatisticNumber { number: heap.memory_allocator_mut().size(), name: c"total_committed_bytes".p() },
            StatisticNumber { number: new_space_size, name: c"new_space_live_bytes".p() },
            StatisticNumber { number: new_space_available, name: c"new_space_available_bytes".p() },
            StatisticNumber { number: new_space_committed_memory, name: c"new_space_commited_bytes".p() },
            StatisticNumber { number: heap.old_space().size(), name: c"old_space_live_bytes".p() },
            StatisticNumber { number: heap.old_space().available(), name: c"old_space_available_bytes".p() },
            StatisticNumber { number: heap.old_space().committed_memory(), name: c"old_space_commited_bytes".p() },
            StatisticNumber { number: heap.code_space().size(), name: c"code_space_live_bytes".p() },
            StatisticNumber { number: heap.code_space().available(), name: c"code_space_available_bytes".p() },
            StatisticNumber { number: heap.code_space().committed_memory(), name: c"code_space_commited_bytes".p() },
            StatisticNumber { number: heap.lo_space().size(), name: c"lo_space_live_bytes".p() },
            StatisticNumber { number: heap.lo_space().available(), name: c"lo_space_available_bytes".p() },
            StatisticNumber { number: heap.lo_space().committed_memory(), name: c"lo_space_commited_bytes".p() },
            StatisticNumber { number: heap.code_lo_space().size(), name: c"code_lo_space_live_bytes".p() },
            StatisticNumber { number: heap.code_lo_space().available(), name: c"code_lo_space_available_bytes".p() },
            StatisticNumber {
                number: heap.code_lo_space().committed_memory(),
                name: c"code_lo_space_commited_bytes".p(),
            },
            StatisticNumber { number: heap.trusted_space().size(), name: c"trusted_space_live_bytes".p() },
            StatisticNumber { number: heap.trusted_space().available(), name: c"trusted_space_available_bytes".p() },
            StatisticNumber {
                number: heap.trusted_space().committed_memory(),
                name: c"trusted_space_commited_bytes".p(),
            },
            StatisticNumber { number: heap.trusted_lo_space().size(), name: c"trusted_lo_space_live_bytes".p() },
            StatisticNumber {
                number: heap.trusted_lo_space().available(),
                name: c"trusted_lo_space_available_bytes".p(),
            },
            StatisticNumber {
                number: heap.trusted_lo_space().committed_memory(),
                name: c"trusted_lo_space_commited_bytes".p(),
            },
        ];
        let mut i: usize = 0;
        while i < arraysize!(numbers) {
            add_number(
                info.get_isolate(),
                result,
                numbers.p().cast::<StatisticNumber>().add(i).number as f64,
                numbers.p().cast::<StatisticNumber>().add(i).name,
            );
            i += 1;
        }
        add_number64(
            info.get_isolate(),
            result,
            heap.external_memory() as isize,
            c"amount_of_external_allocated_memory".p(),
        );
        let mut reloc_info_total: i32 = 0;
        let mut source_position_table_total: i32 = 0;
        {
            rt::object!(
                iterator = HeapObjectIterator::construct(
                    info.get_isolate().cast::<isolate::Isolate>().heap_mut(),
                    HeapObjectsFiltering::NoFiltering
                )
            );
            // DCHECK(!AllowGarbageCollection::is_allowed());
            let mut obj = iterator.next();
            while !obj.is_null() {
                'next: {
                    let mut maybe_source_positions = TaggedObject::new();
                    if is::<HeapObject, _, CastTraitsImpl<Code>, CastTraitsCode, (), _, CastTraitsCode, (), _, _, _, _>(
                        obj,
                    ) {
                        sbxcheck!(TrustedHeapLayout::in_trusted_space(obj), c"TrustedHeapLayout::InTrustedSpace(obj)");
                        let code = trusted_cast::<Code, HeapObject, _, Tagged<Code>>(obj);
                        reloc_info_total = reloc_info_total.wrapping_add(code.relocation_size());
                        if !code.has_source_position_table() {
                            break 'next;
                        }
                        maybe_source_positions.assign(code.source_position_table().base.base);
                    } else if is::<
                        HeapObject,
                        _,
                        CastTraitsImpl<BytecodeArray>,
                        CastTraitsBytecodeArray,
                        (),
                        _,
                        CastTraitsBytecodeArray,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(obj)
                    {
                        sbxcheck!(TrustedHeapLayout::in_trusted_space(obj), c"TrustedHeapLayout::InTrustedSpace(obj)");
                        let bytecode_array = trusted_cast::<BytecodeArray, HeapObject, _, Tagged<BytecodeArray>>(obj);
                        maybe_source_positions = bytecode_array.raw_source_position_table(ACQUIRE_LOAD).base;
                    } else {
                        break 'next;
                    }
                    if !is::<
                        objects::Object,
                        _,
                        CastTraitsImpl<TrustedByteArray>,
                        CastTraitsTrustedByteArray,
                        (),
                        _,
                        CastTraitsTrustedByteArray,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(maybe_source_positions)
                    {
                        break 'next;
                    }
                    let source_positions = trusted_cast::<TrustedByteArray, objects::Object, _, Tagged<TrustedByteArray>>(
                        maybe_source_positions,
                    );
                    if *Ptr::to(&mut source_positions.ulength()).value_move() == 0 {
                        break 'next;
                    }
                    source_position_table_total =
                        source_position_table_total.wrapping_add(source_positions.allocated_size());
                }
                obj = iterator.next();
            }
        }
        add_number(info.get_isolate(), result, reloc_info_total as f64, c"reloc_info_total_size".p());
        add_number(
            info.get_isolate(),
            result,
            source_position_table_total as f64,
            c"source_position_table_total_size".p(),
        );
        Ptr::to(&mut info.get_return_value()).set_local(result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticsCounter {
    pub counter: Ptr<StatsCounter>,
    pub name: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatisticNumber {
    pub number: usize,
    pub name: Ptr<i8>,
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/statistics_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
