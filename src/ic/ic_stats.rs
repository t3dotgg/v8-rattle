// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-stats.cc, src/ic/ic-stats.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::unique_ptr_i8_array;
use crate::lib::__vector::vector::vector_ICInfo;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_usize_unique_ptr_i8_array};
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::lazy_instance::LazyInstanceImpl_ICStats_713d;
use crate::src::base::platform::mutex::Mutex;
use crate::src::copies::lib::__utility::pair::make_pair_usize_ref_unique_ptr_i8_array;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::internal_Tagged_c3d49;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tracing::trace_event::{
    AddTraceEvent_unique_ptr_TracedValue, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::tracing::traced_value::TracedValue;
use rt::offset_of;

pub static ICStats_instance_: rt::Global<LazyInstanceImpl_ICStats_713d> = rt::Global::zeroed();

impl ICStats {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).MAX_IC_INFO = 4096;
        Mutex::ctor(&raw mut (*this).mutex_);
        vector_ICInfo::__Cr_ctor_usize_98500(&raw mut (*this).ic_infos_, (*this).MAX_IC_INFO as usize);
        (*this).script_name_map_ = unordered_map_usize_unique_ptr_i8_array::new();
        (*this).function_name_map_ = unordered_map_usize_unique_ptr_i8_array::new();
        (*this).pos_ = 0;
    }

    pub unsafe fn Begin(this: *mut Self) -> bool {
        if !TracingFlags::is_ic_stats_enabled() {
            return false;
        }
        Mutex::Lock(&raw mut (*this).mutex_);
        true
    }

    pub unsafe fn End(this: *mut Self) {
        (*this).pos_ = (*this).pos_.wrapping_add(1);
        if (*this).pos_ == (*this).MAX_IC_INFO {
            Self::Dump(this);
        }
        Mutex::Unlock(&raw mut (*this).mutex_);
    }

    pub unsafe fn Reset(this: *mut Self) {
        for ic_info in rt::each(
            vector_ICInfo::begin(&raw mut (*this).ic_infos_).__i_,
            vector_ICInfo::end(&raw mut (*this).ic_infos_).__i_,
        ) {
            ICInfo::Reset(ic_info);
        }
        (*this).pos_ = 0;
    }

    pub unsafe fn Dump(this: *mut Self) {
        let mut value = TracedValue::Create();
        let _value = rt::guard(&raw mut value);
        TracedValue::BeginArray_i8_ptr(value.op_arrow(), c"data".as_ptr());
        let mut i: i32 = 0;
        while i < (*this).pos_ {
            ICInfo::AppendToTracedValue(vector_ICInfo::op_index(&raw mut (*this).ic_infos_, i as usize), value.get());
            i += 1;
        }
        TracedValue::EndArray(value.op_arrow());
        let mut trace_event_unique_category_group_enabled54 =
            Acquire_Load_isize(ICStats_Dump_trace_event_unique_atomic54.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled54.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled54 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.ic_stats".as_ptr()
            );
            Release_Store_isize(
                ICStats_Dump_trace_event_unique_atomic54.p(),
                trace_event_unique_category_group_enabled54 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled54 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            AddTraceEvent_unique_ptr_TracedValue(
                b'I' as i8,
                trace_event_unique_category_group_enabled54,
                c"V8.ICStats".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0 | (2 << 2),
                c"ic-stats".as_ptr(),
                &raw mut value,
            );
        }
        Self::Reset(this);
    }
}

pub static ICStats_Dump_trace_event_unique_atomic54: rt::Global<isize> = rt::Global::new(0);

impl ICStats {
    pub unsafe fn GetOrCacheScriptName(this: *mut Self, script: internal_Tagged_c3d49<Script>) -> *const i8 {
        let script_ptr = script.base.base.ptr();
        if !__Cr_op_eq_T_T_95895::<usize, unique_ptr_i8_array>(
            unordered_map_usize_unique_ptr_i8_array::__Cr_find_usize_ref_ddded(
                &raw mut (*this).script_name_map_,
                &raw const script_ptr,
            ),
            unordered_map_usize_unique_ptr_i8_array::end(&raw mut (*this).script_name_map_),
        ) {
            return (*unordered_map_usize_unique_ptr_i8_array::__Cr_op_index_usize_ref_50ed3(
                &raw mut (*this).script_name_map_,
                &raw const script_ptr,
            ))
            .get();
        }
        let script_name_raw = Script::name(script.op_arrow());
        if IsString(script_name_raw) {
            let script_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                script_name_raw,
                SourceLocation::CurrentIfDebug(),
            );
            let c_script_name = unique_ptr_i8_array::__Cr_release_abd2b(
                &mut rt::scoped(String_::ToCString(script_name.op_arrow(), std::ptr::null_mut::<usize>())).0,
            );
            unordered_map_usize_unique_ptr_i8_array::insert_pair_usize_unique_ptr_i8_array_0(
                &raw mut (*this).script_name_map_,
                &mut rt::scoped(make_pair_usize_ref_unique_ptr_i8_array(
                    script_ptr,
                    &mut rt::scoped(unique_ptr_i8_array::new_445(c_script_name)).0,
                ))
                .0,
            );
            return c_script_name;
        }
        unordered_map_usize_unique_ptr_i8_array::insert_pair_usize_unique_ptr_i8_array_0(
            &raw mut (*this).script_name_map_,
            &mut rt::scoped(make_pair_usize_ref_unique_ptr_i8_array(
                script_ptr,
                &mut rt::scoped(unique_ptr_i8_array::new_default_delete_i8_array_0(std::ptr::null_mut::<rt::c_void>()))
                    .0,
            ))
            .0,
        );
        std::ptr::null::<i8>()
    }

    pub unsafe fn GetOrCacheFunctionName(
        this: *mut Self,
        isolate: IsolateForSandbox,
        function: internal_Tagged_c3d49<JSFunction>,
    ) -> *const i8 {
        let function_ptr = function.base.base.ptr();
        // Lookup the function name or add a null unique_ptr if no entry exists.
        let function_name = unordered_map_usize_unique_ptr_i8_array::__Cr_op_index_usize_ref_50ed3(
            &raw mut (*this).function_name_map_,
            &raw const function_ptr,
        );
        if !(*function_name).__Cr_to_bool_const_66439() {
            (*vector_ICInfo::op_index(&raw mut (*this).ic_infos_, (*this).pos_ as usize)).is_optimized =
                JSFunction::HasAttachedOptimizedCode(function.op_arrow(), isolate);
            // Update the map entry with the actual debug name.
            unique_ptr_i8_array::__Cr_op_assign_T_2ad63(
                function_name,
                &mut rt::scoped(SharedFunctionInfo::DebugNameCStr(JSFunction::shared(function.op_arrow()).op_arrow()))
                    .0,
            );
        }
        (*function_name).get()
    }
}

impl ICInfo {
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).type_);
        (*this).function_name = std::ptr::null::<i8>();
        (*this).script_offset = 0;
        (*this).script_name = std::ptr::null::<i8>();
        (*this).line_num = -1;
        (*this).column_num = -1;
        (*this).is_constructor = false;
        (*this).is_optimized = false;
        <basic_string<i8>>::ctor(&raw mut (*this).state);
        (*this).map = std::ptr::null_mut::<rt::c_void>();
        (*this).is_dictionary_map = false;
        (*this).number_of_own_descriptors = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).instance_type);
    }

    pub unsafe fn Reset(this: *mut Self) {
        <basic_string<i8>>::clear(&raw mut (*this).type_);
        (*this).function_name = std::ptr::null::<i8>();
        (*this).script_offset = 0;
        (*this).script_name = std::ptr::null::<i8>();
        (*this).line_num = -1;
        (*this).column_num = -1;
        (*this).is_constructor = false;
        (*this).is_optimized = false;
        <basic_string<i8>>::clear(&raw mut (*this).state);
        (*this).map = std::ptr::null_mut::<rt::c_void>();
        (*this).is_dictionary_map = false;
        (*this).number_of_own_descriptors = 0;
        <basic_string<i8>>::clear(&raw mut (*this).instance_type);
    }

    pub unsafe fn AppendToTracedValue(this: *const Self, value: *mut TracedValue) {
        TracedValue::BeginDictionary(value);
        TracedValue::SetString_string_ref(value, c"type".as_ptr(), &raw const (*this).type_);
        if !(*this).function_name.is_null() {
            TracedValue::SetString(value, c"functionName".as_ptr(), (*this).function_name);
            if (*this).is_optimized {
                TracedValue::SetInteger(value, c"optimized".as_ptr(), (*this).is_optimized as i32);
            }
        }
        if (*this).script_offset != 0 {
            TracedValue::SetInteger(value, c"offset".as_ptr(), (*this).script_offset);
        }
        if !(*this).script_name.is_null() {
            TracedValue::SetString(value, c"scriptName".as_ptr(), (*this).script_name);
        }
        if (*this).line_num != -1 {
            TracedValue::SetInteger(value, c"lineNum".as_ptr(), (*this).line_num);
        }
        if (*this).column_num != -1 {
            TracedValue::SetInteger(value, c"columnNum".as_ptr(), (*this).column_num);
        }
        if (*this).is_constructor {
            TracedValue::SetInteger(value, c"constructor".as_ptr(), (*this).is_constructor as i32);
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).state) {
            TracedValue::SetString_string_ref(value, c"state".as_ptr(), &raw const (*this).state);
        }
        if !(*this).map.is_null() {
            // V8 cannot represent integer above 2^53 - 1 in JavaScript from JSON,
            // thus `map` should be converted to a string rather than an integer.
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss = rt::guard(ss);
            ostream::op_shl_void_ptr(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                (*this).map,
            );
            {
                rt::temp!(t_1, basic_string<i8>);
                TracedValue::SetString_string_ref(value, c"map".as_ptr(), {
                    stringstream::str__const(t_1.p(), ss);
                    t_1.live()
                });
            }
        }
        if !(*this).map.is_null() {
            TracedValue::SetInteger(value, c"dict".as_ptr(), (*this).is_dictionary_map as i32);
        }
        if !(*this).map.is_null() {
            TracedValue::SetInteger(value, c"own".as_ptr(), (*this).number_of_own_descriptors as i32);
        }
        if !<basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).instance_type) {
            TracedValue::SetString_string_ref(value, c"instanceType".as_ptr(), &raw const (*this).instance_type);
        }
        TracedValue::EndDictionary(value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICInfo {
    pub type_: basic_string<i8>,
    pub function_name: *const i8,
    pub script_offset: i32,
    pub script_name: *const i8,
    pub line_num: i32,
    pub column_num: i32,
    pub is_constructor: bool,
    pub is_optimized: bool,
    pub state: basic_string<i8>,
    /// Address of the map.
    pub map: *mut rt::c_void,
    /// Whether map is a dictionary map.
    pub is_dictionary_map: bool,
    /// Number of own descriptors.
    pub number_of_own_descriptors: u32,
    pub instance_type: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICStats {
    pub MAX_IC_INFO: i32,
    pub mutex_: Mutex,
    pub ic_infos_: vector_ICInfo,
    /// Keys are Script pointers; uses raw Address to keep includes light.
    pub script_name_map_: unordered_map_usize_unique_ptr_i8_array,
    /// Keys are JSFunction pointers; uses raw Address to keep includes light.
    pub function_name_map_: unordered_map_usize_unique_ptr_i8_array,
    pub pos_: i32,
}

impl ICStats {
    #[inline(always)]
    pub unsafe fn Current(this: *mut Self) -> *mut ICInfo {
        vector_ICInfo::op_index(&raw mut (*this).ic_infos_, (*this).pos_ as usize)
    }

    #[inline(always)]
    pub unsafe fn instance() -> *mut Self { LazyInstanceImpl_ICStats_713d::base_Pointer_bd6f4(ICStats_instance_.p()) }
}
