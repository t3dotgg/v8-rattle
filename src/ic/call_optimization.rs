// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/call-optimization.cc, src/ic/call-optimization.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle, Handle, direct_handle_T_LocalIsolate_ptr_145, handle_T_LocalIsolate_ptr_77,
    internal_direct_handle_T_Isolate_ptr_140_6c2a3, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, IsFunctionTemplateInfo, IsJSFunction, IsJSObject};
use crate::src::objects::instance_type::{IsJSGlobalProxyMap, IsJSObjectMap};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::{IsNull, IsNull_Tagged_HeapObject, IsUndefined_Tagged_HeapObject};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl CallOptimization {
    pub unsafe fn ctor_Isolate(this: *mut Self, isolate: *mut Isolate, function: Handle<Object>) {
        (*this).constant_function_ = Handle::<JSFunction>::new();
        (*this).expected_receiver_type_ = Handle::<FunctionTemplateInfo>::new();
        (*this).api_call_info_ = Handle::<FunctionTemplateInfo>::new();
        (*this).is_simple_api_call_ = false;
        (*this).accept_any_receiver_ = false;
        if IsJSFunction(function.internal_op_deref_const_2e33d()) {
            Self::Initialize_Isolate(
                this,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
                    function,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else if IsFunctionTemplateInfo(function.internal_op_deref_const_2e33d()) {
            Self::Initialize_Isolate_Handle_FunctionTemplateInfo(
                this,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, FunctionTemplateInfo>(
                    function,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }

    pub unsafe fn ctor_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, function: Handle<Object>) {
        (*this).constant_function_ = Handle::<JSFunction>::new();
        (*this).expected_receiver_type_ = Handle::<FunctionTemplateInfo>::new();
        (*this).api_call_info_ = Handle::<FunctionTemplateInfo>::new();
        (*this).is_simple_api_call_ = false;
        (*this).accept_any_receiver_ = false;
        if IsJSFunction(function.internal_op_deref_const_2e33d()) {
            Self::Initialize_LocalIsolate(
                this,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, JSFunction>(
                    function,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        } else if IsFunctionTemplateInfo(function.internal_op_deref_const_2e33d()) {
            Self::Initialize_LocalIsolate_Handle_FunctionTemplateInfo(
                this,
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<Object, FunctionTemplateInfo>(
                    function,
                    SourceLocation::CurrentIfDebug(),
                ),
            );
        }
    }

    /// Gets accessor context by given holder map via holder's constructor.
    /// If the holder is a remote object returns empty optional.
    /// This method must not be called for holder maps with null constructor
    /// because they can't be holders for lazy accessor pairs anyway.
    pub unsafe fn GetAccessorContext(
        this: *const Self,
        holder_map: internal_Tagged_c3d49<Map>,
    ) -> __Cr_optional_15d95<internal_Tagged_c3d49<NativeContext>> {
        if Self::is_constant_call(this) {
            return __Cr_optional_15d95::<internal_Tagged_c3d49<NativeContext>>::__Cr_new_T_389_124fd(
                JSFunction::native_context((*this).constant_function_.internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        let maybe_native_context =
            Map::native_context_or_null(HeapObject::map(holder_map.op_arrow() as *const HeapObject).op_arrow());
        if IsNull(maybe_native_context) {
            // The holder is a remote object which doesn't have a creation context.
            return __Cr_optional_15d95::<internal_Tagged_c3d49<NativeContext>>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<internal_Tagged_c3d49<NativeContext>>::__Cr_new_T_389_124fd(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<NativeContext>(
                maybe_native_context,
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }

    /// Return true if the accessor context for given holder doesn't match
    /// given native context of if the holder is a remote object.
    pub unsafe fn IsCrossContextLazyAccessorPair(
        this: *const Self,
        native_context: internal_Tagged_c3d49<NativeContext>,
        holder_map: internal_Tagged_c3d49<Map>,
    ) -> bool {
        if Self::is_constant_call(this) {
            return false;
        }
        let mut maybe_context = Self::GetAccessorContext(this, holder_map);
        if !maybe_context.base.base.base.base.base.__Cr_has_value_const_bef97() {
            // The holder is a remote object which doesn't have a creation context.
            return true;
        }
        native_context.base.base.op_ne::<1>(
            (*__Cr_optional_15d95::<internal_Tagged_c3d49<NativeContext>>::__Cr_value_f7c19(&raw mut maybe_context))
                .base
                .base,
        )
    }

    pub unsafe fn LookupHolderOfExpectedType_Isolate(
        this: *const Self,
        isolate: *mut Isolate,
        mut object_map: DirectHandle<Map>,
        holder_lookup: *mut CallOptimization_HolderLookup,
    ) -> Handle<JSObject> {
        if !IsJSObjectMap(object_map.internal_op_deref_const_6bcd5()) {
            *holder_lookup = Self::kHolderNotFound;
            return Handle::<JSObject>::null();
        }
        if (*this).expected_receiver_type_.base.is_null()
            || FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.internal_op_arrow_const_e867b().op_arrow(),
                object_map.internal_op_deref_const_6bcd5(),
            )
        {
            *holder_lookup = Self::kHolderIsReceiver;
            return Handle::<JSObject>::null();
        }
        if IsJSGlobalProxyMap(object_map.internal_op_deref_const_6bcd5())
            && !IsNull_Tagged_HeapObject(
                Map::prototype(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            )
        {
            let raw_prototype =
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                    Map::prototype(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
            let prototype = Handle::<JSObject>::internal_new_T_Isolate_ptr_8d6f3(raw_prototype, isolate);
            object_map = internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Map>(
                HeapObject::map(prototype.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                isolate,
            );
            if FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.internal_op_arrow_const_e867b().op_arrow(),
                object_map.internal_op_deref_const_6bcd5(),
            ) {
                *holder_lookup = Self::kHolderFound;
                return prototype;
            }
        }
        *holder_lookup = Self::kHolderNotFound;
        Handle::<JSObject>::null()
    }

    pub unsafe fn LookupHolderOfExpectedType_LocalIsolate(
        this: *const Self,
        isolate: *mut LocalIsolate,
        mut object_map: DirectHandle<Map>,
        holder_lookup: *mut CallOptimization_HolderLookup,
    ) -> Handle<JSObject> {
        if !IsJSObjectMap(object_map.internal_op_deref_const_6bcd5()) {
            *holder_lookup = Self::kHolderNotFound;
            return Handle::<JSObject>::null();
        }
        if (*this).expected_receiver_type_.base.is_null()
            || FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.internal_op_arrow_const_e867b().op_arrow(),
                object_map.internal_op_deref_const_6bcd5(),
            )
        {
            *holder_lookup = Self::kHolderIsReceiver;
            return Handle::<JSObject>::null();
        }
        if IsJSGlobalProxyMap(object_map.internal_op_deref_const_6bcd5())
            && !IsNull_Tagged_HeapObject(
                Map::prototype(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
            )
        {
            let raw_prototype =
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSObject>(
                    Map::prototype(object_map.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                );
            let prototype = Handle::<JSObject>::new_T_LocalIsolate_ptr(raw_prototype, isolate);
            object_map = direct_handle_T_LocalIsolate_ptr_145::<Map>(
                HeapObject::map(prototype.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                isolate,
            );
            if FunctionTemplateInfo::IsTemplateFor(
                (*this).expected_receiver_type_.internal_op_arrow_const_e867b().op_arrow(),
                object_map.internal_op_deref_const_6bcd5(),
            ) {
                *holder_lookup = Self::kHolderFound;
                return prototype;
            }
        }
        *holder_lookup = Self::kHolderNotFound;
        Handle::<JSObject>::null()
    }

    pub unsafe fn IsCompatibleReceiverMap(
        this: *const Self,
        api_holder: DirectHandle<JSObject>,
        holder: Handle<JSObject>,
        holder_lookup: CallOptimization_HolderLookup,
    ) -> bool {
        match holder_lookup {
            Self::kHolderNotFound => return false,
            Self::kHolderIsReceiver => return true,
            Self::kHolderFound => {
                if api_holder.is_identical_to::<JSObject>(holder) {
                    return true;
                }
                // Check if holder is in prototype chain of api_holder.
                let mut object = api_holder.internal_op_deref_const_6bcd5();
                loop {
                    let prototype = Tagged_Object::new_TaggedImpl_1_usize(
                        Map::prototype(HeapObject::map(object.op_arrow() as *const HeapObject).op_arrow()).base.base,
                    );
                    if !IsJSObject(prototype) {
                        return false;
                    }
                    if prototype.base.op_eq::<1>(holder.internal_op_deref_const_a21ff().base.base) {
                        return true;
                    }
                    object = internal_Cast_Tagged_Object_SourceLocation_520_19179::<JSObject>(
                        prototype,
                        SourceLocation::CurrentIfDebug(),
                    );
                }
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Initialize_Isolate_Handle_FunctionTemplateInfo(
        this: *mut Self,
        isolate: *mut Isolate,
        function_template_info: Handle<FunctionTemplateInfo>,
    ) {
        if !FunctionTemplateInfo::has_callback::<Isolate>(
            function_template_info.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ) {
            return;
        }
        (*this).api_call_info_ = function_template_info;
        let signature =
            FunctionTemplateInfo::signature(function_template_info.internal_op_arrow_const_e867b().op_arrow()).base;
        if !IsUndefined_Tagged_HeapObject(signature) {
            (*this).expected_receiver_type_ = internal_handle_T_Isolate_ptr_72_3c72b::<FunctionTemplateInfo>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    signature,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        (*this).is_simple_api_call_ = true;
        (*this).accept_any_receiver_ = FunctionTemplateInfo::accept_any_receiver(
            function_template_info.internal_op_arrow_const_e867b().op_arrow(),
        );
    }

    pub unsafe fn Initialize_LocalIsolate_Handle_FunctionTemplateInfo(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function_template_info: Handle<FunctionTemplateInfo>,
    ) {
        if !FunctionTemplateInfo::has_callback::<LocalIsolate>(
            function_template_info.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
        ) {
            return;
        }
        (*this).api_call_info_ = function_template_info;
        let signature =
            FunctionTemplateInfo::signature(function_template_info.internal_op_arrow_const_e867b().op_arrow()).base;
        if !IsUndefined_Tagged_HeapObject(signature) {
            (*this).expected_receiver_type_ = handle_T_LocalIsolate_ptr_77::<FunctionTemplateInfo>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FunctionTemplateInfo>(
                    signature,
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            );
        }
        (*this).is_simple_api_call_ = true;
        (*this).accept_any_receiver_ = FunctionTemplateInfo::accept_any_receiver(
            function_template_info.internal_op_arrow_const_e867b().op_arrow(),
        );
    }

    pub unsafe fn Initialize_Isolate(this: *mut Self, isolate: *mut Isolate, function: Handle<JSFunction>) {
        if function.base.is_null()
            || !JSFunction::is_compiled(
                function.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            )
        {
            return;
        }
        (*this).constant_function_ = function;
        Self::AnalyzePossibleApiFunction_Isolate(
            this,
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
        );
    }

    pub unsafe fn Initialize_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, function: Handle<JSFunction>) {
        if function.base.is_null()
            || !JSFunction::is_compiled(
                function.internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_LocalIsolate(isolate),
            )
        {
            return;
        }
        (*this).constant_function_ = function;
        Self::AnalyzePossibleApiFunction_LocalIsolate(
            this,
            isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(function),
        );
    }

    /// Determines whether the given function can be called using the
    /// fast api call builtin.
    pub unsafe fn AnalyzePossibleApiFunction_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        function: DirectHandle<JSFunction>,
    ) {
        if !SharedFunctionInfo::IsApiFunction(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            return;
        }
        let function_template_info = Handle::<FunctionTemplateInfo>::internal_new_T_Isolate_ptr_8d6f3(
            SharedFunctionInfo::api_func_data(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        );
        Self::Initialize_Isolate_Handle_FunctionTemplateInfo(this, isolate, function_template_info);
    }

    pub unsafe fn AnalyzePossibleApiFunction_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        function: DirectHandle<JSFunction>,
    ) {
        if !SharedFunctionInfo::IsApiFunction(
            JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
        ) {
            return;
        }
        let function_template_info = Handle::<FunctionTemplateInfo>::new_T_LocalIsolate_ptr(
            SharedFunctionInfo::api_func_data(
                JSFunction::shared(function.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow(),
            ),
            isolate,
        );
        Self::Initialize_LocalIsolate_Handle_FunctionTemplateInfo(this, isolate, function_template_info);
    }
}

/// Holds information about possible function call optimizations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOptimization {
    pub constant_function_: Handle<JSFunction>,
    pub expected_receiver_type_: Handle<FunctionTemplateInfo>,
    pub api_call_info_: Handle<FunctionTemplateInfo>,
    /// TODO(gsathya): Change these to be a bitfield and do a single fast check
    /// rather than two checks.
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
    pub unsafe fn api_call_info(this: *const Self) -> DirectHandle<FunctionTemplateInfo> {
        DirectHandle::<FunctionTemplateInfo>::internal_new_T_674_f08ef((*this).api_call_info_)
    }
}

pub type CallOptimization_HolderLookup = u32;
impl CallOptimization {
    pub const kHolderNotFound: CallOptimization_HolderLookup = 0;
    pub const kHolderIsReceiver: CallOptimization_HolderLookup = 1;
    pub const kHolderFound: CallOptimization_HolderLookup = 2;
}
