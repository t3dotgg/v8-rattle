// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-arguments-inl.h, src/api/api-arguments.cc, src/api/api-arguments.h

use crate::include::v8_container::Array;
use crate::include::v8_exception::exception_context;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::Internals;
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_38e2d};
use crate::include::v8_object::{None_, PropertyDescriptor};
use crate::include::v8_primitive::Integer;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{Intercepted, intercepted};
use crate::include::v8_value::Value;
use crate::src::api::api::Utils;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_d7631};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{InterceptorResult, interceptor_result};
use crate::src::debug::debug::Debug;
use crate::src::execution::frame_constants::BuiltinExitFrameConstants;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::handles::handles::{
    DirectHandle, DirectHandle_JSObjectOrUndefined, Handle, internal_handle_T_Isolate_ptr_72_3c72b,
};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{ACCESSOR_GETTER, ACCESSOR_SETTER, Object, Relocatable};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::oddball_predicates::IsTrue_Tagged_HeapObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_351e1, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl PropertyCallbackArguments {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn GetReturnValue<T: Copy>(this: *const Self) -> Handle<T> {
        // Check the ReturnValue.
        let slot = Self::slot_at(this, Self::kReturnValueIndex);
        internal_Cast_T_SourceLocation_520_d4b93::<Object, T>(
            Handle::<Object>::new_usize_ptr(slot.base.location()),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// TODO(ishell): cleanup this hack by embedding the PropertyCallbackInfo
    /// into PropertyCallbackArguments object.
    #[inline]
    pub unsafe fn GetPropertyCallbackInfo<T: Copy>(this: *mut Self) -> *const PropertyCallbackInfo<T> {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo<T>
    }

    /// Returns InterceptorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetInterceptorInfo<T: Copy>(info: *const PropertyCallbackInfo<T>) -> DirectHandle<InterceptorInfo> {
        internal_Cast_T_SourceLocation_520_cef79::<Object, InterceptorInfo>(
            DirectHandle::<Object>::FromSlot(
                (&raw mut (*(info as *mut PropertyCallbackInfo<T>)).args_ as *mut usize)
                    .offset(Self::kCallbackInfoIndex as isize),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Returns whether given v8::PropertyCallbackInfo<T> object is named/indexed.
    #[inline]
    pub unsafe fn IsNamed<T: Copy, const N: u32>(info: *const PropertyCallbackInfo<T>) -> bool {
        PropertyCallbackInfo::<T>::IsNamed::<N>(info)
    }

    /// Returns property name stored in v8::PropertyCallbackInfo<T> (for named
    /// accessors/interceptors).
    #[inline]
    pub unsafe fn GetPropertyName<T: Copy>(info: *const PropertyCallbackInfo<T>) -> DirectHandle<Name> {
        internal_Cast_T_SourceLocation_520_cef79::<Object, Name>(
            DirectHandle::<Object>::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo<T>)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Returns true if it's an arguments object for named callback, otherwise
    /// it's one for an indexed callback.
    #[inline]
    pub unsafe fn is_named(this: *const Self) -> bool {
        let frame_type = Smi::ToInt(Tagged_Object::new_usize((*this).values_[2]));
        frame_type == StackFrame::API_NAMED_ACCESSOR_EXIT as i32
    }

    /// Set property key and a respective frame type (named vs. indexed).
    #[inline]
    pub unsafe fn set_property_key_Tagged_Name(this: *mut Self, name: internal_Tagged_c3d49<Name>) {
        (*this).values_[0] = HeapObject::ptr(name.op_arrow() as *const HeapObject);
        (*this).values_[2] = Smi::FromInt(StackFrame::API_NAMED_ACCESSOR_EXIT as i32).base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_key(this: *mut Self, index: u32) {
        (*this).values_[0] = index as usize;
        (*this).values_[2] = Smi::FromInt(StackFrame::API_INDEXED_ACCESSOR_EXIT as i32).base.ptr();
    }

    #[inline]
    pub unsafe fn holder(this: *const Self) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::FromSlot(
            Self::slot_at(this, PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex as i32)
                .base
                .location(),
        )
    }
}

impl FunctionCallbackArguments {
    /// Arguments for [[Call]] operation.
    #[inline]
    pub unsafe fn ctor_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        receiver: Tagged_Object,
        args: base_Vector_d161b<usize>,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).values_);
        Self::Initialize_0_usize(
            this,
            isolate,
            target,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            receiver,
            args,
        );
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        receiver: Tagged_Object,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).values_);
        Self::Initialize_0_DirectHandle_Object(
            this,
            isolate,
            target,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            receiver,
            args,
        );
    }

    /// Arguments for [[Construct]] operation.
    #[inline]
    pub unsafe fn ctor_usize_Tagged_HeapObject(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_HeapObject,
        receiver: Tagged_Object,
        args: base_Vector_d161b<usize>,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).values_);
        Self::Initialize_1_usize(
            this,
            isolate,
            target,
            Tagged_Object::new_TaggedImpl_1_usize(new_target.base),
            receiver,
            args,
        );
    }

    #[inline]
    pub unsafe fn ctor_DirectHandle_Object_Tagged_HeapObject(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_HeapObject,
        receiver: Tagged_Object,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        <base_SmallVector_fb147<usize, 16>>::ctor::<{ base_kInlineSize_d7631 }>(&raw mut (*this).values_);
        Self::Initialize_1_DirectHandle_Object(
            this,
            isolate,
            target,
            Tagged_Object::new_TaggedImpl_1_usize(new_target.base),
            receiver,
            args,
        );
    }

    #[inline]
    pub unsafe fn Initialize_0_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: base_Vector_d161b<usize>,
    ) {
        let argc = args.size() as u32;
        <base_SmallVector_fb147<usize, 16>>::base_resize_usize_94971(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as u32)
                as usize,
        );
        let values = <base_SmallVector_fb147<usize, 16>>::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as isize) = 0;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgcIndex as isize) =
            argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CALLBACK_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex as isize) =
            target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex as isize) =
            isolate as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kContextIndex as isize) =
            Isolate::context(isolate).base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex as isize) =
            receiver.base.ptr();
        for i in 0..argc {
            *values.offset(
                (FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex as u32)
                    .wrapping_add(i) as isize,
            ) = *args.op_index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn Initialize_0_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) {
        let argc = args.size() as u32;
        <base_SmallVector_fb147<usize, 16>>::base_resize_usize_94971(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as u32)
                as usize,
        );
        let values = <base_SmallVector_fb147<usize, 16>>::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as isize) = 0;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgcIndex as isize) =
            argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CALLBACK_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex as isize) =
            target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex as isize) =
            isolate as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kContextIndex as isize) =
            Isolate::context(isolate).base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex as isize) =
            receiver.base.ptr();
        for i in 0..argc {
            *values.offset(
                (FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex as u32)
                    .wrapping_add(i) as isize,
            ) = (*args.op_index(i as usize)).internal_op_deref_const_1a7e3().base.ptr();
        }
    }

    #[inline]
    pub unsafe fn Initialize_1_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: base_Vector_d161b<usize>,
    ) {
        let argc = args.size() as u32;
        <base_SmallVector_fb147<usize, 16>>::base_resize_usize_94971(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as u32)
                as usize,
        );
        let values = <base_SmallVector_fb147<usize, 16>>::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as isize) =
            new_target.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgcIndex as isize) =
            argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CONSTRUCT_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex as isize) =
            target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex as isize) =
            isolate as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kContextIndex as isize) =
            Isolate::context(isolate).base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex as isize) =
            receiver.base.ptr();
        for i in 0..argc {
            *values.offset(
                (FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex as u32)
                    .wrapping_add(i) as isize,
            ) = *args.op_index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn Initialize_1_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        target: internal_Tagged_c3d49<FunctionTemplateInfo>,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: base_Vector_d161b<DirectHandle<Object>>,
    ) {
        let argc = args.size() as u32;
        <base_SmallVector_fb147<usize, 16>>::base_resize_usize_94971(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as u32)
                as usize,
        );
        let values = <base_SmallVector_fb147<usize, 16>>::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as isize) =
            new_target.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kArgcIndex as isize) =
            argc as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CONSTRUCT_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex as isize) =
            target.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex as isize) =
            isolate as usize;
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kContextIndex as isize) =
            Isolate::context(isolate).base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex as isize) =
            receiver.base.ptr();
        for i in 0..argc {
            *values.offset(
                (FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex as u32)
                    .wrapping_add(i) as isize,
            ) = (*args.op_index(i as usize)).internal_op_deref_const_1a7e3().base.ptr();
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        <base_SmallVector_fb147<usize, 16>>::base_dtor_3888b(&raw mut (*this).values_);
        Relocatable::dtor(this as *mut Relocatable);
    }

    /// Performs [[Call]] of [[Construct]] operation for a given function
    /// and new_target.
    /// Exception is supposed to be checked by the caller.
    /// It explicitly returns raw value in order to enforce the caller to create
    /// a handle if necessary.
    #[inline]
    pub unsafe fn CallOrConstruct(
        this: *mut Self,
        isolate: *mut Isolate,
        function: internal_Tagged_c3d49<FunctionTemplateInfo>,
        is_construct: bool,
    ) -> internal_Tagged_351e1<JSAny, Tagged_Object> {
        let f: Option<unsafe fn(*const FunctionCallbackInfo<Value>)> = rt::fn_from_address(
            FunctionTemplateInfo::callback(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForCallback(
                Isolate::debug(isolate),
                internal_handle_T_Isolate_ptr_72_3c72b::<FunctionTemplateInfo>(function, isolate),
            )
        {
            return internal_Tagged_351e1::<JSAny, Tagged_Object>::internal_new_1607f();
        }
        // v8::FunctionCallbackInfo structure might start at different positions in
        // values_ array depending on whether it's a construct call or not.
        let info = Self::slot_at(this, 0).base.location() as *mut FunctionCallbackInfo<Value>;
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            if is_construct { exception_context::kConstructor } else { exception_context::kOperation },
            info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(info);
        let result = Self::slot_at(
            this,
            FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex as u32,
        )
        .op_deref();
        internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<JSAny>(result, SourceLocation::CurrentIfDebug())
    }
}

impl PropertyCallbackArguments {
    /// This constructor leaves kPropertyKeyIndex, kReturnValueIndex and
    /// kCallbackInfoIndex slots uninitialized in order to let them be
    /// initialized by the subsequent CallXXX(..) and avoid double initialization.
    /// As a consequence, there must be no GC call between this constructor and
    /// CallXXX(..). In debug mode these slots are zapped, so GC should be able
    /// to detect misuse of this object.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, holder: internal_Tagged_c3d49<JSObject>) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const PropertyCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        Self::Initialize(this, isolate, holder);
    }

    #[inline]
    pub unsafe fn ctor_Maybe_ShouldThrow(
        this: *mut Self,
        isolate: *mut Isolate,
        holder: internal_Tagged_c3d49<JSObject>,
        should_throw: Maybe<u32>,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const PropertyCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        Self::Initialize(this, isolate, holder);
        let mut value = Internals::kInferShouldThrowMode;
        if should_throw.v8_IsJust_const_90e4f() {
            value = Maybe::<u32>::v8_FromJust_const_fc48b(&raw const should_throw) as i32;
        }
        Self::slot_at(
            this,
            PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kShouldThrowOnErrorIndex as i32,
        )
        .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base));
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, holder: internal_Tagged_c3d49<JSObject>) {
        (*this).values_[5] = isolate as usize;
        (*this).values_[8] = holder.base.base.ptr();
        // Make sure the Isolate slot is safe to visit by GC (Isolate pointer
        // is guaranteed to be page aligned).
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Relocatable::dtor(this as *mut Relocatable); }

    /// Converts the result of Setter/Definer/Deleter interceptor callback to
    /// Maybe<InterceptorResult>.
    /// Currently, in certain scenarios the actual boolean result returned by
    /// the Setter/Definer operation is ignored and thus we don't need to process
    /// the actual return value.
    #[inline]
    pub unsafe fn GetBooleanReturnValue(
        this: *mut Self,
        isolate: *mut Isolate,
        intercepted: Intercepted,
        callback_kind_for_error_message: *const i8,
        ignore_return_value: bool,
    ) -> Maybe<i32> {
        if Isolate::has_exception(isolate) {
            // TODO(ishell, 328490288): fix Node.js which has Setter/Definer
            // interceptor callbacks not returning v8::Intercepted::kYes on exceptions.
            return v8_Nothing_135_38e2d();
        }
        if intercepted == intercepted::kNo {
            // Not intercepted, there must be no side effects including exceptions.
            return v8_Just_T_148_b0ff5::<InterceptorResult>(interceptor_result::kNotIntercepted);
        }
        if ignore_return_value {
            return v8_Just_T_148_b0ff5::<InterceptorResult>(interceptor_result::kTrue);
        }
        let result =
            IsTrue_Tagged_HeapObject(Self::GetReturnValue::<Boolean>(this).internal_op_deref_const_a21ff().base);
        v8_Just_T_148_b0ff5::<InterceptorResult>(if result {
            interceptor_result::kTrue
        } else {
            interceptor_result::kFalse
        })
    }

    // -------------------------------------------------------------------------
    // Named Interceptor callbacks.

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn CallNamedEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle_JSObjectOrUndefined {
        Self::CallPropertyEnumerator(this, isolate, interceptor)
    }

    // -------------------------------------------------------------------------
    // Named Interceptor Callbacks

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn CallNamedQuery(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<Object> {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(None_ as i32).base));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Integer>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_query(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::<Object>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Integer>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedQuery,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle::<Object>::new();
        }
        DirectHandle::<Object>::internal_new_T_674_f08ef(Self::GetReturnValue::<Object>(this))
    }

    #[inline]
    pub unsafe fn CallNamedGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_getter(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedGetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle::<JSAny>::new();
        }
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(Self::GetReturnValue::<JSAny>(this))
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn CallNamedDescriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Handle<JSAny> {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_descriptor(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDescriptor,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return Handle::<JSAny>::new();
        }
        Self::GetReturnValue::<JSAny>(this)
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using GetBooleanReturnValue(..).
    #[inline]
    pub unsafe fn CallNamedSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(usize, usize, *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::named_setter(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedSetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(
            rt::same_bytes(Utils::ToLocal(name)),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)),
            callback_info,
        );
        intercepted
    }

    #[inline]
    pub unsafe fn CallNamedDefiner(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(
                usize,
                *const PropertyDescriptor,
                *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>,
            ) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::named_definer(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDefiner,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), desc, callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallNamedDeleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        name: DirectHandle<Name>,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(usize, *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::named_deleter(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDeleter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        intercepted
    }

    // -------------------------------------------------------------------------
    // Indexed Interceptor callbacks.

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn CallIndexedEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle_JSObjectOrUndefined {
        Self::CallPropertyEnumerator(this, isolate, interceptor)
    }

    // -------------------------------------------------------------------------
    // Indexed Interceptor Callbacks

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    /// TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn CallIndexedQuery(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<Object> {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(None_ as i32).base));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Integer>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_query(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::<Object>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Integer>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedQuery,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle::<Object>::new();
        }
        DirectHandle::<Object>::internal_new_T_674_f08ef(Self::GetReturnValue::<Object>(this))
    }

    #[inline]
    pub unsafe fn CallIndexedGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_getter(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedGetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle::<JSAny>::new();
        }
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(Self::GetReturnValue::<JSAny>(this))
    }

    /// Empty handle means that the request was not intercepted.
    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn CallIndexedDescriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Handle<JSAny> {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo<Value>) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_descriptor(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDescriptor,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return Handle::<JSAny>::new();
        }
        Self::GetReturnValue::<JSAny>(this)
    }

    /// Calls Setter/Definer/Deleter callback and returns whether the request
    /// was intercepted.
    /// Pending exception handling and interpretation of the result should be
    /// done by the caller using GetBooleanReturnValue(..).
    #[inline]
    pub unsafe fn CallIndexedSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        value: DirectHandle<Object>,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(u32, usize, *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::indexed_setter(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedSetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted =
            rt::known(f)(index, rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)), callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallIndexedDefiner(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(
                u32,
                *const PropertyDescriptor,
                *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>,
            ) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::indexed_definer(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        let has_side_effects = DirectHandle::<InterceptorInfo>::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDefiner,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(index, desc, callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallIndexedDeleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        index: u32,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<
            unsafe fn(u32, *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>) -> Intercepted,
        > = rt::fn_from_address(InterceptorInfo::indexed_deleter(
            interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDeleter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        intercepted
    }

    /// Returns JSArray-like object with property names or undefined.
    #[inline]
    pub unsafe fn CallPropertyEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle_JSObjectOrUndefined {
        // Named and indexed enumerator callbacks have same signatures.
        // The actual property key is not relevant for this callback.
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        // Enumerator callback's return value is initialized with undefined even
        // though it's supposed to return v8::Array.
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        // TODO(ishell): consider making it return v8::Intercepted to indicate
        // whether the result was set or not.
        let f: Option<unsafe fn(*const PropertyCallbackInfo<Array>)> =
            if InterceptorInfo::is_named(interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
                rt::fn_from_address(InterceptorInfo::named_enumerator(
                    interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ))
            } else {
                rt::fn_from_address(InterceptorInfo::indexed_enumerator(
                    interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    IsolateForSandbox::new_Isolate(isolate),
                ))
            };
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_JSObjectOrUndefined::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Array>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedEnumerator,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(callback_info);
        let result = DirectHandle::<JSAny>::internal_new_T_674_f08ef(Self::GetReturnValue::<JSAny>(this));
        internal_Cast_T_SourceLocation_520_cef79::<JSAny, internal_Union_e13b5<JSObject, Undefined>>(
            result,
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn CallIndexedIndexOf(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
        value: DirectHandle<Object>,
        start_index: u32,
        end_index: u32,
        in_out_length: *mut u32,
    ) -> u32 {
        // The actual property key is not relevant for this callback.
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        // IndexOf callback doesn't use return value.
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo<()>) -> u32> =
            rt::fn_from_address(InterceptorInfo::indexed_index_of(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return 0;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<()>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kUnknown,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)),
            start_index,
            end_index,
            in_out_length,
            callback_info,
        )
    }

    /// Pending exception handling should be done by the caller.
    #[inline]
    pub unsafe fn CallIndexedIterableToList(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle<InterceptorInfo>,
    ) -> DirectHandle<JSAny> {
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(*const PropertyCallbackInfo<Value>)> =
            rt::fn_from_address(InterceptorInfo::indexed_iterable_to_list(
                interceptor.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kUnknown,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(callback_info);
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(Self::GetReturnValue::<JSAny>(this))
    }

    // -------------------------------------------------------------------------
    // Accessor Callbacks

    // -------------------------------------------------------------------------
    // Accessors

    /// Returns the result of [[Get]] operation or throws an exception.
    /// In case of exception empty handle is returned.
    /// TODO(ishell, 328490288): stop returning empty handles.
    #[inline]
    pub unsafe fn CallAccessorGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
    ) -> DirectHandle<JSAny> {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(accessor_info.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo<Value>)> =
            rt::fn_from_address(AccessorInfo::getter(
                accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForAccessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle::<Object>::new_T_669::<JSObject>(Self::holder(this)),
                ACCESSOR_GETTER,
            )
        {
            return DirectHandle::<JSAny>::new();
        }
        let callback_info = Self::GetPropertyCallbackInfo::<Value>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kAttributeGet,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        DirectHandle::<JSAny>::internal_new_T_674_f08ef(Self::GetReturnValue::<JSAny>(this))
    }

    /// Returns the result of [[Set]] operation or throws an exception.
    #[inline]
    pub unsafe fn CallAccessorSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle<AccessorInfo>,
        name: DirectHandle<Name>,
        value: DirectHandle<Object>,
    ) -> bool {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key_Tagged_Name(this, name.internal_op_deref_const_6bcd5());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(accessor_info.internal_op_deref_const_6bcd5().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        // The actual type of setter callback is either
        // v8::AccessorNameSetterCallback or
        // i::Accessors::AccessorNameBooleanSetterCallback, depending on whether the
        // AccessorInfo was created by the API or internally (see accessors.cc).
        // Here we handle both cases using the AccessorNameSetterCallback signature
        // and checking whether the returned result is set to default value
        // (the undefined value).
        let f: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo<crate::include::v8_primitive::Boolean>)> =
            rt::fn_from_address(AccessorInfo::setter(
                accessor_info.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForAccessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle::<Object>::new_T_669::<JSObject>(Self::holder(this)),
                ACCESSOR_SETTER,
            )
        {
            return false;
        }
        let callback_info = Self::GetPropertyCallbackInfo::<crate::include::v8_primitive::Boolean>(this);
        rt::local!(call_scope, ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kAttributeSet,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(call_scope);
        rt::known(f)(
            rt::same_bytes(Utils::ToLocal(name)),
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)),
            callback_info,
        );
        // Historically, in case of v8::AccessorNameSetterCallback it wasn't allowed
        // to set the result and not setting the result was treated as successful
        // execution.
        // During interceptors Api refactoring it was temporarily allowed to call
        // v8::ReturnValue<void>::Set[NonEmpty](Local<S>) and the result was just
        // converted to v8::Boolean which was then treated as a result of [[Set]].
        // In case of AccessorNameBooleanSetterCallback, the result is always
        // set to v8::Boolean or an exception is be thrown (in which case the
        // result is ignored anyway). So, regardless of whether the signature was
        // v8::AccessorNameSetterCallback or AccessorNameBooleanSetterCallback
        // the result is guaranteed to be v8::Boolean value indicating success or
        // failure.
        let result = DirectHandle::<Boolean>::internal_new_T_674_f08ef(Self::GetReturnValue::<Boolean>(this));
        IsTrue_Tagged_HeapObject(result.internal_op_deref_const_6bcd5().base)
    }
}

impl FunctionCallbackArguments {
    pub unsafe fn IterateInstance(this: *mut Self, v: *mut RootVisitor) {
        // Visit newTargetSlot which is located in the frame.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(
                this,
                FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as u32,
            )),
        );
        // Visit all slots above "pc" in this artificial Api callback frame object.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(
                this,
                FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstApiArgumentIndex as u32,
            )),
            rt::same_bytes(FullObjectSlot::new_usize_ptr(<base_SmallVector_fb147<usize, 16>>::end(
                &raw mut (*this).values_,
            ))),
        );
    }
}

impl PropertyCallbackArguments {
    pub unsafe fn IterateInstance(this: *mut Self, v: *mut RootVisitor) {
        // Visit property key slot for named case (for indexed case it contains
        // raw uint32_t value).
        if Self::is_named(this) {
            ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
                v,
                root::kRelocatable,
                std::ptr::null::<i8>(),
                rt::same_bytes(Self::slot_at(
                    this,
                    PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kPropertyKeyIndex as i32,
                )),
            );
        }
        // It's not necessary to visit the optional part because it doesn't contain
        // tagged values (the kValueIndex slot is used as a handle storage only
        // by CallApiSetter builtin).
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(
                this,
                PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kFirstApiArgumentIndex as i32,
            )),
            rt::same_bytes(Self::slot_at(this, Self::kMandatoryArgsLength)),
        );
    }
}

/// This class also serves as a side effects detection scope (JavaScript code
/// execution). It is used for ensuring correctness of the interceptor callback
/// implementations. The idea is that the interceptor callback that does not
/// intercept an operation must not produce side effects. If the callback
/// signals that it has handled the operation (by either returning a respective
/// result or by throwing an exception) then the AcceptSideEffects() method
/// must be called to "accept" the side effects that have happened during the
/// lifetime of the PropertyCallbackArguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackArguments {
    pub base: Relocatable,
    pub values_: [usize; PropertyCallbackArguments::kFullArgsLength as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackArguments_vtable {
    pub destroy: unsafe fn(*mut PropertyCallbackArguments),
    pub delete: unsafe fn(*mut PropertyCallbackArguments),
    pub IterateInstance: unsafe fn(*mut PropertyCallbackArguments, *mut RootVisitor),
    pub PostGarbageCollection: unsafe fn(*mut PropertyCallbackArguments),
}

impl rt::Destroy for PropertyCallbackArguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut PropertyCallbackArguments) { PropertyCallbackArguments::dtor(this) }
}

pub static PropertyCallbackArguments_VTABLE: rt::Const<(rt::VTable<PropertyCallbackArguments_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyCallbackArguments_vtable {
            destroy: PropertyCallbackArguments::dtor,
            delete: |p0| unsafe {
                PropertyCallbackArguments::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IterateInstance: PropertyCallbackArguments::IterateInstance,
            PostGarbageCollection: |p0| unsafe { Relocatable::PostGarbageCollection(p0 as *mut Relocatable) },
        },
    },));

impl PropertyCallbackArguments {
    pub const kMandatoryArgsLength: i32 =
        PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kMandatoryArgsLength as i32;

    pub const kFullArgsLength: i32 =
        PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kFullArgsLength as i32;

    pub const kCallbackInfoIndex: i32 =
        PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex as i32;

    pub const kReturnValueIndex: i32 =
        PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex as i32;

    pub const kValueIndex: i32 = PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kValueIndex as i32;

    /// Returns AccessorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetAccessorInfo_Value(info: *const PropertyCallbackInfo<Value>) -> DirectHandle<AccessorInfo> {
        internal_Cast_T_SourceLocation_520_cef79::<Object, AccessorInfo>(
            DirectHandle::<Object>::FromSlot(
                (&raw mut (*(info as *mut PropertyCallbackInfo<Value>)).args_ as *mut usize)
                    .offset(Self::kCallbackInfoIndex as isize),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// Returns property index stored in v8::PropertyCallbackInfo<T> (for indexed
    /// interceptors).
    #[inline]
    pub unsafe fn GetPropertyIndex_Value(info: *const PropertyCallbackInfo<Value>) -> u32 {
        (*(info as *mut PropertyCallbackInfo<Value>)).args_[0] as u32
    }

    #[inline]
    pub unsafe fn slot_at(this: *const Self, index: i32) -> FullObjectSlot {
        // This allows index == kFullArgsLength so "one past the end" slots
        // can be retrieved for iterating purposes.
        FullObjectSlot::new_usize_ptr((&raw const (*this).values_ as *const usize).offset(index as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackArguments {
    pub base: Relocatable,
    /// This default size is enough for passing up to 4 JS arguments.
    pub values_: base_SmallVector_fb147<usize, 16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackArguments_vtable {
    pub destroy: unsafe fn(*mut FunctionCallbackArguments),
    pub delete: unsafe fn(*mut FunctionCallbackArguments),
    pub IterateInstance: unsafe fn(*mut FunctionCallbackArguments, *mut RootVisitor),
    pub PostGarbageCollection: unsafe fn(*mut FunctionCallbackArguments),
}

impl rt::Destroy for FunctionCallbackArguments {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionCallbackArguments) { FunctionCallbackArguments::dtor(this) }
}

pub static FunctionCallbackArguments_VTABLE: rt::Const<(rt::VTable<FunctionCallbackArguments_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionCallbackArguments_vtable {
            destroy: FunctionCallbackArguments::dtor,
            delete: |p0| unsafe {
                FunctionCallbackArguments::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            IterateInstance: FunctionCallbackArguments::IterateInstance,
            PostGarbageCollection: |p0| unsafe { Relocatable::PostGarbageCollection(p0 as *mut Relocatable) },
        },
    },));

impl FunctionCallbackArguments {
    pub const kTargetIndex: i32 = FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kTargetIndex;

    pub const kFirstJSArgumentIndex: i32 =
        FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex;

    /// Unofficial way of getting target FunctionTemplateInfo from
    /// v8::FunctionCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetTarget_Value(info: *const FunctionCallbackInfo<Value>) -> Tagged_Object {
        Tagged_Object::new_usize(
            *(&raw mut (*(info as *mut FunctionCallbackInfo<Value>)).values_ as *mut usize)
                .offset(Self::kTargetIndex as isize),
        )
    }

    #[inline]
    pub unsafe fn slot_at(this: *const Self, mut index: u32) -> FullObjectSlot {
        // Shift index to accommodate for unconditionally allocated "optional" part.
        index = index
            .wrapping_add(FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kOptionalArgsLength as u32);
        // This allows index == values_.size() so "one past the end" slots
        // can be retrieved for iterating purposes.
        // Don't use operator[] because it doesn't allow one past end index.
        FullObjectSlot::new_usize_ptr(
            <base_SmallVector_fb147<usize, 16>>::data_const(&raw const (*this).values_).offset(index as isize),
        )
    }
}

const _: () = assert!(BuiltinArguments::kNumExtraArgs == BuiltinExitFrameConstants::kNumExtraArgs);

const _: () =
    assert!(BuiltinArguments::kNumExtraArgsWithReceiver == BuiltinExitFrameConstants::kNumExtraArgsWithReceiver);
