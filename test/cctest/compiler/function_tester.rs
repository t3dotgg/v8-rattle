// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/compiler/function-tester.cc, test/cctest/compiler/function-tester.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::Code;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{False, Null, True, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CompileRun, InitializedHandleScope, Optimize};

impl FunctionTester {
    pub unsafe fn ctor(this: *mut Self, source: *const i8, flags: u32) {
        InitializedHandleScope::ctor(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        (*this).function = Self::NewFunction(this, source);
        (*this).flags_ = flags;
        Self::Compile(this, (*this).function);
        let supported_flags = OptimizedCompilationInfo::kInlining;
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, (*this).flags_ & !supported_flags);
        rt::check!(_cmp, V8_Fatal, c"0u == flags_ & ~supported_flags");
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn ctor_DirectHandle_Code(this: *mut Self, code: DirectHandle<Code>, param_count: i32) {
        InitializedHandleScope::ctor(this as *mut InitializedHandleScope, std::ptr::null_mut::<Isolate>());
        (*this).isolate = InitializedHandleScope::main_isolate(this as *mut InitializedHandleScope);
        (*this).function = {
            rt::temp!(t_1, basic_string<i8>);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()))
        };
        (*this).flags_ = 0;
        let _cmp = CmpLEImpl_i32_i32(0, param_count);
        rt::check!(_cmp, V8_Fatal, c"0 <= param_count");
        Self::Compile(this, (*this).function);
        JSFunction::UpdateCode(
            (*this).function.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CheckThrows(this: *mut Self, a: Handle<Object>) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_Handle_Object(this, a));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrows_Handle_Object(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result =
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_Handle_Object_Handle_Object(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self, a: Handle<Object>, b: Handle<Object>) -> Local<Message> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result =
            MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_Handle_Object_Handle_Object(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(!TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"!try_catch.Message().IsEmpty()");
        TryCatch::Message(try_catch)
    }

    pub unsafe fn compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_d28a7(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_Handle_Object_22b1(this, a, b, c, d).ToHandleChecked(),
        );
        rt::check!(
            Object::SameValue(expected.internal_op_deref_const_1a7e3(), result.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn NewFunction(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
            Utils::OpenHandle_Function_ptr(
                Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(source))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewObject(this: *mut Self, source: *const i8) -> DirectHandle<JSObject> {
        DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            JSReceiver,
            JSObject,
        >(
            Utils::OpenHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(
                    &Local::<crate::include::v8_object::Object>::v8_Cast_T_416_d5435::<Value>(CompileRun(source)),
                ),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    pub unsafe fn Val_i8_ptr(this: *mut Self, string: *const i8) -> Handle<String_> {
        Factory::InternalizeUtf8String(
            Isolate::factory((*this).isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
        )
    }

    pub unsafe fn Val(this: *mut Self, value: f64) -> Handle<Object> {
        Handle::<Object>::new_T_172::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            value,
        ))
    }

    pub unsafe fn infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::internal_infinity_value_ce223(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
        )
    }

    pub unsafe fn minus_infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Val(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<HeapNumber>(
            FactoryBase::<Factory>::internal_nan_value_cf2f3(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
            ),
        )
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn null(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn true_value(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<True>(FactoryBase::<Factory>::internal_true_value_175bd(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn false_value(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<False>(FactoryBase::<Factory>::internal_false_value_4ebcb(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn Compile(this: *mut Self, f: Handle<JSFunction>) -> Handle<JSFunction> {
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator((*this).isolate), c"Compile".as_ptr());
        let _zone = rt::guard(zone);
        Optimize(f, zone, (*this).isolate, (*this).flags_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub base: InitializedHandleScope,
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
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
    pub unsafe fn Call(this: *mut Self) -> MaybeHandle<Object> {
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
        )
    }

    #[inline]
    pub unsafe fn Call_T_37<T: Copy>(this: *mut Self, arg1: Handle<T>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_T_T_T_37<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        arg1: Handle<T>,
        args: Handle<U>,
        args_3: Handle<V>,
    ) -> MaybeHandle<Object> {
        let nof_args = 2usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 3] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<U>(args),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<V>(args_3),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_T_T_37<T: Copy, U: Copy>(
        this: *mut Self,
        arg1: Handle<T>,
        args: Handle<U>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<T>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<U>(args),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallChecked_Handle_Smi<T: Copy>(
        this: *mut Self,
        args: Handle<Smi>,
        args_2: Handle<Smi>,
    ) -> DirectHandle<T> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_T_T_37::<Smi, Smi>(this, args, args_2).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, T>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked<T: Copy>(this: *mut Self, args: Handle<Smi>) -> DirectHandle<T> {
        let result =
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call_T_37::<Smi>(this, args).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, T>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_b904(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
        args_5: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 4usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 5] = [
            DirectHandle::<Object>::internal_new_T_674_f08ef(arg1),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_4),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_5),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_22b1(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::internal_new_T_674_f08ef(arg1),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_3),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args_4),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_Handle_Object(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_f08ef(arg1),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object_Handle_Smi(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_f08ef(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Object(this: *mut Self, arg1: Handle<Object>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::internal_new_T_674_f08ef(arg1)];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_Handle_Object(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(arg1),
            DirectHandle::<Object>::internal_new_T_674_f08ef(args),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_87ec(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
        args_4: Handle<Smi>,
        args_5: Handle<Smi>,
        args_6: Handle<Smi>,
        args_7: Handle<Smi>,
        args_8: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 7usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 8] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_3),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_4),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_5),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_6),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_7),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_8),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn Call_Handle_Smi_9e0b(
        this: *mut Self,
        arg1: Handle<Smi>,
        args: Handle<Smi>,
        args_3: Handle<Smi>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_3),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args_4),
        ];
        Execution::Call(
            (*this).isolate,
            DirectHandle::<Object>::internal_new_T_674_84c5b::<JSFunction>((*this).function),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
            base_Vector_d161b::<DirectHandle<Object>>::new_T_usize(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_5e13(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Object>,
    ) -> DirectHandle<HeapNumber> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_Handle_Object_Handle_Object(this, args, args_2).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_c78c(
        this: *mut Self,
        args: Handle<Object>,
        args_2: Handle<Smi>,
    ) -> DirectHandle<HeapNumber> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_Handle_Object_Handle_Smi(this, args, args_2).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber_f264(
        this: *mut Self,
        args: Handle<Smi>,
        args_2: Handle<Object>,
    ) -> DirectHandle<HeapNumber> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_Handle_Smi_Handle_Object(this, args, args_2).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, HeapNumber>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_Handle_Object(this: *mut Self, args: Handle<Object>) -> DirectHandle<Smi> {
        let result =
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call_Handle_Object(this, args).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, Smi>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi(this: *mut Self) -> DirectHandle<Smi> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call(this).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, Smi>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_a2ce1(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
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
        expected: DirectHandle<Object>,
        a: Handle<Object>,
        b: Handle<Object>,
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
        expected: DirectHandle<Object>,
        a: Handle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            expected,
            a,
            Self::undefined(this),
        );
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, expected: DirectHandle<Object>) {
        Self::CheckCall_DirectHandle_Object_Handle_Object(this, expected, Self::undefined(this));
    }

    #[inline]
    pub unsafe fn CheckTrue(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_Handle_Object_Handle_Object_Handle_Object(
        this: *mut Self,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_a2ce1(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            a,
            b,
            c,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_Handle_Object_Handle_Object_Handle_Object_Handl(
        this: *mut Self,
        a: Handle<Object>,
        b: Handle<Object>,
        c: Handle<Object>,
        d: Handle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_d28a7(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            a,
            b,
            c,
            d,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse(this: *mut Self, a: Handle<Object>, b: Handle<Object>) {
        Self::compiler_CheckCall_DirectHandle_Object_Handle_Object_Handle_Object_61b1f(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::false_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn BuildFunction(ret: *mut basic_string<i8>, this: *mut Self, param_count: i32) {
        <basic_string<i8>>::ctor_0(ret, c"(function(".as_ptr(), rt::zeroed!(allocator<i8>));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            <basic_string<i8>>::op_add_assign(ret, b'a' as i8);
            for i in 1..param_count {
                <basic_string<i8>>::op_add_assign(ret, b',' as i8);
                <basic_string<i8>>::op_add_assign(ret, (b'a' as i32).wrapping_add(i) as i8);
            }
        }
        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"){})".as_ptr());
        core::mem::forget(_function_string);
    }
}
