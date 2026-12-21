// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/ic-stats.cc, src/ic/ic-stats.h

use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, default_delete, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapI8, eq};
use crate::lib::utility::make_pair;
use crate::lib::vector::vector;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::lazy_instance::{DefaultConstructTrait, LazyInstanceImpl};
use crate::src::base::platform::mutex::Mutex;
use crate::src::logging::tracing_flags::TracingFlags;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::script::Script;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    TraceEventHelper, add_trace_event_with_arg1_name_traced_value,
};
use crate::src::tracing::traced_value::TracedValue;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ICInfo {
    pub type_: string,
    pub function_name: Ptr<i8>,
    pub script_offset: i32,
    pub script_name: Ptr<i8>,
    pub line_num: i32,
    pub column_num: i32,
    pub is_constructor: bool,
    pub is_optimized: bool,
    pub state: string,
    /// Address of the map.
    pub map: Ptr<rt::c_void>,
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
    // DCHECK(pos >= 0 && pos < MAX_IC_INFO);
    pub unsafe fn current(&self) -> Ptr<ICInfo> { self.ic_infos.index_mut(self.pos as usize) }

    #[inline(always)]
    pub unsafe fn instance() -> Ptr<Self> { IC_STATS_INSTANCE.p().pointer::<128>() }
}

pub static IC_STATS_INSTANCE: rt::Global<LazyInstanceImpl<ICStats, DefaultConstructTrait<ICStats>>> =
    rt::Global::zeroed();

impl ICStats {
    pub unsafe fn construct(&self) {
        self.m().max_ic_info = 4096;
        self.mutex.construct();
        self.m().ic_infos = vector::<ICInfo, allocator<ICInfo>>::with_n_2(self.max_ic_info as usize);
        self.m().script_name_map = UnorderedMapI8::new();
        self.m().function_name_map = UnorderedMapI8::new();
        self.m().pos = 0;
    }

    pub unsafe fn begin(&self) -> bool {
        if !TracingFlags::is_ic_stats_enabled() {
            return false;
        }
        Mutex::lock(self.mutex.p().raw());
        true
    }

    pub unsafe fn end(&self) {
        self.m().pos = self.pos.wrapping_add(1);
        if self.pos == self.max_ic_info {
            self.dump();
        }
        Mutex::unlock(self.mutex.p().raw());
    }

    pub unsafe fn reset(&self) {
        for ic_info in rt::each(self.ic_infos.begin_mut().__i, self.ic_infos.end_mut().__i) {
            ic_info.reset();
        }
        self.m().pos = 0;
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn dump(&self) {
        rt::scoped!(unique_ptr<TracedValue, default_delete<TracedValue>>, value = TracedValue::create());
        value.begin_array_with_name(c"data".p());
        let mut i: i32 = 0;
        while i < self.pos {
            self.ic_infos.index_mut(i as usize).append_to_traced_value(value.get());
            i += 1;
        }
        value.end_array();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC54.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.ic_stats".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC54.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            add_trace_event_with_arg1_name_traced_value(
                b'I' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.ICStats".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0 | (2 << 2),
                c"ic-stats".p(),
                value.p(),
            );
        }
        self.reset();
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC54: rt::Global<isize> = rt::Global::new(0);

impl ICStats {
    pub unsafe fn get_or_cache_script_name(&self, script: Tagged<Script>) -> Ptr<i8> {
        let script_ptr = script.base.base.ptr();
        if !eq(self.script_name_map.find_mut_2(script_ptr.p()), self.script_name_map.end_mut()) {
            return self.script_name_map.index_copy_3(script_ptr.p()).get();
        }
        let script_name_raw = script.name();
        if is_string(script_name_raw) {
            let script_name = cast::<String, Object, _, Tagged<String>>(script_name_raw);
            let c_script_name = Ptr::to(&mut rt::scoped(script_name.to_c_string(Ptr::null())).0).release();
            self.script_name_map.insert_value(Ptr::to(
                &mut rt::scoped(make_pair::<
                    Ptr<usize>,
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                    _,
                    Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>,
                    usize,
                    UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                >(
                    script_ptr,
                    Ptr::to(
                        &mut rt::scoped(UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(c_script_name)).0,
                    ),
                ))
                .0,
            ));
            return c_script_name;
        }
        self.script_name_map.insert_value(Ptr::to(
            &mut rt::scoped(make_pair::<
                Ptr<usize>,
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                _,
                Ptr<UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>>,
                usize,
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
            >(
                script_ptr,
                Ptr::to(
                    &mut rt::scoped(UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::from_ptrrtcvoid(Ptr::null())).0,
                ),
            ))
            .0,
        ));
        Ptr::null()
    }

    pub unsafe fn get_or_cache_function_name(
        &self,
        isolate: IsolateForSandbox,
        function: Tagged<JSFunction>,
    ) -> Ptr<i8> {
        let function_ptr = function.base.base.ptr();
        // Lookup the function name or add a null unique_ptr if no entry exists.
        let function_name = self.function_name_map.index_copy_3(function_ptr.p());
        if !function_name.to_bool() {
            self.ic_infos.index_mut(self.pos as usize).m().is_optimized = function.has_attached_optimized_code(isolate);
            // Update the map entry with the actual debug name.
            function_name.assign_move(Ptr::to(&mut rt::scoped(function.shared().debug_name_c_str()).0));
        }
        function_name.get()
    }
}

impl ICInfo {
    pub unsafe fn construct(&self) {
        self.m().type_ = string::new();
        self.m().function_name = Ptr::null();
        self.m().script_offset = 0;
        self.m().script_name = Ptr::null();
        self.m().line_num = -1;
        self.m().column_num = -1;
        self.m().is_constructor = false;
        self.m().is_optimized = false;
        self.m().state = string::new();
        self.m().map = Ptr::null();
        self.m().is_dictionary_map = false;
        self.m().number_of_own_descriptors = 0;
        self.m().instance_type = string::new();
    }

    pub unsafe fn reset(&self) {
        self.type_.clear();
        self.m().function_name = Ptr::null();
        self.m().script_offset = 0;
        self.m().script_name = Ptr::null();
        self.m().line_num = -1;
        self.m().column_num = -1;
        self.m().is_constructor = false;
        self.m().is_optimized = false;
        self.state.clear();
        self.m().map = Ptr::null();
        self.m().is_dictionary_map = false;
        self.m().number_of_own_descriptors = 0;
        self.instance_type.clear();
    }

    pub unsafe fn append_to_traced_value(&self, value: Ptr<TracedValue>) {
        value.begin_dictionary();
        value.set_string(c"type".p(), self.type_.p());
        if !self.function_name.is_null() {
            value.set_string_str(c"functionName".p(), self.function_name);
            if self.is_optimized {
                value.set_integer(c"optimized".p(), self.is_optimized as i32);
            }
        }
        if self.script_offset != 0 {
            value.set_integer(c"offset".p(), self.script_offset);
        }
        if !self.script_name.is_null() {
            value.set_string_str(c"scriptName".p(), self.script_name);
        }
        if self.line_num != -1 {
            value.set_integer(c"lineNum".p(), self.line_num);
        }
        if self.column_num != -1 {
            value.set_integer(c"columnNum".p(), self.column_num);
        }
        if self.is_constructor {
            value.set_integer(c"constructor".p(), self.is_constructor as i32);
        }
        if !self.state.empty() {
            value.set_string(c"state".p(), self.state.p());
        }
        if !self.map.is_null() {
            // V8 cannot represent integer above 2^53 - 1 in JavaScript from JSON,
            // thus `map` should be converted to a string rather than an integer.
            rt::object!(ss = stringstream::construct());
            ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_void(self.map);
            rt::object!(string, t = ss.str());
            value.set_string(c"map".p(), t);
        }
        if !self.map.is_null() {
            value.set_integer(c"dict".p(), self.is_dictionary_map as i32);
        }
        if !self.map.is_null() {
            value.set_integer(c"own".p(), self.number_of_own_descriptors as i32);
        }
        if !self.instance_type.empty() {
            value.set_string(c"instanceType".p(), self.instance_type.p());
        }
        value.end_dictionary();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/ic/ic_stats.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
