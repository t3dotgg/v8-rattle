// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-stats.cc, src/ic/ic-stats.h

use crate::lib::memory::{UniquePtrArray_2, allocator, default_delete, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapI8, eq};
use crate::lib::utility::make_pair_move;
use crate::lib::vector::vector;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::lazy_instance::{Construct, DefaultConstructTrait, LazyInstanceImpl};
use crate::src::base::platform::mutex::Mutex;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, add_trace_event_with_arg1_name_traced_value,
};
use crate::src::tracing::traced_value::TracedValue;
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICInfo {
    pub type_: string,
    pub function_name: *const i8,
    pub script_offset: i32,
    pub script_name: *const i8,
    pub line_num: i32,
    pub column_num: i32,
    pub is_constructor: bool,
    pub is_optimized: bool,
    pub state: string,
    /// Address of the map.
    pub map: *mut rt::c_void,
    /// Whether map is a dictionary map.
    pub is_dictionary_map: bool,
    /// Number of own descriptors.
    pub number_of_own_descriptors: u32,
    pub instance_type: string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICStats {
    pub max_ic_info: i32,
    pub mutex: Mutex,
    pub ic_infos: vector<ICInfo, allocator<ICInfo>>,
    /// Keys are Script pointers; uses raw Address to keep includes light.
    pub script_name_map: UnorderedMapI8,
    /// Keys are JSFunction pointers; uses raw Address to keep includes light.
    pub function_name_map: UnorderedMapI8,
    pub pos: i32,
}

impl ICStats {
    #[inline(always)]
    pub unsafe fn current(this: *mut Self) -> *mut ICInfo {
        vector::<ICInfo, allocator<ICInfo>>::index_mut(&raw mut (*this).ic_infos, (*this).pos as usize)
    }

    #[inline(always)]
    pub unsafe fn instance() -> *mut Self {
        LazyInstanceImpl::<Self, DefaultConstructTrait<Self>>::pointer::<128>(IC_STATS_INSTANCE.p())
    }
}

pub static IC_STATS_INSTANCE: rt::Global<LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>>> =
    rt::Global::zeroed();

impl ICStats {
    pub unsafe fn construct(this: *mut Self) {
        (*this).max_ic_info = 4096;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).ic_infos = vector::<ICInfo, allocator<ICInfo>>::with_n((*this).max_ic_info as usize);
        (*this).script_name_map = UnorderedMapI8::new();
        (*this).function_name_map = UnorderedMapI8::new();
        (*this).pos = 0;
    }
}

rt::forward!(ICStats as Construct: construct(this: *mut Self) = Self::construct);

impl ICStats {
    pub unsafe fn begin(this: *mut Self) -> bool {
        if !TracingFlags::is_ic_stats_enabled() {
            return false;
        }
        Mutex::lock(&raw mut (*this).mutex);
        true
    }

    pub unsafe fn end(this: *mut Self) {
        (*this).pos = (*this).pos.wrapping_add(1);
        if (*this).pos == (*this).max_ic_info {
            Self::dump(this);
        }
        Mutex::unlock(&raw mut (*this).mutex);
    }

    pub unsafe fn reset(this: *mut Self) {
        for ic_info in rt::each(
            vector::<ICInfo, allocator<ICInfo>>::begin_mut(&raw mut (*this).ic_infos).__i,
            vector::<ICInfo, allocator<ICInfo>>::end_mut(&raw mut (*this).ic_infos).__i,
        ) {
            ICInfo::reset(ic_info);
        }
        (*this).pos = 0;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn dump(this: *mut Self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        TracedValue::begin_array_with_name(value.arrow(), c"data".as_ptr());
        let mut i: i32 = 0;
        while i < (*this).pos {
            ICInfo::append_to_traced_value(
                vector::<ICInfo, allocator<ICInfo>>::index_mut(&raw mut (*this).ic_infos, i as usize),
                value.get(),
            );
            i += 1;
        }
        TracedValue::end_array(value.arrow());
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC54.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.ic_stats".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC54.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            add_trace_event_with_arg1_name_traced_value(
                b'I' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.ICStats".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0 | (2 << 2),
                c"ic-stats".as_ptr(),
                &raw mut value,
            );
        }
        Self::reset(this);
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC54: rt::Global<isize> = rt::Global::new(0);

impl ICStats {
    pub unsafe fn get_or_cache_script_name(this: *mut Self, script: Tagged<Script>) -> *const i8 {
        let script_ptr = script.base.base.ptr();
        if !eq::<usize, UniquePtrArray_2<[i8; 0], *mut i8>>(
            UnorderedMapI8::find_mut(&raw mut (*this).script_name_map, &raw const script_ptr),
            UnorderedMapI8::end_mut(&raw mut (*this).script_name_map),
        ) {
            return (*UnorderedMapI8::index_copy_usize_i8(&raw mut (*this).script_name_map, &raw const script_ptr))
                .get();
        }
        let script_name_raw = Script::name(script.arrow());
        if is_string(script_name_raw) {
            let script_name = cast::<TaggedObject, Tagged<String>, String, Object>(script_name_raw);
            let c_script_name = UniquePtrArray_2::<[i8; 0], *mut i8>::release(
                &mut rt::scoped(String::to_c_string(script_name.arrow(), std::ptr::null_mut::<usize>())).0,
            );
            UnorderedMapI8::insert_x_usize(
                &raw mut (*this).script_name_map,
                &mut rt::scoped(make_pair_move::<usize, UniquePtrArray_2<[i8; 0], *mut i8>>(
                    script_ptr,
                    &mut rt::scoped(UniquePtrArray_2::<[i8; 0], *mut i8>::with_ptr(c_script_name)).0,
                ))
                .0,
            );
            return c_script_name;
        }
        UnorderedMapI8::insert_x_usize(
            &raw mut (*this).script_name_map,
            &mut rt::scoped(make_pair_move::<usize, UniquePtrArray_2<[i8; 0], *mut i8>>(
                script_ptr,
                &mut rt::scoped(UniquePtrArray_2::<[i8; 0], *mut i8>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ))
                .0,
            ))
            .0,
        );
        std::ptr::null::<i8>()
    }

    pub unsafe fn get_or_cache_function_name(
        this: *mut Self,
        isolate: IsolateForSandbox,
        function: Tagged<JSFunction>,
    ) -> *const i8 {
        let function_ptr = function.base.base.ptr();
        // Lookup the function name or add a null unique_ptr if no entry exists.
        let function_name =
            UnorderedMapI8::index_copy_usize_i8(&raw mut (*this).function_name_map, &raw const function_ptr);
        if !(*function_name).to_bool() {
            (*vector::<ICInfo, allocator<ICInfo>>::index_mut(&raw mut (*this).ic_infos, (*this).pos as usize))
                .is_optimized = JSFunction::has_attached_optimized_code(function.arrow(), isolate);
            // Update the map entry with the actual debug name.
            UniquePtrArray_2::<[i8; 0], *mut i8>::assign_move(
                function_name,
                &mut rt::scoped(SharedFunctionInfo::debug_name_c_str(JSFunction::shared(function.arrow()).arrow())).0,
            );
        }
        (*function_name).get()
    }
}

impl ICInfo {
    pub unsafe fn construct(this: *mut Self) {
        (*this).type_ = string::new();
        (*this).function_name = std::ptr::null::<i8>();
        (*this).script_offset = 0;
        (*this).script_name = std::ptr::null::<i8>();
        (*this).line_num = -1;
        (*this).column_num = -1;
        (*this).is_constructor = false;
        (*this).is_optimized = false;
        (*this).state = string::new();
        (*this).map = std::ptr::null_mut::<rt::c_void>();
        (*this).is_dictionary_map = false;
        (*this).number_of_own_descriptors = 0;
        (*this).instance_type = string::new();
    }
}

rt::forward!(ICInfo as Construct: construct(this: *mut Self) = Self::construct);

impl ICInfo {
    pub unsafe fn reset(this: *mut Self) {
        string::clear(&raw mut (*this).type_);
        (*this).function_name = std::ptr::null::<i8>();
        (*this).script_offset = 0;
        (*this).script_name = std::ptr::null::<i8>();
        (*this).line_num = -1;
        (*this).column_num = -1;
        (*this).is_constructor = false;
        (*this).is_optimized = false;
        string::clear(&raw mut (*this).state);
        (*this).map = std::ptr::null_mut::<rt::c_void>();
        (*this).is_dictionary_map = false;
        (*this).number_of_own_descriptors = 0;
        string::clear(&raw mut (*this).instance_type);
    }

    pub unsafe fn append_to_traced_value(this: *const Self, value: *mut TracedValue) {
        TracedValue::begin_dictionary(value);
        TracedValue::set_string(value, c"type".as_ptr(), &raw const (*this).type_);
        if !(*this).function_name.is_null() {
            TracedValue::set_string_str(value, c"functionName".as_ptr(), (*this).function_name);
            if (*this).is_optimized {
                TracedValue::set_integer(value, c"optimized".as_ptr(), (*this).is_optimized as i32);
            }
        }
        if (*this).script_offset != 0 {
            TracedValue::set_integer(value, c"offset".as_ptr(), (*this).script_offset);
        }
        if !(*this).script_name.is_null() {
            TracedValue::set_string_str(value, c"scriptName".as_ptr(), (*this).script_name);
        }
        if (*this).line_num != -1 {
            TracedValue::set_integer(value, c"lineNum".as_ptr(), (*this).line_num);
        }
        if (*this).column_num != -1 {
            TracedValue::set_integer(value, c"columnNum".as_ptr(), (*this).column_num);
        }
        if (*this).is_constructor {
            TracedValue::set_integer(value, c"constructor".as_ptr(), (*this).is_constructor as i32);
        }
        if !string::empty(&raw const (*this).state) {
            TracedValue::set_string(value, c"state".as_ptr(), &raw const (*this).state);
        }
        if !(*this).map.is_null() {
            // V8 cannot represent integer above 2^53 - 1 in JavaScript from JSON,
            // thus `map` should be converted to a string rather than an integer.
            rt::object!(ss = stringstream::construct());
            ostream::shl_void((ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, (*this).map);
            {
                rt::temp!(t, string);
                TracedValue::set_string(value, c"map".as_ptr(), {
                    stringstream::str(t.p(), ss);
                    t.live()
                });
            }
        }
        if !(*this).map.is_null() {
            TracedValue::set_integer(value, c"dict".as_ptr(), (*this).is_dictionary_map as i32);
        }
        if !(*this).map.is_null() {
            TracedValue::set_integer(value, c"own".as_ptr(), (*this).number_of_own_descriptors as i32);
        }
        if !string::empty(&raw const (*this).instance_type) {
            TracedValue::set_string(value, c"instanceType".as_ptr(), &raw const (*this).instance_type);
        }
        TracedValue::end_dictionary(value);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ic/ic_stats.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
