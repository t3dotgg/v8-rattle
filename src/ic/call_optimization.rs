// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/call-optimization.cc, src/ic/call-optimization.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__optional::optional::optional_Tagged_NativeContext;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_FunctionTemplateInfo, DirectHandle_JSFunction, DirectHandle_JSObject, DirectHandle_Map,
    Handle_FunctionTemplateInfo, Handle_JSFunction, Handle_JSObject, Handle_Object, direct_handle_Map,
    direct_handle_Map_LocalIsolate_ptr, handle_FunctionTemplateInfo, handle_FunctionTemplateInfo_LocalIsolate_ptr,
};
use crate::src::objects::casting::{
    Cast_0d39, Cast_26ba, Cast_JSFunction_Object_Handle, Cast_JSObject_JSPrototype_Tagged, Cast_JSObject_Object_Tagged,
    Cast_NativeContext_Object_Tagged,
};
use crate::src::objects::heap_object::{HeapObject, IsFunctionTemplateInfo, IsJSFunction, IsJSObject};
use crate::src::objects::instance_type::{IsJSGlobalProxyMap, IsJSObjectMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::oddball_predicates::{IsNull, IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_Map, Tagged_NativeContext, Tagged_Object};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl CallOptimization {
    pub unsafe fn ctor_Isolate(this: *mut Self, isolate: *mut Isolate, function: Handle_Object) {
        (*this).constant_function_ = Handle_JSFunction::new();
        (*this).expected_receiver_type_ = Handle_FunctionTemplateInfo::new();
        (*this).api_call_info_ = Handle_FunctionTemplateInfo::new();
        (*this).is_simple_api_call_ = false;
        (*this).accept_any_receiver_ = false;
        if IsJSFunction(function.op_deref()) {
            Self::Initialize_Isolate(
                this,
                isolate,
                Cast_JSFunction_Object_Handle(function, SourceLocation::CurrentIfDebug()),
            );
        } else if IsFunctionTemplateInfo(function.op_deref()) {
            Self::Initialize_Isolate_Handle_FunctionTemplateInfo(
                this,
                isolate,
                Cast_0d39(function, SourceLocation::CurrentIfDebug()),
            );
        }
    }

    pub unsafe fn ctor_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, function: Handle_Object) {
        (*this).constant_function_ = Handle_JSFunction::new();
        (*this).expected_receiver_type_ = Handle_FunctionTemplateInfo::new();
        (*this).api_call_info_ = Handle_FunctionTemplateInfo::new();
        (*this).is_simple_api_call_ = false;
        (*this).accept_any_receiver_ = false;
        if IsJSFunction(function.op_deref()) {
            Self::Initialize_LocalIsolate(
                this,
                isolate,
                Cast_JSFunction_Object_Handle(function, SourceLocation::CurrentIfDebug()),
            );
        } else if IsFunctionTemplateInfo(function.op_deref()) {
            Self::Initialize_LocalIsolate_Handle_FunctionTemplateInfo(
                this,
                isolate,
                Cast_0d39(function, SourceLocation::CurrentIfDebug()),
            );
        }
    }

    pub unsafe fn GetAccessorContext(this: *const Self, holder_map: Tagged_Map) -> optional_Tagged_NativeContext {
        if Self::is_constant_call(this) {
            return optional_Tagged_NativeContext::new_Tagged_NativeContext_0(JSFunction::native_context(
                (*this).constant_function_.op_arrow().op_arrow(),
            ));
        }
        let maybe_native_context =
            Map::native_context_or_null(HeapObject::map(holder_map.op_arrow() as *const HeapObject).op_arrow());
        if IsNull(maybe_native_context) {
            // The holder is a remote object which doesn't have a creation context.
            return optional_Tagged_NativeContext::new();
        }
        optional_Tagged_NativeContext::new_Tagged_NativeContext_0(Cast_NativeContext_Object_Tagged(
            maybe_native_context,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn IsCrossContextLazyAccessorPair(
        this: *const Self,
        native_context: Tagged_NativeContext,
        holder_map: Tagged_Map,
    ) -> bool {
        if Self::is_constant_call(this) {
            return false;
        }
        let mut maybe_context = Self::GetAccessorContext(this, holder_map);
        if !maybe_context.base.base.base.base.base.has_value() {
            // The holder is a remote object which doesn't have a creation context.
            return true;
        }
        native_context
            .base
            .base
            .op_ne_1_usize((*optional_Tagged_NativeContext::__Cr_value_58c3c(&raw mut maybe_context)).base.base)
    }

    pub unsafe fn LookupHolderOfExpectedType_Isolate(
        this: *const Self,
        isolate: *mut Isolate,
        mut object_map: DirectHandle_Map,
        holder_lookup: *mut CallOptimization_HolderLookup,
    ) -> Handle_JSObject {
        if !IsJSObjectMap(object_map.op_deref()) {
            *holder_lookup = Self::kHolderNotFound;
            return Handle_JSObject::null();
        }
        if (*this).expected_receiver_type_.base.is_null()
            || FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.op_arrow().op_arrow(),
                object_map.op_deref(),
            )
        {
            *holder_lookup = Self::kHolderIsReceiver;
            return Handle_JSObject::null();
        }
        if IsJSGlobalProxyMap(object_map.op_deref())
            && !IsNull_Tagged_HeapObject(Map::prototype(object_map.op_arrow().op_arrow().op_arrow()).base)
        {
            let raw_prototype = Cast_JSObject_JSPrototype_Tagged(
                Map::prototype(object_map.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let prototype = Handle_JSObject::new_Tagged_JSObject_Isolate_ptr(raw_prototype, isolate);
            object_map =
                direct_handle_Map(HeapObject::map(&raw const (*prototype.op_arrow().op_arrow()).base.base), isolate);
            if FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.op_arrow().op_arrow(),
                object_map.op_deref(),
            ) {
                *holder_lookup = Self::kHolderFound;
                return prototype;
            }
        }
        *holder_lookup = Self::kHolderNotFound;
        Handle_JSObject::null()
    }

    pub unsafe fn LookupHolderOfExpectedType_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
        mut object_map: DirectHandle_Map,
        holder_lookup: *mut CallOptimization_HolderLookup,
    ) -> Handle_JSObject {
        if !IsJSObjectMap(object_map.op_deref()) {
            *holder_lookup = Self::kHolderNotFound;
            return Handle_JSObject::null();
        }
        if (*this).expected_receiver_type_.base.is_null()
            || FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.op_arrow().op_arrow(),
                object_map.op_deref(),
            )
        {
            *holder_lookup = Self::kHolderIsReceiver;
            return Handle_JSObject::null();
        }
        if IsJSGlobalProxyMap(object_map.op_deref())
            && !IsNull_Tagged_HeapObject(Map::prototype(object_map.op_arrow().op_arrow().op_arrow()).base)
        {
            let raw_prototype = Cast_JSObject_JSPrototype_Tagged(
                Map::prototype(object_map.op_arrow().op_arrow().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            );
            let prototype = Handle_JSObject::new_Tagged_JSObject_LocalIsolate_ptr(raw_prototype, isolate);
            object_map = direct_handle_Map_LocalIsolate_ptr(
                HeapObject::map(&raw const (*prototype.op_arrow().op_arrow()).base.base),
                isolate,
            );
            if FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.op_arrow().op_arrow(),
                object_map.op_deref(),
            ) {
                *holder_lookup = Self::kHolderFound;
                return prototype;
            }
        }
        *holder_lookup = Self::kHolderNotFound;
        Handle_JSObject::null()
    }

    pub unsafe fn IsCompatibleReceiverMap(
        this: *const Self,
        api_holder: DirectHandle_JSObject,
        holder: Handle_JSObject,
        holder_lookup: CallOptimization_HolderLookup,
    ) -> bool {
        match holder_lookup {
            Self::kHolderNotFound => return false,
            Self::kHolderIsReceiver => return true,
            Self::kHolderFound => {
                if api_holder.is_identical_to_JSObject(holder) {
                    return true;
                }
                // Check if holder is in prototype chain of api_holder.
                let mut object: Tagged_JSObject = api_holder.op_deref();
                loop {
                    let prototype = Tagged_Object::new_TaggedImpl_1_usize(
                        Map::prototype(HeapObject::map(&raw const (*object.op_arrow()).base.base).op_arrow()).base.base,
                    );
                    if !IsJSObject(prototype) {
                        return false;
                    }
                    if prototype.base.op_eq_1_usize(holder.op_deref().base.base) {
                        return true;
                    }
                    object = Cast_JSObject_Object_Tagged(prototype, SourceLocation::CurrentIfDebug());
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Initialize_Isolate_Handle_FunctionTemplateInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        function_template_info: Handle_FunctionTemplateInfo,
    ) {
        if !FunctionTemplateInfo::has_callback_Isolate(function_template_info.op_arrow().op_arrow(), isolate) {
            return;
        }
        (*this).api_call_info_ = function_template_info;
        let signature = FunctionTemplateInfo::signature(function_template_info.op_arrow().op_arrow()).base;
        if !IsUndefined_Tagged_HeapObject(signature) {
            (*this).expected_receiver_type_ =
                handle_FunctionTemplateInfo(Cast_26ba(signature, SourceLocation::CurrentIfDebug()), isolate);
        }
        (*this).is_simple_api_call_ = true;
        (*this).accept_any_receiver_ =
            FunctionTemplateInfo::accept_any_receiver(function_template_info.op_arrow().op_arrow());
    }

    pub unsafe fn Initialize_LocalIsolate_Handle_FunctionTemplateInfo(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_template_info: Handle_FunctionTemplateInfo,
    ) {
        if !FunctionTemplateInfo::has_callback_LocalIsolate(function_template_info.op_arrow().op_arrow(), isolate) {
            return;
        }
        (*this).api_call_info_ = function_template_info;
        let signature = FunctionTemplateInfo::signature(function_template_info.op_arrow().op_arrow()).base;
        if !IsUndefined_Tagged_HeapObject(signature) {
            (*this).expected_receiver_type_ = handle_FunctionTemplateInfo_LocalIsolate_ptr(
                Cast_26ba(signature, SourceLocation::CurrentIfDebug()),
                isolate,
            );
        }
        (*this).is_simple_api_call_ = true;
        (*this).accept_any_receiver_ =
            FunctionTemplateInfo::accept_any_receiver(function_template_info.op_arrow().op_arrow());
    }

    pub unsafe fn Initialize_Isolate(this: *mut Self, isolate: *mut Isolate, function: Handle_JSFunction) {
        if function.base.is_null()
            || !JSFunction::is_compiled(function.op_arrow().op_arrow(), IsolateForSandbox::new_Isolate(isolate))
        {
            return;
        }
        (*this).constant_function_ = function;
        Self::AnalyzePossibleApiFunction_Isolate(this, isolate, DirectHandle_JSFunction::new_JSFunction(function));
    }

    pub unsafe fn Initialize_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, function: Handle_JSFunction) {
        if function.base.is_null()
            || !JSFunction::is_compiled(function.op_arrow().op_arrow(), IsolateForSandbox::new_LocalIsolate(isolate))
        {
            return;
        }
        (*this).constant_function_ = function;
        Self::AnalyzePossibleApiFunction_LocalIsolate(this, isolate, DirectHandle_JSFunction::new_JSFunction(function));
    }

    pub unsafe fn AnalyzePossibleApiFunction_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        function: DirectHandle_JSFunction,
    ) {
        if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow())
        {
            return;
        }
        let function_template_info = Handle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo_Isolate_ptr(
            SharedFunctionInfo::api_func_data(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        Self::Initialize_Isolate_Handle_FunctionTemplateInfo(this, isolate, function_template_info);
    }

    pub unsafe fn AnalyzePossibleApiFunction_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function: DirectHandle_JSFunction,
    ) {
        if !SharedFunctionInfo::IsApiFunction(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow())
        {
            return;
        }
        let function_template_info = Handle_FunctionTemplateInfo::new_Tagged_FunctionTemplateInfo_LocalIsolate_ptr(
            SharedFunctionInfo::api_func_data(JSFunction::shared(function.op_arrow().op_arrow().op_arrow()).op_arrow()),
            isolate,
        );
        Self::Initialize_LocalIsolate_Handle_FunctionTemplateInfo(this, isolate, function_template_info);
    }
}

// Holds information about possible function call optimizations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOptimization {
    pub constant_function_: Handle_JSFunction,
    pub expected_receiver_type_: Handle_FunctionTemplateInfo,
    pub api_call_info_: Handle_FunctionTemplateInfo,
    // TODO(gsathya): Change these to be a bitfield and do a single fast check
    // rather than two checks.
    pub is_simple_api_call_: bool,
    pub accept_any_receiver_: bool,
}

impl CallOptimization {
    #[inline]
    pub unsafe fn is_constant_call(this: *const Self) -> bool { !(*this).constant_function_.base.is_null() }

    #[inline]
    pub unsafe fn accept_any_receiver(this: *const Self) -> bool { (*this).accept_any_receiver_ }

    #[inline]
    pub unsafe fn requires_signature_check(this: *const Self) -> bool {
        !(*this).expected_receiver_type_.base.is_null()
    }

    #[inline]
    pub unsafe fn is_simple_api_call(this: *const Self) -> bool { (*this).is_simple_api_call_ }

    #[inline]
    pub unsafe fn api_call_info(this: *const Self) -> DirectHandle_FunctionTemplateInfo {
        DirectHandle_FunctionTemplateInfo::new_FunctionTemplateInfo((*this).api_call_info_)
    }
}

pub type CallOptimization_HolderLookup = u32;
impl CallOptimization {
    pub const kHolderNotFound: CallOptimization_HolderLookup = 0;
    pub const kHolderIsReceiver: CallOptimization_HolderLookup = 1;
    pub const kHolderFound: CallOptimization_HolderLookup = 2;
}
