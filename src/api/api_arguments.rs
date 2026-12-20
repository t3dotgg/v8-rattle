// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-arguments-inl.h, src/api/api-arguments.cc, src/api/api-arguments.h

use crate::include::v8_exception::exception_context;
use crate::include::v8_function_callback::{
    FunctionCallbackInfo_Value, PropertyCallbackInfo_Array, PropertyCallbackInfo_Boolean, PropertyCallbackInfo_Integer,
    PropertyCallbackInfo_Value, PropertyCallbackInfo_void,
};
use crate::include::v8_internal::Internals;
use crate::include::v8_maybe::{
    Just_InterceptorResult, Maybe_InterceptorResult, Maybe_ShouldThrow, Nothing_InterceptorResult,
};
use crate::include::v8_object::{None_, PropertyDescriptor};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{Intercepted, intercepted};
use crate::src::api::api::Utils;
use crate::src::base::small_vector::SmallVector_usize_16;
use crate::src::base::vector::{Vector_const_DirectHandle_Object, Vector_const_usize};
use crate::src::common::globals::interceptor_result;
use crate::src::debug::debug::Debug;
use crate::src::execution::frames::StackFrame;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::ExternalCallbackScope;
use crate::src::handles::handles::{
    DirectHandle_AccessorInfo, DirectHandle_Boolean, DirectHandle_InterceptorInfo, DirectHandle_JSAny,
    DirectHandle_JSObject, DirectHandle_JSObjectOrUndefined, DirectHandle_Name, DirectHandle_Object, Handle_Boolean,
    Handle_JSAny, Handle_Object, handle_FunctionTemplateInfo,
};
use crate::src::objects::api_callbacks::{AccessorInfo, InterceptorInfo};
use crate::src::objects::casting::{
    Cast_AccessorInfo_Object_DirectHandle, Cast_Boolean_Object_Handle, Cast_InterceptorInfo_8fde,
    Cast_JSAny_Object_Handle, Cast_JSAny_Object_Tagged, Cast_Name_Object_DirectHandle, Cast_Object_Object_Handle,
    Cast_b84c,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{ACCESSOR_GETTER, ACCESSOR_SETTER, Relocatable};
use crate::src::objects::oddball_predicates::IsTrue_Tagged_HeapObject;
use crate::src::objects::slots::FullObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_FunctionTemplateInfo, Tagged_HeapObject, Tagged_JSAny, Tagged_JSObject, Tagged_Name, Tagged_Object,
};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::visitors::{RootVisitor, RootVisitor_vtable, root};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl PropertyCallbackArguments {
    pub unsafe fn GetReturnValue_Boolean(this: *const Self) -> Handle_Boolean {
        // Check the ReturnValue.
        let slot = Self::slot_at(this, Self::kReturnValueIndex);
        Cast_Boolean_Object_Handle(Handle_Object::new_usize_ptr(slot.base.location()), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn GetReturnValue_Object(this: *const Self) -> Handle_Object {
        // Check the ReturnValue.
        let slot = Self::slot_at(this, Self::kReturnValueIndex);
        Cast_Object_Object_Handle(Handle_Object::new_usize_ptr(slot.base.location()), SourceLocation::CurrentIfDebug())
    }

    pub unsafe fn GetReturnValue_JSAny(this: *const Self) -> Handle_JSAny {
        // Check the ReturnValue.
        let slot = Self::slot_at(this, Self::kReturnValueIndex);
        Cast_JSAny_Object_Handle(Handle_Object::new_usize_ptr(slot.base.location()), SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn is_named(this: *const Self) -> bool {
        let frame_type = Smi::ToInt(Tagged_Object::new_usize((*this).values_[2]));
        frame_type == StackFrame::API_NAMED_ACCESSOR_EXIT as i32
    }

    #[inline]
    pub unsafe fn set_property_key_Tagged_Name(this: *mut Self, name: Tagged_Name) {
        (*this).values_[0] = HeapObject::ptr(&raw const (*name.op_arrow()).base.base);
        (*this).values_[2] = Smi::FromInt(StackFrame::API_NAMED_ACCESSOR_EXIT as i32).base.ptr();
    }

    #[inline]
    pub unsafe fn set_property_key(this: *mut Self, index: u32) {
        (*this).values_[0] = index as usize;
        (*this).values_[2] = Smi::FromInt(StackFrame::API_INDEXED_ACCESSOR_EXIT as i32).base.ptr();
    }

    #[inline]
    pub unsafe fn holder(this: *const Self) -> DirectHandle_JSObject {
        DirectHandle_JSObject::FromSlot(
            Self::slot_at(this, PropertyCallbackInfo_Value::kHolderIndex as i32).base.location(),
        )
    }
}

impl FunctionCallbackArguments {
    #[inline]
    pub unsafe fn ctor_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        target: Tagged_FunctionTemplateInfo,
        receiver: Tagged_Object,
        args: Vector_const_usize,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        SmallVector_usize_16::ctor(&raw mut (*this).values_);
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
        target: Tagged_FunctionTemplateInfo,
        receiver: Tagged_Object,
        args: Vector_const_DirectHandle_Object,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        SmallVector_usize_16::ctor(&raw mut (*this).values_);
        Self::Initialize_0_DirectHandle_Object(
            this,
            isolate,
            target,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::zero().base),
            receiver,
            args,
        );
    }

    #[inline]
    pub unsafe fn ctor_usize_Tagged_HeapObject(
        this: *mut Self,
        isolate: *mut Isolate,
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_HeapObject,
        receiver: Tagged_Object,
        args: Vector_const_usize,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        SmallVector_usize_16::ctor(&raw mut (*this).values_);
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
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_HeapObject,
        receiver: Tagged_Object,
        args: Vector_const_DirectHandle_Object,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        SmallVector_usize_16::ctor(&raw mut (*this).values_);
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
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: Vector_const_usize,
    ) {
        let argc = args.size() as u32;
        SmallVector_usize_16::resize(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo_Value::kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo_Value::kOptionalArgsLength as u32) as usize,
        );
        let values: *mut usize = SmallVector_usize_16::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo_Value::kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo_Value::kNewTargetIndex as isize) = 0;
        *values.offset(FunctionCallbackInfo_Value::kArgcIndex as isize) = argc as usize;
        *values.offset(FunctionCallbackInfo_Value::kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CALLBACK_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo_Value::kTargetIndex as isize) = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kIsolateIndex as isize) = isolate as usize;
        *values.offset(FunctionCallbackInfo_Value::kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kContextIndex as isize) = Isolate::context(isolate).base.base.ptr();
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo_Value::kReceiverIndex as isize) = receiver.base.ptr();
        for i in 0..argc {
            *values.offset((FunctionCallbackInfo_Value::kFirstJSArgumentIndex as u32).wrapping_add(i) as isize) =
                *args.op_index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn Initialize_0_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: Vector_const_DirectHandle_Object,
    ) {
        let argc = args.size() as u32;
        SmallVector_usize_16::resize(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo_Value::kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo_Value::kOptionalArgsLength as u32) as usize,
        );
        let values: *mut usize = SmallVector_usize_16::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo_Value::kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo_Value::kNewTargetIndex as isize) = 0;
        *values.offset(FunctionCallbackInfo_Value::kArgcIndex as isize) = argc as usize;
        *values.offset(FunctionCallbackInfo_Value::kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CALLBACK_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo_Value::kTargetIndex as isize) = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kIsolateIndex as isize) = isolate as usize;
        *values.offset(FunctionCallbackInfo_Value::kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kContextIndex as isize) = Isolate::context(isolate).base.base.ptr();
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo_Value::kReceiverIndex as isize) = receiver.base.ptr();
        for i in 0..argc {
            *values.offset((FunctionCallbackInfo_Value::kFirstJSArgumentIndex as u32).wrapping_add(i) as isize) =
                (*args.op_index(i as usize)).op_deref().base.ptr();
        }
    }

    #[inline]
    pub unsafe fn Initialize_1_usize(
        this: *mut Self,
        isolate: *mut Isolate,
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: Vector_const_usize,
    ) {
        let argc = args.size() as u32;
        SmallVector_usize_16::resize(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo_Value::kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo_Value::kOptionalArgsLength as u32) as usize,
        );
        let values: *mut usize = SmallVector_usize_16::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo_Value::kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo_Value::kNewTargetIndex as isize) = new_target.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kArgcIndex as isize) = argc as usize;
        *values.offset(FunctionCallbackInfo_Value::kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CONSTRUCT_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo_Value::kTargetIndex as isize) = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kIsolateIndex as isize) = isolate as usize;
        *values.offset(FunctionCallbackInfo_Value::kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kContextIndex as isize) = Isolate::context(isolate).base.base.ptr();
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo_Value::kReceiverIndex as isize) = receiver.base.ptr();
        for i in 0..argc {
            *values.offset((FunctionCallbackInfo_Value::kFirstJSArgumentIndex as u32).wrapping_add(i) as isize) =
                *args.op_index(i as usize);
        }
    }

    #[inline]
    pub unsafe fn Initialize_1_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        target: Tagged_FunctionTemplateInfo,
        new_target: Tagged_Object,
        receiver: Tagged_Object,
        args: Vector_const_DirectHandle_Object,
    ) {
        let argc = args.size() as u32;
        SmallVector_usize_16::resize(
            &raw mut (*this).values_,
            argc.wrapping_add(FunctionCallbackInfo_Value::kArgsLength as u32)
                .wrapping_add(FunctionCallbackInfo_Value::kOptionalArgsLength as u32) as usize,
        );
        let values: *mut usize = SmallVector_usize_16::data(&raw mut (*this).values_)
            .offset(FunctionCallbackInfo_Value::kOptionalArgsLength as isize);
        // Initialize frame part.
        *values.offset(FunctionCallbackInfo_Value::kNewTargetIndex as isize) = new_target.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kArgcIndex as isize) = argc as usize;
        *values.offset(FunctionCallbackInfo_Value::kFrameTypeIndex as isize) =
            Smi::FromInt(StackFrame::API_CONSTRUCT_EXIT as i32).base.ptr();
        // Initialize Api arguments part.
        *values.offset(FunctionCallbackInfo_Value::kTargetIndex as isize) = target.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kIsolateIndex as isize) = isolate as usize;
        *values.offset(FunctionCallbackInfo_Value::kReturnValueIndex as isize) =
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base.ptr();
        *values.offset(FunctionCallbackInfo_Value::kContextIndex as isize) = Isolate::context(isolate).base.base.ptr();
        // Initialize JS arguments part.
        *values.offset(FunctionCallbackInfo_Value::kReceiverIndex as isize) = receiver.base.ptr();
        for i in 0..argc {
            *values.offset((FunctionCallbackInfo_Value::kFirstJSArgumentIndex as u32).wrapping_add(i) as isize) =
                (*args.op_index(i as usize)).op_deref().base.ptr();
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const FunctionCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        SmallVector_usize_16::dtor(&raw mut (*this).values_);
        Relocatable::dtor(this as *mut Relocatable);
    }

    #[inline]
    pub unsafe fn CallOrConstruct(
        this: *mut Self,
        isolate: *mut Isolate,
        function: Tagged_FunctionTemplateInfo,
        is_construct: bool,
    ) -> Tagged_JSAny {
        let f: Option<unsafe fn(*const FunctionCallbackInfo_Value)> = rt::fn_from_address(
            FunctionTemplateInfo::callback(function.op_arrow(), IsolateForSandbox::new_Isolate(isolate)),
        );
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForCallback(
                Isolate::debug(isolate),
                handle_FunctionTemplateInfo(function, isolate),
            )
        {
            return Tagged_JSAny::new();
        }
        // v8::FunctionCallbackInfo structure might start at different positions in
        // values_ array depending on whether it's a construct call or not.
        let info = Self::slot_at(this, 0).base.location() as *mut FunctionCallbackInfo_Value;
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            if is_construct { exception_context::kConstructor } else { exception_context::kOperation },
            info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        rt::known(f)(info);
        let result: Tagged_Object =
            Self::slot_at(this, FunctionCallbackInfo_Value::kReturnValueIndex as u32).op_deref();
        Cast_JSAny_Object_Tagged(result, SourceLocation::CurrentIfDebug())
    }
}

impl PropertyCallbackArguments {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, holder: Tagged_JSObject) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const PropertyCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        Self::Initialize(this, isolate, holder);
    }

    #[inline]
    pub unsafe fn ctor_Maybe_ShouldThrow(
        this: *mut Self,
        isolate: *mut Isolate,
        holder: Tagged_JSObject,
        should_throw: Maybe_ShouldThrow,
    ) {
        Relocatable::ctor(this as *mut Relocatable, isolate);
        (*this).base.vptr = &raw const PropertyCallbackArguments_VTABLE.0.0.slots as *const rt::Table;
        Self::Initialize(this, isolate, holder);
        let mut value: i32 = Internals::kInferShouldThrowMode;
        if should_throw.IsJust() {
            value = Maybe_ShouldThrow::FromJust(&raw const should_throw) as i32;
        }
        Self::slot_at(this, PropertyCallbackInfo_Value::kShouldThrowOnErrorIndex as i32)
            .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value).base));
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, holder: Tagged_JSObject) {
        (*this).values_[5] = isolate as usize;
        (*this).values_[8] = holder.base.base.ptr();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Relocatable::dtor(this as *mut Relocatable); }

    #[inline]
    pub unsafe fn GetBooleanReturnValue(
        this: *mut Self,
        isolate: *mut Isolate,
        intercepted: Intercepted,
        callback_kind_for_error_message: *const i8,
        ignore_return_value: bool,
    ) -> Maybe_InterceptorResult {
        if Isolate::has_exception(isolate) {
            // TODO(ishell, 328490288): fix Node.js which has Setter/Definer
            // interceptor callbacks not returning v8::Intercepted::kYes on exceptions.
            return Nothing_InterceptorResult();
        }
        if intercepted == intercepted::kNo {
            return Just_InterceptorResult(interceptor_result::kNotIntercepted);
        }
        if ignore_return_value {
            return Just_InterceptorResult(interceptor_result::kTrue);
        }
        let result = IsTrue_Tagged_HeapObject(Self::GetReturnValue_Boolean(this).op_deref().base);
        Just_InterceptorResult(if result { interceptor_result::kTrue } else { interceptor_result::kFalse })
    }

    #[inline]
    pub unsafe fn CallNamedEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
    ) -> DirectHandle_JSObjectOrUndefined {
        Self::CallPropertyEnumerator(this, isolate, interceptor)
    }

    // TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn CallNamedQuery(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
    ) -> DirectHandle_Object {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(None_ as i32).base));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo_Integer) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_query(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_Object::new();
        }
        let callback_info: *const PropertyCallbackInfo_Integer = Self::GetPropertyCallbackInfo_Integer(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedQuery,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle_Object::new();
        }
        DirectHandle_Object::new_Object(Self::GetReturnValue_Object(this))
    }

    #[inline]
    pub unsafe fn CallNamedGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
    ) -> DirectHandle_JSAny {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo_Value) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_getter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedGetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle_JSAny::new();
        }
        DirectHandle_JSAny::new_JSAny(Self::GetReturnValue_JSAny(this))
    }

    #[inline]
    pub unsafe fn CallNamedDescriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
    ) -> Handle_JSAny {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo_Value) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_descriptor(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDescriptor,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        if intercepted == intercepted::kNo {
            return Handle_JSAny::new();
        }
        Self::GetReturnValue_JSAny(this)
    }

    #[inline]
    pub unsafe fn CallNamedSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_setter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        let has_side_effects = DirectHandle_InterceptorInfo::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedSetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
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
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyDescriptor, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_definer(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        let has_side_effects = DirectHandle_InterceptorInfo::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDefiner,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), desc, callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallNamedDeleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        name: DirectHandle_Name,
    ) -> Intercepted {
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::named_deleter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        let has_side_effects = DirectHandle_InterceptorInfo::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedDeleter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallIndexedEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
    ) -> DirectHandle_JSObjectOrUndefined {
        Self::CallPropertyEnumerator(this, isolate, interceptor)
    }

    // TODO(ishell): return std::optional<PropertyAttributes>.
    #[inline]
    pub unsafe fn CallIndexedQuery(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
    ) -> DirectHandle_Object {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(None_ as i32).base));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo_Integer) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_query(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_Object::new();
        }
        let callback_info: *const PropertyCallbackInfo_Integer = Self::GetPropertyCallbackInfo_Integer(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedQuery,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle_Object::new();
        }
        DirectHandle_Object::new_Object(Self::GetReturnValue_Object(this))
    }

    #[inline]
    pub unsafe fn CallIndexedGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
    ) -> DirectHandle_JSAny {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo_Value) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_getter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedGetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return DirectHandle_JSAny::new();
        }
        DirectHandle_JSAny::new_JSAny(Self::GetReturnValue_JSAny(this))
    }

    #[inline]
    pub unsafe fn CallIndexedDescriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
    ) -> Handle_JSAny {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo_Value) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_descriptor(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return Handle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDescriptor,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        if intercepted == intercepted::kNo {
            return Handle_JSAny::new();
        }
        Self::GetReturnValue_JSAny(this)
    }

    #[inline]
    pub unsafe fn CallIndexedSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
        value: DirectHandle_Object,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, usize, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_setter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        let has_side_effects = DirectHandle_InterceptorInfo::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedSetter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted =
            rt::known(f)(index, rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)), callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallIndexedDefiner(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
        desc: *const PropertyDescriptor,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyDescriptor, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_definer(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        let has_side_effects = DirectHandle_InterceptorInfo::new();
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), has_side_effects)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDefiner,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(index, desc, callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallIndexedDeleter(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        index: u32,
    ) -> Intercepted {
        Self::set_property_key(this, index);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).true_value().base.base.base,
        ));
        let f: Option<unsafe fn(u32, *const PropertyCallbackInfo_Boolean) -> Intercepted> =
            rt::fn_from_address(InterceptorInfo::indexed_deleter(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kIndexedDeleter,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        let intercepted: Intercepted = rt::known(f)(index, callback_info);
        intercepted
    }

    #[inline]
    pub unsafe fn CallPropertyEnumerator(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
    ) -> DirectHandle_JSObjectOrUndefined {
        // Named and indexed enumerator callbacks have same signatures.
        // The actual property key is not relevant for this callback.
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        // Enumerator callback's return value is initialized with undefined even
        // though it's supposed to return v8::Array.
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        // TODO(ishell): consider making it return v8::Intercepted to indicate
        // whether the result was set or not.
        let mut f: Option<unsafe fn(*const PropertyCallbackInfo_Array)> = None;
        if InterceptorInfo::is_named(interceptor.op_arrow().op_arrow().op_arrow()) {
            f = rt::fn_from_address(InterceptorInfo::named_enumerator(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        } else {
            f = rt::fn_from_address(InterceptorInfo::indexed_enumerator(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        }
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_JSObjectOrUndefined::new();
        }
        let callback_info: *const PropertyCallbackInfo_Array = Self::GetPropertyCallbackInfo_Array(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kNamedEnumerator,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        rt::known(f)(callback_info);
        let result = DirectHandle_JSAny::new_JSAny(Self::GetReturnValue_JSAny(this));
        Cast_b84c(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallIndexedIndexOf(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
        value: DirectHandle_Object,
        start_index: u32,
        end_index: u32,
        in_out_length: *mut u32,
    ) -> u32 {
        // The actual property key is not relevant for this callback.
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        // IndexOf callback doesn't use return value.
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, u32, u32, *mut u32, *const PropertyCallbackInfo_void) -> u32> =
            rt::fn_from_address(InterceptorInfo::indexed_index_of(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return 0;
        }
        let callback_info: *const PropertyCallbackInfo_void = Self::GetPropertyCallbackInfo_void(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kUnknown,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        rt::known(f)(
            rt::same_bytes(Utils::ToLocal_DirectHandle_Object(value)),
            start_index,
            end_index,
            in_out_length,
            callback_info,
        )
    }

    #[inline]
    pub unsafe fn CallIndexedIterableToList(
        this: *mut Self,
        isolate: *mut Isolate,
        interceptor: DirectHandle_InterceptorInfo,
    ) -> DirectHandle_JSAny {
        Self::set_property_key(this, 0);
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(interceptor.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(*const PropertyCallbackInfo_Value)> =
            rt::fn_from_address(InterceptorInfo::indexed_iterable_to_list(
                interceptor.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForInterceptor(Isolate::debug(isolate), interceptor)
        {
            return DirectHandle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kUnknown,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        rt::known(f)(callback_info);
        DirectHandle_JSAny::new_JSAny(Self::GetReturnValue_JSAny(this))
    }

    #[inline]
    pub unsafe fn CallAccessorGetter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle_AccessorInfo,
        name: DirectHandle_Name,
    ) -> DirectHandle_JSAny {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(accessor_info.op_deref().base.base));
        Self::slot_at(this, Self::kReturnValueIndex).store(Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).undefined_value().base.base.base,
        ));
        let f: Option<unsafe fn(usize, *const PropertyCallbackInfo_Value)> = rt::fn_from_address(AccessorInfo::getter(
            accessor_info.op_arrow().op_arrow().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForAccessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(Self::holder(this)),
                ACCESSOR_GETTER,
            )
        {
            return DirectHandle_JSAny::new();
        }
        let callback_info: *const PropertyCallbackInfo_Value = Self::GetPropertyCallbackInfo_Value(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kAttributeGet,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
        rt::known(f)(rt::same_bytes(Utils::ToLocal(name)), callback_info);
        DirectHandle_JSAny::new_JSAny(Self::GetReturnValue_JSAny(this))
    }

    #[inline]
    pub unsafe fn CallAccessorSetter(
        this: *mut Self,
        isolate: *mut Isolate,
        accessor_info: DirectHandle_AccessorInfo,
        name: DirectHandle_Name,
        value: DirectHandle_Object,
    ) -> bool {
        // Unlike interceptor callbacks we know that the property exists, so
        // the callback is allowed to have side effects.
        Self::set_property_key_Tagged_Name(this, name.op_deref());
        Self::slot_at(this, Self::kCallbackInfoIndex)
            .store(Tagged_Object::new_TaggedImpl_1_usize(accessor_info.op_deref().base.base));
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
        let f: Option<unsafe fn(usize, usize, *const PropertyCallbackInfo_Boolean)> =
            rt::fn_from_address(AccessorInfo::setter(
                accessor_info.op_arrow().op_arrow().op_arrow(),
                IsolateForSandbox::new_Isolate(isolate),
            ));
        if Isolate::should_check_side_effects(isolate)
            && !Debug::PerformSideEffectCheckForAccessor(
                Isolate::debug(isolate),
                accessor_info,
                DirectHandle_Object::new_JSObject_DirectHandle_JSObject(Self::holder(this)),
                ACCESSOR_SETTER,
            )
        {
            return false;
        }
        let callback_info: *const PropertyCallbackInfo_Boolean = Self::GetPropertyCallbackInfo_Boolean(this);
        let mut call_scope = rt::room!(ExternalCallbackScope);
        ExternalCallbackScope::ctor(
            &raw mut call_scope,
            isolate,
            rt::fn_address(f),
            exception_context::kAttributeSet,
            callback_info as *const rt::c_void,
        );
        let _call_scope = rt::guard(&raw mut call_scope);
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
        let result = DirectHandle_Boolean::new_Boolean(Self::GetReturnValue_Boolean(this));
        IsTrue_Tagged_HeapObject(result.op_deref().base)
    }
}

impl FunctionCallbackArguments {
    pub unsafe fn IterateInstance(this: *mut Self, v: *mut RootVisitor) {
        // Visit newTargetSlot which is located in the frame.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointer)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(this, FunctionCallbackInfo_Value::kNewTargetIndex as u32)),
        );
        // Visit all slots above "pc" in this artificial Api callback frame object.
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(this, FunctionCallbackInfo_Value::kFirstApiArgumentIndex as u32)),
            rt::same_bytes(FullObjectSlot::new_usize_ptr(SmallVector_usize_16::end(&raw mut (*this).values_))),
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
                rt::same_bytes(Self::slot_at(this, PropertyCallbackInfo_Value::kPropertyKeyIndex as i32)),
            );
        }
        // It's not necessary to visit the optional part because it doesn't contain
        // tagged values (the kValueIndex slot is used as a handle storage only
        // by CallApiSetter builtin).
        ((**(v as *const *const RootVisitor_vtable)).VisitRootPointers)(
            v,
            root::kRelocatable,
            std::ptr::null::<i8>(),
            rt::same_bytes(Self::slot_at(this, PropertyCallbackInfo_Value::kFirstApiArgumentIndex as i32)),
            rt::same_bytes(Self::slot_at(this, Self::kMandatoryArgsLength)),
        );
    }
}

// This class also serves as a side effects detection scope (JavaScript code
// execution). It is used for ensuring correctness of the interceptor callback
// implementations. The idea is that the interceptor callback that does not
// intercept an operation must not produce side effects. If the callback
// signals that it has handled the operation (by either returning a respective
// result or by throwing an exception) then the AcceptSideEffects() method
// must be called to "accept" the side effects that have happened during the
// lifetime of the PropertyCallbackArguments object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackArguments {
    pub base: Relocatable,
    pub values_: [usize; 11],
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
    pub const kMandatoryArgsLength: i32 = PropertyCallbackInfo_Value::kMandatoryArgsLength as i32;

    pub const kCallbackInfoIndex: i32 = PropertyCallbackInfo_Value::kCallbackInfoIndex as i32;

    pub const kReturnValueIndex: i32 = PropertyCallbackInfo_Value::kReturnValueIndex as i32;

    pub const kValueIndex: i32 = PropertyCallbackInfo_Value::kValueIndex as i32;

    // TODO(ishell): cleanup this hack by embedding the PropertyCallbackInfo
    // into PropertyCallbackArguments object.
    #[inline]
    pub unsafe fn GetPropertyCallbackInfo_Array(this: *mut Self) -> *const PropertyCallbackInfo_Array {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo_Array
    }

    #[inline]
    pub unsafe fn GetPropertyCallbackInfo_Boolean(this: *mut Self) -> *const PropertyCallbackInfo_Boolean {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo_Boolean
    }

    #[inline]
    pub unsafe fn GetPropertyCallbackInfo_Integer(this: *mut Self) -> *const PropertyCallbackInfo_Integer {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo_Integer
    }

    #[inline]
    pub unsafe fn GetPropertyCallbackInfo_Value(this: *mut Self) -> *const PropertyCallbackInfo_Value {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo_Value
    }

    #[inline]
    pub unsafe fn GetPropertyCallbackInfo_void(this: *mut Self) -> *const PropertyCallbackInfo_void {
        &raw mut (*this).values_[0] as *const PropertyCallbackInfo_void
    }

    // Returns AccessorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetAccessorInfo_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_AccessorInfo {
        Cast_AccessorInfo_Object_DirectHandle(
            DirectHandle_Object::FromSlot(
                (&raw mut (*(info as *mut PropertyCallbackInfo_Value)).args_ as *mut usize)
                    .offset(Self::kCallbackInfoIndex as isize),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // Returns InterceptorInfo stored in v8::PropertyCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetInterceptorInfo_Boolean(
        info: *const PropertyCallbackInfo_Boolean,
    ) -> DirectHandle_InterceptorInfo {
        Cast_InterceptorInfo_8fde(
            DirectHandle_Object::FromSlot(
                (&raw mut (*(info as *mut PropertyCallbackInfo_Boolean)).args_ as *mut usize)
                    .offset(Self::kCallbackInfoIndex as isize),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetInterceptorInfo_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_InterceptorInfo {
        Cast_InterceptorInfo_8fde(
            DirectHandle_Object::FromSlot(
                (&raw mut (*(info as *mut PropertyCallbackInfo_Value)).args_ as *mut usize)
                    .offset(Self::kCallbackInfoIndex as isize),
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // Returns whether given v8::PropertyCallbackInfo<T> object is named/indexed.
    #[inline]
    pub unsafe fn IsNamed_Array(info: *const PropertyCallbackInfo_Array) -> bool {
        PropertyCallbackInfo_Array::IsNamed(info)
    }

    #[inline]
    pub unsafe fn IsNamed_Boolean(info: *const PropertyCallbackInfo_Boolean) -> bool {
        PropertyCallbackInfo_Boolean::IsNamed(info)
    }

    #[inline]
    pub unsafe fn IsNamed_Integer(info: *const PropertyCallbackInfo_Integer) -> bool {
        PropertyCallbackInfo_Integer::IsNamed(info)
    }

    #[inline]
    pub unsafe fn IsNamed_Value(info: *const PropertyCallbackInfo_Value) -> bool {
        PropertyCallbackInfo_Value::IsNamed(info)
    }

    #[inline]
    pub unsafe fn IsNamed_void(info: *const PropertyCallbackInfo_void) -> bool {
        PropertyCallbackInfo_void::IsNamed(info)
    }

    // Returns property name stored in v8::PropertyCallbackInfo<T> (for named
    // accessors/interceptors).
    #[inline]
    pub unsafe fn GetPropertyName_Array(info: *const PropertyCallbackInfo_Array) -> DirectHandle_Name {
        Cast_Name_Object_DirectHandle(
            DirectHandle_Object::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo_Array)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetPropertyName_Boolean(info: *const PropertyCallbackInfo_Boolean) -> DirectHandle_Name {
        Cast_Name_Object_DirectHandle(
            DirectHandle_Object::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo_Boolean)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetPropertyName_Integer(info: *const PropertyCallbackInfo_Integer) -> DirectHandle_Name {
        Cast_Name_Object_DirectHandle(
            DirectHandle_Object::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo_Integer)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetPropertyName_Value(info: *const PropertyCallbackInfo_Value) -> DirectHandle_Name {
        Cast_Name_Object_DirectHandle(
            DirectHandle_Object::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo_Value)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetPropertyName_void(info: *const PropertyCallbackInfo_void) -> DirectHandle_Name {
        Cast_Name_Object_DirectHandle(
            DirectHandle_Object::FromSlot(&raw mut (*(info as *mut PropertyCallbackInfo_void)).args_[0]),
            SourceLocation::CurrentIfDebug(),
        )
    }

    // Returns property index stored in v8::PropertyCallbackInfo<T> (for indexed
    // interceptors).
    #[inline]
    pub unsafe fn GetPropertyIndex_Value(info: *const PropertyCallbackInfo_Value) -> u32 {
        (*(info as *mut PropertyCallbackInfo_Value)).args_[0] as u32
    }

    #[inline]
    pub unsafe fn slot_at(this: *const Self, index: i32) -> FullObjectSlot {
        FullObjectSlot::new_usize_ptr((&raw const (*this).values_ as *const usize).offset(index as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackArguments {
    pub base: Relocatable,
    // This default size is enough for passing up to 4 JS arguments.
    pub values_: SmallVector_usize_16,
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
    pub const kTargetIndex: i32 = FunctionCallbackInfo_Value::kTargetIndex;

    // Unofficial way of getting target FunctionTemplateInfo from
    // v8::FunctionCallbackInfo<T>.
    #[inline]
    pub unsafe fn GetTarget_Value(info: *const FunctionCallbackInfo_Value) -> Tagged_Object {
        Tagged_Object::new_usize(
            *(&raw mut (*(info as *mut FunctionCallbackInfo_Value)).values_ as *mut usize)
                .offset(Self::kTargetIndex as isize),
        )
    }

    #[inline]
    pub unsafe fn slot_at(this: *const Self, mut index: u32) -> FullObjectSlot {
        // Shift index to accommodate for unconditionally allocated "optional" part.
        index = index.wrapping_add(FunctionCallbackInfo_Value::kOptionalArgsLength as u32);
        // Don't use operator[] because it doesn't allow one past end index.
        FullObjectSlot::new_usize_ptr(
            SmallVector_usize_16::data_const(&raw const (*this).values_).offset(index as isize),
        )
    }
}
