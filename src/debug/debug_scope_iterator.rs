// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/debug/debug-scope-iterator.cc, src/debug/debug-scope-iterator.h

use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::unique_ptr_ScopeIterator;
use crate::src::api::api::{ToApiHandle, Utils};
use crate::src::base::logging::V8_Fatal;
use crate::src::debug::debug_frames::FrameInspector;
use crate::src::debug::debug_interface::{ScopeIterator, ScopeIterator_ScopeType, ScopeIterator_VariableInfo};
use crate::src::debug::debug_scopes::{scope_iterator_mode, scope_iterator_variable_info};
use crate::src::debug::interface_types::Location;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::heap_object::IsJSFunction_Tagged_HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_generator::JSGeneratorObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::script::Script;

impl ScopeIterator {
    pub unsafe fn CreateForFunction(v8_isolate: *mut Isolate, v8_func: Local<Function>) -> unique_ptr_ScopeIterator {
        let receiver = Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const v8_func), false);
        // Besides JSFunction and JSBoundFunction, {v8_func} could be an
        // ObjectTemplate with a CallAsFunctionHandler. We only handle plain
        // JSFunctions.
        if !IsJSFunction_Tagged_HeapObject(receiver.internal_op_deref_const_6bcd5().base) {
            return unique_ptr_ScopeIterator::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let function = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
            receiver,
            SourceLocation::CurrentIfDebug(),
        );
        rt::check!(
            JSFunction::has_context(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            V8_Fatal,
            c"function->has_context()"
        );
        let p_1 = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
        DebugScopeIterator::ctor_DirectHandle_JSFunction(
            p_1,
            v8_isolate as *mut crate::src::execution::isolate::Isolate,
            function,
        );
        unique_ptr_ScopeIterator::new_165(p_1 as *mut Self)
    }

    pub unsafe fn CreateForGeneratorObject(
        v8_isolate: *mut Isolate,
        v8_generator: Local<Object>,
    ) -> unique_ptr_ScopeIterator {
        let generator = Handle::<crate::src::objects::objects::Object>::new_T_172::<JSReceiver>(
            Utils::OpenHandle_Object_ptr(Local::<Object>::op_deref(&raw const v8_generator), false),
        );
        let p_1 = rt::operator_new(size_of::<DebugScopeIterator>()) as *mut DebugScopeIterator;
        DebugScopeIterator::ctor_Handle_JSGeneratorObject(
            p_1,
            v8_isolate as *mut crate::src::execution::isolate::Isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<crate::src::objects::objects::Object, JSGeneratorObject>(
                generator,
                SourceLocation::CurrentIfDebug(),
            ),
        );
        unique_ptr_ScopeIterator::new_165(p_1 as *mut Self)
    }
}

impl DebugScopeIterator {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        frame_inspector: *mut FrameInspector,
    ) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = &raw const DebugScopeIterator_VTABLE.0.0.slots as *const rt::Table;
        crate::src::debug::debug_scopes::ScopeIterator::ctor(&raw mut (*this).iterator_, isolate, frame_inspector);
        crate::src::debug::debug_scopes::ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).iterator_, 0);
    }

    pub unsafe fn ctor_DirectHandle_JSFunction(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        function: DirectHandle<JSFunction>,
    ) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = &raw const DebugScopeIterator_VTABLE.0.0.slots as *const rt::Table;
        crate::src::debug::debug_scopes::ScopeIterator::ctor_DirectHandle_JSFunction(
            &raw mut (*this).iterator_,
            isolate,
            function,
        );
        crate::src::debug::debug_scopes::ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).iterator_, 0);
    }

    pub unsafe fn ctor_Handle_JSGeneratorObject(
        this: *mut Self,
        isolate: *mut crate::src::execution::isolate::Isolate,
        generator: Handle<JSGeneratorObject>,
    ) {
        *(this as *mut ScopeIterator) = ScopeIterator::new();
        (*this).base.vptr = &raw const DebugScopeIterator_VTABLE.0.0.slots as *const rt::Table;
        crate::src::debug::debug_scopes::ScopeIterator::ctor_Handle_JSGeneratorObject(
            &raw mut (*this).iterator_,
            isolate,
            generator,
        );
        crate::src::debug::debug_scopes::ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).iterator_, 0);
    }

    pub unsafe fn Done(this: *mut Self) -> bool {
        crate::src::debug::debug_scopes::ScopeIterator::Done(&raw const (*this).iterator_)
    }

    pub unsafe fn Advance(this: *mut Self) {
        crate::src::debug::debug_scopes::ScopeIterator::Next(&raw mut (*this).iterator_);
        crate::src::debug::debug_scopes::ScopeIterator::AdvanceToScopeNumber(&raw mut (*this).iterator_, 0);
    }

    pub unsafe fn GetType(this: *mut Self) -> ScopeIterator_ScopeType {
        crate::src::debug::debug_scopes::ScopeIterator::Type(&raw const (*this).iterator_)
    }

    pub unsafe fn GetObject(this: *mut Self) -> Local<Object> {
        let value = DirectHandle::<JSObject>::internal_new_T_674_f08ef(
            crate::src::debug::debug_scopes::ScopeIterator::ScopeObject(
                &raw mut (*this).iterator_,
                scope_iterator_mode::ALL,
            ),
        );
        Utils::ToLocal_DirectHandle_JSObject(value)
    }

    pub unsafe fn GetScriptId(this: *mut Self) -> i32 {
        Script::id(
            crate::src::debug::debug_scopes::ScopeIterator::GetScript(&raw const (*this).iterator_)
                .op_arrow()
                .internal_op_arrow_const_e867b()
                .op_arrow(),
        )
    }

    pub unsafe fn GetFunctionDebugName(this: *mut Self) -> Local<Value> {
        let name = crate::src::debug::debug_scopes::ScopeIterator::GetFunctionDebugName(&raw const (*this).iterator_);
        Utils::ToLocal_DirectHandle_Object(name)
    }

    pub unsafe fn HasLocationInfo(this: *mut Self) -> bool {
        crate::src::debug::debug_scopes::ScopeIterator::HasPositionInfo(&raw mut (*this).iterator_)
    }

    pub unsafe fn GetStartLocation(this: *mut Self) -> Location {
        crate::src::debug::debug_interface::Script::GetSourceLocation(
            Local::<crate::src::debug::debug_interface::Script>::op_arrow(&ToApiHandle::<
                crate::src::debug::debug_interface::Script,
            >(DirectHandle::<
                crate::src::objects::objects::Object,
            >::new_T_669::<Script>(
                crate::src::debug::debug_scopes::ScopeIterator::GetScript(&raw const (*this).iterator_),
            ))),
            crate::src::debug::debug_scopes::ScopeIterator::start_position(&raw mut (*this).iterator_),
        )
    }

    pub unsafe fn GetEndLocation(this: *mut Self) -> Location {
        crate::src::debug::debug_interface::Script::GetSourceLocation(
            Local::<crate::src::debug::debug_interface::Script>::op_arrow(&ToApiHandle::<
                crate::src::debug::debug_interface::Script,
            >(DirectHandle::<
                crate::src::objects::objects::Object,
            >::new_T_669::<Script>(
                crate::src::debug::debug_scopes::ScopeIterator::GetScript(&raw const (*this).iterator_),
            ))),
            crate::src::debug::debug_scopes::ScopeIterator::end_position(&raw mut (*this).iterator_),
        )
    }

    pub unsafe fn GetVariableInfo(this: *mut Self) -> ScopeIterator_VariableInfo {
        match crate::src::debug::debug_scopes::ScopeIterator::GetVariableInfo(
            &raw const (*this).iterator_,
            scope_iterator_mode::ALL,
        ) {
            scope_iterator_variable_info::kEmpty => {
                return crate::src::debug::debug_interface::scope_iterator_variable_info::kEmpty;
            }
            scope_iterator_variable_info::kAllUnavailable => {
                return crate::src::debug::debug_interface::scope_iterator_variable_info::kAllUnavailable;
            }
            scope_iterator_variable_info::kAvailable => {
                return crate::src::debug::debug_interface::scope_iterator_variable_info::kAvailable;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn SetVariableValue(this: *mut Self, name: Local<String_>, value: Local<Value>) -> bool {
        crate::src::debug::debug_scopes::ScopeIterator::SetVariableValue(
            &raw mut (*this).iterator_,
            Utils::OpenHandle_String__ptr(Local::<String_>::op_deref(&raw const name), false),
            Utils::OpenDirectHandle_Data_ptr(Local::<Value>::op_deref(&raw const value) as *const Data, false),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeIterator {
    pub base: ScopeIterator,
    pub iterator_: crate::src::debug::debug_scopes::ScopeIterator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugScopeIterator_vtable {
    pub destroy: unsafe fn(*mut DebugScopeIterator),
    pub delete: unsafe fn(*mut DebugScopeIterator),
    pub Done: unsafe fn(*mut DebugScopeIterator) -> bool,
    pub Advance: unsafe fn(*mut DebugScopeIterator),
    pub GetType: unsafe fn(*mut DebugScopeIterator) -> ScopeIterator_ScopeType,
    pub GetObject: unsafe fn(*mut DebugScopeIterator) -> Local<Object>,
    pub GetFunctionDebugName: unsafe fn(*mut DebugScopeIterator) -> Local<Value>,
    pub GetScriptId: unsafe fn(*mut DebugScopeIterator) -> i32,
    pub HasLocationInfo: unsafe fn(*mut DebugScopeIterator) -> bool,
    pub GetStartLocation: unsafe fn(*mut DebugScopeIterator) -> Location,
    pub GetEndLocation: unsafe fn(*mut DebugScopeIterator) -> Location,
    pub GetVariableInfo: unsafe fn(*mut DebugScopeIterator) -> ScopeIterator_VariableInfo,
    pub SetVariableValue: unsafe fn(*mut DebugScopeIterator, usize, usize) -> bool,
}

pub static DebugScopeIterator_VTABLE: rt::Const<(rt::VTable<DebugScopeIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DebugScopeIterator_vtable {
            destroy: DebugScopeIterator::dtor,
            delete: |p0| unsafe {
                DebugScopeIterator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Done: DebugScopeIterator::Done,
            Advance: DebugScopeIterator::Advance,
            GetType: DebugScopeIterator::GetType,
            GetObject: DebugScopeIterator::GetObject,
            GetFunctionDebugName: DebugScopeIterator::GetFunctionDebugName,
            GetScriptId: DebugScopeIterator::GetScriptId,
            HasLocationInfo: DebugScopeIterator::HasLocationInfo,
            GetStartLocation: DebugScopeIterator::GetStartLocation,
            GetEndLocation: DebugScopeIterator::GetEndLocation,
            GetVariableInfo: DebugScopeIterator::GetVariableInfo,
            SetVariableValue: |p0, p1, p2| unsafe {
                DebugScopeIterator::SetVariableValue(p0, rt::same_bytes(p1), rt::same_bytes(p2))
            },
        },
    },));

impl DebugScopeIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        crate::src::debug::debug_scopes::ScopeIterator::dtor(&raw mut (*this).iterator_);
        ScopeIterator::dtor(this as *mut ScopeIterator);
    }
}
