// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-iterator.cc, src/debug/debug-scope-iterator.h

use std::ptr;
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String;
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, default_delete, unique_ptr};
use crate::src::api::api::{Utils, to_api_handle};
use crate::src::base::logging::check;
use crate::src::debug::{debug_interface, debug_scopes};
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{ScopeIterator, ScopeIteratorScopeType, ScopeIteratorVariableInfo};
use crate::src::debug::debug_scopes::ScopeIteratorMode;
use crate::src::debug::interface_types::Location;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_js_function_heap_object;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::script::Script;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_js_generator_object};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeIterator {
    pub base: ScopeIterator,
    pub iterator: debug_scopes::ScopeIterator,
}

impl DebugScopeIterator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DebugScopeIteratorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        debug_scopes::ScopeIterator::destroy(&raw mut (*this).iterator);
        ScopeIterator::destroy(this as *mut ScopeIterator);
    }
}

rt::forward!(DebugScopeIterator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
            destroy: DebugScopeIterator::destroy,
            delete: |p0| unsafe {
                DebugScopeIterator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            done: DebugScopeIterator::done,
            advance: DebugScopeIterator::advance,
            get_type: |p0| unsafe { DebugScopeIterator::get_type(p0) as u32 },
            get_object: DebugScopeIterator::get_object,
            get_function_debug_name: DebugScopeIterator::get_function_debug_name,
            get_script_id: DebugScopeIterator::get_script_id,
            has_location_info: DebugScopeIterator::has_location_info,
            get_start_location: DebugScopeIterator::get_start_location,
            get_end_location: DebugScopeIterator::get_end_location,
            get_variable_info: |p0| unsafe { DebugScopeIterator::get_variable_info(p0) as i32 },
            set_variable_value: |p0, p1, p2| unsafe {
                DebugScopeIterator::set_variable_value(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl ScopeIterator {
    pub unsafe fn create_for_function(
        v8_isolate: *mut Isolate,
        v8_func: Local<Function>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let receiver = Utils::open_direct_handle_function(Local::deref(&raw const v8_func));
        // Besides JSFunction and JSBoundFunction, {v8_func} could be an
        // ObjectTemplate with a CallAsFunctionHandler. We only handle plain
        // JSFunctions.
        if !is_js_function_heap_object(receiver.deref().base) {
            return unique_ptr::from_mutrtcvoid(ptr::null_mut());
        }
        let function = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(receiver);
        check!(JSFunction::has_context(function.arrow().arrow().arrow()), c"function->has_context()");
        let p = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
        DebugScopeIterator::construct_with_function(p, v8_isolate as *mut isolate::Isolate, function);
        unique_ptr::with_ptr(p as *mut Self)
    }

    pub unsafe fn create_for_generator_object(
        v8_isolate: *mut Isolate,
        v8_generator: Local<Object>,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let generator =
            Handle::<objects::Object>::from_handle(Utils::open_handle_object(Local::deref(&raw const v8_generator)));
        rt::dcheck!(is_js_generator_object(generator.deref_object()));
        let p = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
        DebugScopeIterator::construct_with_generator(
            p,
            v8_isolate as *mut isolate::Isolate,
            cast::<JSGeneratorObject, objects::Object, _, _>(generator),
        );
        unique_ptr::with_ptr(p as *mut Self)
    }
}

impl DebugScopeIterator {
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate, frame_inspector: *mut FrameInspector) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE);
        debug_scopes::ScopeIterator::construct(&raw mut (*this).iterator, isolate, frame_inspector);
        debug_scopes::ScopeIterator::advance_to_scope_number(&raw mut (*this).iterator, 0);
    }

    pub unsafe fn construct_with_function(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        function: DirectHandle<JSFunction>,
    ) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE);
        debug_scopes::ScopeIterator::construct_with_function(&raw mut (*this).iterator, isolate, function);
        debug_scopes::ScopeIterator::advance_to_scope_number(&raw mut (*this).iterator, 0);
    }

    pub unsafe fn construct_with_generator(
        this: *mut Self,
        isolate: *mut isolate::Isolate,
        generator: Handle<JSGeneratorObject>,
    ) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = rt::table!(DEBUG_SCOPE_ITERATOR_VTABLE);
        debug_scopes::ScopeIterator::construct_with_generator(&raw mut (*this).iterator, isolate, generator);
        debug_scopes::ScopeIterator::advance_to_scope_number(&raw mut (*this).iterator, 0);
    }

    pub unsafe fn done(this: *mut Self) -> bool { debug_scopes::ScopeIterator::done(&raw const (*this).iterator) }

    pub unsafe fn advance(this: *mut Self) {
        rt::dcheck!(!Self::done(this));
        debug_scopes::ScopeIterator::next(&raw mut (*this).iterator);
        debug_scopes::ScopeIterator::advance_to_scope_number(&raw mut (*this).iterator, 0);
    }

    // DCHECK(!done());
    pub unsafe fn get_type(this: *mut Self) -> ScopeIteratorScopeType {
        ScopeIteratorScopeType::from_raw(debug_scopes::ScopeIterator::type_(&raw const (*this).iterator) as u32)
    }

    pub unsafe fn get_object(this: *mut Self) -> Local<Object> {
        rt::dcheck!(!Self::done(this));
        let value = DirectHandle::from_handle(debug_scopes::ScopeIterator::scope_object(
            &raw mut (*this).iterator,
            ScopeIteratorMode::ALL,
        ));
        Utils::to_local_js_object(value)
    }

    // DCHECK(!done());
    pub unsafe fn get_script_id(this: *mut Self) -> i32 {
        Script::id(debug_scopes::ScopeIterator::get_script(&raw const (*this).iterator).arrow().arrow().arrow())
    }

    pub unsafe fn get_function_debug_name(this: *mut Self) -> Local<Value> {
        rt::dcheck!(!Self::done(this));
        let name = debug_scopes::ScopeIterator::get_function_debug_name(&raw const (*this).iterator);
        Utils::to_local_object(name)
    }

    pub unsafe fn has_location_info(this: *mut Self) -> bool {
        debug_scopes::ScopeIterator::has_position_info(&raw mut (*this).iterator)
    }

    // DCHECK(!done());
    pub unsafe fn get_start_location(this: *mut Self) -> Location {
        debug_interface::Script::get_source_location(
            Local::arrow(&to_api_handle::<debug_interface::Script>(DirectHandle::from_direct_handle_script(
                debug_scopes::ScopeIterator::get_script(&raw const (*this).iterator),
            ))),
            debug_scopes::ScopeIterator::start_position(&raw mut (*this).iterator),
        )
    }

    // DCHECK(!done());
    pub unsafe fn get_end_location(this: *mut Self) -> Location {
        debug_interface::Script::get_source_location(
            Local::arrow(&to_api_handle::<debug_interface::Script>(DirectHandle::from_direct_handle_script(
                debug_scopes::ScopeIterator::get_script(&raw const (*this).iterator),
            ))),
            debug_scopes::ScopeIterator::end_position(&raw mut (*this).iterator),
        )
    }

    pub unsafe fn get_variable_info(this: *mut Self) -> ScopeIteratorVariableInfo {
        rt::dcheck!(!Self::done(this));
        match debug_scopes::ScopeIterator::get_variable_info(&raw const (*this).iterator, ScopeIteratorMode::ALL) {
            debug_scopes::ScopeIteratorVariableInfo::Empty => ScopeIteratorVariableInfo::Empty,
            debug_scopes::ScopeIteratorVariableInfo::AllUnavailable => ScopeIteratorVariableInfo::AllUnavailable,
            debug_scopes::ScopeIteratorVariableInfo::Available => ScopeIteratorVariableInfo::Available,
        }
    }

    // DCHECK(!done());
    pub unsafe fn set_variable_value(this: *mut Self, name: Local<String>, value: Local<Value>) -> bool {
        debug_scopes::ScopeIterator::set_variable_value(
            &raw mut (*this).iterator,
            Utils::open_handle_ptr(Local::deref(&raw const name)),
            Utils::open_direct_handle_data(Local::deref(&raw const value) as *const Data),
        )
    }
}
