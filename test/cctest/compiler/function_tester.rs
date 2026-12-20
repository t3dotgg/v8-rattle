// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/compiler/function-tester.cc, test/cctest/compiler/function-tester.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{Local_Function, Local_Message, Local_Object};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal};
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_Code, DirectHandle_HeapNumber, DirectHandle_JSObject, DirectHandle_Map, DirectHandle_Object,
    DirectHandle_Smi, Handle_False, Handle_FixedArray, Handle_FixedArrayBase, Handle_FixedDoubleArray,
    Handle_HeapNumber, Handle_HeapObject, Handle_InternalizedString, Handle_JSFunction, Handle_JSObject,
    Handle_JSProxy, Handle_Map, Handle_Name, Handle_Null, Handle_Number, Handle_Object, Handle_Smi, Handle_String_,
    Handle_Symbol, Handle_True, Handle_Undefined,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_HeapNumber_Object_DirectHandle, Cast_JSFunction_JSReceiver_Handle, Cast_JSObject_JSReceiver_Handle,
    Cast_Smi_Object_DirectHandle,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CompileRun, InitializedHandleScope, Optimize};
use crate::test_::cctest::copies::src::objects::casting::Cast_Map_Object_DirectHandle;

impl FunctionTester {
    pub unsafe fn ctor(this: *mut Self, source: *const i8, flags: u32) {
        InitializedHandleScope::ctor(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        (*this).function = Self::NewFunction(this, source);
        (*this).flags_ = flags;
        Self::Compile(this, (*this).function);
        let supported_flags: u32 = OptimizedCompilationInfo::kInlining;
        let _cmp = CmpEQImpl_u32_u32(0, (*this).flags_ & !supported_flags);
        rt::check!(_cmp, V8_Fatal, c"0u == flags_ & ~supported_flags");
    }

    pub unsafe fn ctor_DirectHandle_Code(this: *mut Self, code: DirectHandle_Code, param_count: i32) {
        InitializedHandleScope::ctor(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        (*this).function = {
            rt::temp!(t_1, string);
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, string::c_str(t_1.live()))
        };
        (*this).flags_ = 0;
        let _cmp = CmpLEImpl_i32_i32(0, param_count);
        rt::check!(_cmp, V8_Fatal, c"0 <= param_count");
        Self::Compile(this, (*this).function);
        JSFunction::UpdateCode(
            (*this).function.op_arrow().op_arrow(),
            (*this).isolate,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CheckThrows(this: *mut Self, a: Handle_Object) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_Handle_Object(this, a));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrows_Handle_Object(this: *mut Self, a: Handle_Object, b: Handle_Object) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result =
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_Handle_Object_Handle_Object(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self, a: Handle_Object, b: Handle_Object) -> Local_Message {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result =
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_Handle_Object_Handle_Object(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(
            !TryCatch::Message(&raw const try_catch).base.base.IsEmpty(),
            V8_Fatal,
            c"!try_catch.Message().IsEmpty()"
        );
        TryCatch::Message(&raw const try_catch)
    }

    pub unsafe fn compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_d28a7(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: Handle_Object,
        b: Handle_Object,
        c: Handle_Object,
        d: Handle_Object,
    ) {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_Object_22b1(this, a, b, c, d).ToHandleChecked());
        rt::check!(
            Object::SameValue(expected.op_deref(), result.op_deref()),
            V8_Fatal,
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn NewFunction(this: *mut Self, source: *const i8) -> Handle_JSFunction {
        Cast_JSFunction_JSReceiver_Handle(
            Utils::OpenHandle_Function_ptr(
                Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun(source))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewObject(this: *mut Self, source: *const i8) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(Local_Object::op_deref(&Local_Object::Cast_Value(CompileRun(source))), false),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn Val_i8_ptr(this: *mut Self, string: *const i8) -> Handle_String_ {
        Factory::InternalizeUtf8String(Isolate::factory((*this).isolate), string_view::__Cr_new_i8_ptr_1bb49(string))
    }

    pub unsafe fn Val(this: *mut Self, value: f64) -> Handle_Object {
        Handle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory,
            value,
        ))
    }

    pub unsafe fn infinity(this: *mut Self) -> DirectHandle_Object {
        DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::infinity_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn minus_infinity(this: *mut Self) -> DirectHandle_Object {
        DirectHandle_Object::new_Object(Self::Val(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> DirectHandle_Object {
        DirectHandle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle_Object {
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn null(this: *mut Self) -> DirectHandle_Object {
        DirectHandle_Object::new_Null(FactoryBase_Factory::null_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn true_value(this: *mut Self) -> Handle_Object {
        Handle_Object::new_True(FactoryBase_Factory::true_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn false_value(this: *mut Self) -> Handle_Object {
        Handle_Object::new_False(FactoryBase_Factory::false_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn Compile(this: *mut Self, f: Handle_JSFunction) -> Handle_JSFunction {
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator((*this).isolate), c"Compile".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        Optimize(f, &raw mut zone, (*this).isolate, (*this).flags_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub base: InitializedHandleScope,
    pub isolate: *mut Isolate,
    pub function: Handle_JSFunction,
    pub flags_: u32,
}

impl rt::Destroy for FunctionTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionTester) { FunctionTester::dtor(this) }
}

impl FunctionTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InitializedHandleScope::dtor(this as *mut InitializedHandleScope); }

    #[inline]
    pub unsafe fn Call(this: *mut Self) -> MaybeHandle_Object {
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new(),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_False(this: *mut Self, arg1: Handle_False) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_False(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_7796(
        this: *mut Self,
        arg1: Handle_FixedArray,
        args: Handle_Smi,
        args_3: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_FixedArray(arg1),
            DirectHandle_Object::new_Smi(args),
            DirectHandle_Object::new_Smi(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_FixedArray(this: *mut Self, arg1: Handle_FixedArray) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_FixedArray(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_3d53(
        this: *mut Self,
        arg1: Handle_FixedDoubleArray,
        args: Handle_Smi,
        args_3: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_FixedDoubleArray(arg1),
            DirectHandle_Object::new_Smi(args),
            DirectHandle_Object::new_Smi(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_HeapNumber(this: *mut Self, arg1: Handle_HeapNumber) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_HeapNumber(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_InternalizedString(
        this: *mut Self,
        arg1: Handle_InternalizedString,
    ) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_InternalizedString(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_JSFunction(this: *mut Self, arg1: Handle_JSFunction) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_JSFunction(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_JSObject_Handle_Name(
        this: *mut Self,
        arg1: Handle_JSObject,
        args: Handle_Name,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_JSObject(arg1), DirectHandle_Object::new_Name(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_JSProxy_Handle_Name(
        this: *mut Self,
        arg1: Handle_JSProxy,
        args: Handle_Name,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_JSProxy(arg1), DirectHandle_Object::new_Name(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Map_7240(
        this: *mut Self,
        arg1: Handle_Map,
        args: Handle_FixedArray,
        args_3: Handle_FixedArray,
    ) -> MaybeHandle_Object {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_Map(arg1),
            DirectHandle_Object::new_FixedArray(args),
            DirectHandle_Object::new_FixedArray(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Map_1b6e(
        this: *mut Self,
        arg1: Handle_Map,
        args: Handle_HeapObject,
        args_3: Handle_FixedArrayBase,
    ) -> MaybeHandle_Object {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_Map(arg1),
            DirectHandle_Object::new_HeapObject(args),
            DirectHandle_Object::new_FixedArrayBase(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Name_Handle_Map(
        this: *mut Self,
        arg1: Handle_Name,
        args: Handle_Map,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Name(arg1), DirectHandle_Object::new_Map(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Null(this: *mut Self, arg1: Handle_Null) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Null(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_b904(
        this: *mut Self,
        arg1: Handle_Object,
        args: Handle_Object,
        args_3: Handle_Object,
        args_4: Handle_Object,
        args_5: Handle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 4usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 5] = [
            DirectHandle_Object::new_Object(arg1),
            DirectHandle_Object::new_Object(args),
            DirectHandle_Object::new_Object(args_3),
            DirectHandle_Object::new_Object(args_4),
            DirectHandle_Object::new_Object(args_5),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_22b1(
        this: *mut Self,
        arg1: Handle_Object,
        args: Handle_Object,
        args_3: Handle_Object,
        args_4: Handle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_Object(arg1),
            DirectHandle_Object::new_Object(args),
            DirectHandle_Object::new_Object(args_3),
            DirectHandle_Object::new_Object(args_4),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_Handle_Object(
        this: *mut Self,
        arg1: Handle_Object,
        args: Handle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Object(arg1), DirectHandle_Object::new_Object(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_Handle_Smi(
        this: *mut Self,
        arg1: Handle_Object,
        args: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Object(arg1), DirectHandle_Object::new_Smi(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object(this: *mut Self, arg1: Handle_Object) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Object(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_Handle_Object(
        this: *mut Self,
        arg1: Handle_Smi,
        args: Handle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Smi(arg1), DirectHandle_Object::new_Object(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_87ec(
        this: *mut Self,
        arg1: Handle_Smi,
        args: Handle_Smi,
        args_3: Handle_Smi,
        args_4: Handle_Smi,
        args_5: Handle_Smi,
        args_6: Handle_Smi,
        args_7: Handle_Smi,
        args_8: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 7usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 8] = [
            DirectHandle_Object::new_Smi(arg1),
            DirectHandle_Object::new_Smi(args),
            DirectHandle_Object::new_Smi(args_3),
            DirectHandle_Object::new_Smi(args_4),
            DirectHandle_Object::new_Smi(args_5),
            DirectHandle_Object::new_Smi(args_6),
            DirectHandle_Object::new_Smi(args_7),
            DirectHandle_Object::new_Smi(args_8),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_9e0b(
        this: *mut Self,
        arg1: Handle_Smi,
        args: Handle_Smi,
        args_3: Handle_Smi,
        args_4: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_Smi(arg1),
            DirectHandle_Object::new_Smi(args),
            DirectHandle_Object::new_Smi(args_3),
            DirectHandle_Object::new_Smi(args_4),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_Handle_Smi_Handle_Smi(
        this: *mut Self,
        arg1: Handle_Smi,
        args: Handle_Smi,
        args_3: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 3] = [
            DirectHandle_Object::new_Smi(arg1),
            DirectHandle_Object::new_Smi(args),
            DirectHandle_Object::new_Smi(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_Handle_Smi(
        this: *mut Self,
        arg1: Handle_Smi,
        args: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Smi(arg1), DirectHandle_Object::new_Smi(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi(this: *mut Self, arg1: Handle_Smi) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Smi(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_String__Handle_String_(
        this: *mut Self,
        arg1: Handle_String_,
        args: Handle_String_,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_String_(arg1), DirectHandle_Object::new_String_(args)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_String_(this: *mut Self, arg1: Handle_String_) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_String_(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Symbol(this: *mut Self, arg1: Handle_Symbol) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Symbol(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_True(this: *mut Self, arg1: Handle_True) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_True(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Undefined(this: *mut Self, arg1: Handle_Undefined) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Undefined(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Number(this: *mut Self, arg1: Handle_Number) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Number(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle_Object::new_JSFunction((*this).function),
            DirectHandle_Object::new_Object(Self::undefined(this)),
            Vector_const_DirectHandle_Object::new_DirectHandle_Object_ptr(
                &raw mut call_args as *const DirectHandle_Object,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_5e13(
        this: *mut Self,
        args: Handle_Object,
        args_2: Handle_Object,
    ) -> DirectHandle_HeapNumber {
        let result = DirectHandle_Object::new_Object(
            Self::Call_Handle_Object_Handle_Object(this, args, args_2).ToHandleChecked(),
        );
        Cast_HeapNumber_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_c78c(
        this: *mut Self,
        args: Handle_Object,
        args_2: Handle_Smi,
    ) -> DirectHandle_HeapNumber {
        let result =
            DirectHandle_Object::new_Object(Self::Call_Handle_Object_Handle_Smi(this, args, args_2).ToHandleChecked());
        Cast_HeapNumber_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_f264(
        this: *mut Self,
        args: Handle_Smi,
        args_2: Handle_Object,
    ) -> DirectHandle_HeapNumber {
        let result =
            DirectHandle_Object::new_Object(Self::Call_Handle_Smi_Handle_Object(this, args, args_2).ToHandleChecked());
        Cast_HeapNumber_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_Handle_Smi_Handle_Smi(
        this: *mut Self,
        args: Handle_Smi,
        args_2: Handle_Smi,
    ) -> DirectHandle_HeapNumber {
        let result =
            DirectHandle_Object::new_Object(Self::Call_Handle_Smi_Handle_Smi(this, args, args_2).ToHandleChecked());
        Cast_HeapNumber_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Map_Handle_Smi(this: *mut Self, args: Handle_Smi) -> DirectHandle_Map {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_Smi(this, args).ToHandleChecked());
        Cast_Map_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_Handle_Object(this: *mut Self, args: Handle_Object) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_Object(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_Handle_Smi_Handle_Smi(
        this: *mut Self,
        args: Handle_Smi,
        args_2: Handle_Smi,
    ) -> DirectHandle_Smi {
        let result =
            DirectHandle_Object::new_Object(Self::Call_Handle_Smi_Handle_Smi(this, args, args_2).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_Handle_Smi(this: *mut Self, args: Handle_Smi) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_Smi(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi(this: *mut Self) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_a2ce1(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: Handle_Object,
        b: Handle_Object,
        c: Handle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_d28a7(
            this,
            expected,
            a,
            b,
            c,
            Self::undefined(this),
        );
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: Handle_Object,
        b: Handle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_a2ce1(
            this,
            expected,
            a,
            b,
            Self::undefined(this),
        );
    }

    #[inline]
    pub unsafe fn CheckCall_DirectHandle_Object_Handle_Object(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: Handle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            expected,
            a,
            Self::undefined(this),
        );
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, expected: DirectHandle_Object) {
        Self::CheckCall_DirectHandle_Object_Handle_Object(this, expected, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn CheckTrue(this: *mut Self, a: Handle_Object, b: Handle_Object) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        this: *mut Self,
        a: Handle_Object,
        b: Handle_Object,
        c: Handle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_a2ce1(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            a,
            b,
            c,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
        this: *mut Self,
        a: Handle_Object,
        b: Handle_Object,
        c: Handle_Object,
        d: Handle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_d28a7(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            a,
            b,
            c,
            d,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse(this: *mut Self, a: Handle_Object, b: Handle_Object) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            DirectHandle_Object::new_Object(Self::false_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn BuildFunction(ret: *mut string, this: *mut Self, param_count: i32) {
        string::ctor_0(ret, c"(function(".as_ptr(), rt::zeroed!(allocator_i8));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            string::op_add_assign(ret, b'a' as i8);
            for i in 1..param_count {
                string::op_add_assign(ret, b',' as i8);
                string::op_add_assign(ret, (b'a' as i32).wrapping_add(i) as i8);
            }
        }
        string::op_add_assign_i8_ptr(ret, c"){})".as_ptr());
        _function_string.forget();
    }
}
