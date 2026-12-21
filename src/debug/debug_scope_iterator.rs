// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-iterator.cc, src/debug/debug-scope-iterator.h

use std::ptr;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::logging::check;
use crate::src::debug::debug_scopes;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo, Script};
use crate::src::debug::debug_scopes::ScopeIteratorMode;
use crate::src::debug::interface_types::Location;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_function_heap_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_js_generator_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeIterator {
    pub base: ScopeIterator,
    pub iterator: debug_scopes::ScopeIterator,
}

rt::derives!(DebugScopeIterator, base: ScopeIterator);

impl DebugScopeIterator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DebugScopeIteratorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.iterator.destroy();
        ScopeIterator::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeIteratorVtable {
    pub destroy: unsafe fn(*mut DebugScopeIterator),
    pub delete: unsafe fn(*mut DebugScopeIterator),
    pub done: unsafe fn(*mut DebugScopeIterator) -> bool,
    pub advance: unsafe fn(*mut DebugScopeIterator),
    pub get_type: unsafe fn(*mut DebugScopeIterator) -> u32,
    pub get_object: unsafe fn(*mut DebugScopeIterator) -> Local<Object>,
    pub get_function_debug_name: unsafe fn(*mut DebugScopeIterator) -> Local<Value>,
    pub get_script_id: unsafe fn(*mut DebugScopeIterator) -> i32,
    pub has_location_info: unsafe fn(*mut DebugScopeIterator) -> bool,
    pub get_start_location: unsafe fn(*mut DebugScopeIterator) -> Location,
    pub get_end_location: unsafe fn(*mut DebugScopeIterator) -> Location,
    pub get_variable_info: unsafe fn(*mut DebugScopeIterator) -> i32,
    pub set_variable_value: unsafe fn(*mut DebugScopeIterator, usize, usize) -> bool,
}

pub static DEBUG_SCOPE_ITERATOR_VTABLE: rt::Const<(rt::VTable<DebugScopeIteratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DebugScopeIteratorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            done: |p0| unsafe { (*p0).done() },
            advance: |p0| unsafe { (*p0).advance() },
            get_type: |p0| unsafe { (*p0).get_type() as u32 },
            get_object: |p0| unsafe { (*p0).get_object() },
            get_function_debug_name: |p0| unsafe { (*p0).get_function_debug_name() },
            get_script_id: |p0| unsafe { (*p0).get_script_id() },
            has_location_info: |p0| unsafe { (*p0).has_location_info() },
            get_start_location: |p0| unsafe { (*p0).get_start_location() },
            get_end_location: |p0| unsafe { (*p0).get_end_location() },
            get_variable_info: |p0| unsafe { (*p0).get_variable_info() as i32 },
            set_variable_value: |p0, p1, p2| unsafe {
                (*p0).set_variable_value(rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl ScopeIterator {
    pub unsafe fn create_for_function(
        v8_isolate: Ptr<Isolate>,
        v8_func: Local<Function>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let receiver = Utils::open_direct_handle_function(v8_func.deref());
        // Besides JSFunction and JSBoundFunction, {v8_func} could be an
        // ObjectTemplate with a CallAsFunctionHandler. We only handle plain
        // JSFunctions.
        if !is_js_function_heap_object(receiver.deref().base) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(receiver);
        check!(function.has_context(), c"function->has_context()");
        let p = rt::operator_new(size_of::<DebugScopeIterator>()).cast::<DebugScopeIterator>();
        p.construct_with_function(v8_isolate.cast(), function);
        unique_ptr::with_ptr(p.cast())
    }

    pub unsafe fn create_for_generator_object(
        v8_isolate: Ptr<Isolate>,
        v8_generator: Local<Object>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let generator = Handle::<objects::Object>::from_handle(Utils::open_handle_object(v8_generator.deref()));
        rt::dcheck!(is_js_generator_object(generator.deref_object()));
        let p = rt::operator_new(size_of::<DebugScopeIterator>()).cast::<DebugScopeIterator>();
        p.construct_with_generator(v8_isolate.cast(), cast::<JSGeneratorObject, objects::Object, _, _>(generator));
        unique_ptr::with_ptr(p.cast())
    }
}

impl DebugScopeIterator {
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>, frame_inspector: Ptr<FrameInspector>) {
        *self.p().cast::<ScopeIterator>().m() = ScopeIterator::new();
        self.m().vptr = Ptr::new(rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE));
        self.iterator.construct(isolate, frame_inspector);
        self.iterator.advance_to_scope_number(0);
    }

    pub unsafe fn construct_with_function(&self, isolate: Ptr<isolate::Isolate>, function: DirectHandle<JSFunction>) {
        *self.p().cast::<ScopeIterator>().m() = ScopeIterator::new();
        self.m().vptr = Ptr::new(rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE));
        self.iterator.construct_with_function(isolate, function);
        self.iterator.advance_to_scope_number(0);
    }

    pub unsafe fn construct_with_generator(
        &self,
        isolate: Ptr<isolate::Isolate>,
        generator: Handle_2<JSGeneratorObject>,
    ) {
        *self.p().cast::<ScopeIterator>().m() = ScopeIterator::new();
        self.m().vptr = Ptr::new(rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE));
        self.iterator.construct_with_generator(isolate, generator);
        self.iterator.advance_to_scope_number(0);
    }

    pub unsafe fn done(&self) -> bool { self.iterator.done() }

    pub unsafe fn advance(&self) {
        rt::dcheck!(!self.done());
        self.iterator.next();
        self.iterator.advance_to_scope_number(0);
    }

    // DCHECK(!done());
    pub unsafe fn get_type(&self) -> ScopeIteratorScopeType {
        ScopeIteratorScopeType::from_raw(self.iterator.type_() as u32)
    }

    pub unsafe fn get_object(&self) -> Local<Object> {
        rt::dcheck!(!self.done());
        let value = <DirectHandle<JSObject>>::from_handle(self.iterator.scope_object(ScopeIteratorMode::ALL));
        Utils::to_local_js_object(value)
    }

    // DCHECK(!done());
    pub unsafe fn get_script_id(&self) -> i32 { self.iterator.get_script().id() }

    pub unsafe fn get_function_debug_name(&self) -> Local<Value> {
        rt::dcheck!(!self.done());
        let name = self.iterator.get_function_debug_name();
        Utils::to_local_object(name)
    }

    pub unsafe fn has_location_info(&self) -> bool { self.iterator.has_position_info() }

    // DCHECK(!done());
    pub unsafe fn get_start_location(&self) -> Location {
        to_api_handle::<Script>(DirectHandle::from_direct_handle_script(self.iterator.get_script()))
            .get_source_location(self.iterator.start_position())
    }

    // DCHECK(!done());
    pub unsafe fn get_end_location(&self) -> Location {
        to_api_handle::<Script>(DirectHandle::from_direct_handle_script(self.iterator.get_script()))
            .get_source_location(self.iterator.end_position())
    }

    pub unsafe fn get_variable_info(&self) -> ScopeIteratorVariableInfo {
        rt::dcheck!(!self.done());
        match self.iterator.get_variable_info(ScopeIteratorMode::ALL) {
            debug_scopes::ScopeIteratorVariableInfo::Empty => ScopeIteratorVariableInfo::Empty,
            debug_scopes::ScopeIteratorVariableInfo::AllUnavailable => ScopeIteratorVariableInfo::AllUnavailable,
            debug_scopes::ScopeIteratorVariableInfo::Available => ScopeIteratorVariableInfo::Available,
        }
    }

    // DCHECK(!done());
    pub unsafe fn set_variable_value(&self, name: Local<String>, value: Local<Value>) -> bool {
        self.iterator.set_variable_value(
            Utils::open_handle_ptr(name.deref()),
            Utils::open_direct_handle_data(value.deref().cast()),
        )
    }
}
