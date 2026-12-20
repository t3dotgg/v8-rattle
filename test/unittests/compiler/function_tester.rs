// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/function-tester.cc, test/unittests/compiler/function-tester.h

use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal, New};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::NewStringType;
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_2, check_le_2, check_not_null, unimplemented};
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::union::Union;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
    pub flags: u32,
}

impl FunctionTester {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> MaybeHandle<Object> {
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::new(),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_2<Arg1: Copy, T: Copy>(this: *mut Self, arg1: Arg1) -> MaybeHandle<Object>
    where
        DirectHandle<Object>: New<Arg1, T>,
    {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [<DirectHandle<Object> as New<Arg1, T>>::new(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1<Arg1: Copy, Args0: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        arg1: Arg1,
        args: Args0,
    ) -> MaybeHandle<Object>
    where
        DirectHandle<Object>: New<Arg1, T> + New<Args0, U>,
    {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [<DirectHandle<Object> as New<Arg1, T>>::new(arg1), <DirectHandle<Object> as New<Args0, U>>::new(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_checked<T: Copy>(this: *mut Self) -> DirectHandle<T> {
        let result = DirectHandle::<Object>::from_handle(Self::call(this).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<T>, T, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_2<Args0: Copy, Args1: Copy, T: Copy>(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
    ) -> DirectHandle<T>
    where
        Self: Call<Args0, Args1>,
    {
        let result = DirectHandle::<Object>::from_handle(
            <Self as Call<Args0, Args1>>::call(this, args, args_2).to_handle_checked(),
        );
        cast::<DirectHandle<Object>, DirectHandle<T>, T, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_direct_handle<T: Copy, T_2: Copy>(
        this: *mut Self,
        args: DirectHandle<T>,
    ) -> DirectHandle<T_2>
    where
        DirectHandle<Object>: New<DirectHandle<T>, T>,
    {
        let result = DirectHandle::<Object>::from_handle(
            Self::call_with_arg1_2::<DirectHandle<T>, T>(this, args).to_handle_checked(),
        );
        cast::<DirectHandle<Object>, DirectHandle<T_2>, T_2, Object>(result)
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle_object_object(
        this: *mut Self,
        arg1: DirectHandle<Object>,
        args: DirectHandle<Object>,
        args_3: DirectHandle<Object>,
        args_4: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [arg1, args, args_3, args_4];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle_object(
        this: *mut Self,
        arg1: DirectHandle<Object>,
        args: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [arg1, args];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle(
        this: *mut Self,
        arg1: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [arg1];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_name(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object>::from_direct_handle_name(args),
            args_3,
            DirectHandle::<Object>::from_handle_smi(args_4),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_object(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
            args_3,
            DirectHandle::<Object>::from_handle_smi(args_4),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_swiss_name_dictionary(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object>::from_handle_smi(args),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_array(
        this: *mut Self,
        arg1: Handle<Code>,
        args: Handle<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] =
            [DirectHandle::<Object>::from_handle_code(arg1), DirectHandle::<Object>::from_handle_fixed_array(args)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_function(this: *mut Self, arg1: Handle<JSFunction>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_js_function(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_handle(
        this: *mut Self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_3: Handle<Object>,
        args_4: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::from_handle(arg1),
            DirectHandle::<Object>::from_handle(args),
            DirectHandle::<Object>::from_handle(args_3),
            DirectHandle::<Object>::from_handle(args_4),
        ];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi(this: *mut Self, arg1: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_smi(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string(this: *mut Self, arg1: Handle<String>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::from_handle_string(arg1)];
        Execution::call(
            (*this).isolate,
            DirectHandle::<Object>::from_handle_js_function((*this).function),
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
            ConstVector::<DirectHandle<Object>>::with_data(
                &raw mut call_args as *const DirectHandle<Object>,
                nof_args as usize,
            ),
        )
    }

    #[inline]
    pub unsafe fn call_checked_swiss_name_dictionary(
        this: *mut Self,
        args: DirectHandle<SwissNameDictionary>,
        args_2: DirectHandle<Name>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> DirectHandle<Boolean> {
        let result = DirectHandle::<Object>::from_handle(
            Self::call_with_arg1_name(this, args, args_2, args_3, args_4).to_handle_checked(),
        );
        cast::<DirectHandle<Object>, DirectHandle<Boolean>, Boolean, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_string(this: *mut Self, args: Handle<String>) -> DirectHandle<Smi> {
        let result = DirectHandle::<Object>::from_handle(Self::call_with_arg1_string(this, args).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<Smi>, Smi, Object>(result)
    }

    #[inline]
    pub unsafe fn call_checked_smi(this: *mut Self, args: Handle<Smi>) -> DirectHandle<SwissNameDictionary> {
        let result = DirectHandle::<Object>::from_handle(Self::call_with_arg1_smi(this, args).to_handle_checked());
        cast::<DirectHandle<Object>, DirectHandle<SwissNameDictionary>, SwissNameDictionary, Object>(result)
    }

    #[inline]
    pub unsafe fn check_call_with_a_and_b_and_c(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
        c: DirectHandle<Object>,
    ) {
        Self::check_call_with_a_and_b_and_c_and_d(
            this,
            expected,
            a,
            b,
            c,
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn check_call_with_a_and_b(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
    ) {
        Self::check_call_with_a_and_b_and_c(
            this,
            expected,
            a,
            b,
            DirectHandle::<Object>::from_handle(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn check_call_with_a(this: *mut Self, expected: DirectHandle<Object>, a: DirectHandle<Object>) {
        Self::check_call_with_a_and_b(this, expected, a, DirectHandle::<Object>::from_handle(Self::undefined(this)));
    }

    #[inline]
    pub unsafe fn check_call(this: *mut Self, expected: DirectHandle<Object>) {
        Self::check_call_with_a(this, expected, DirectHandle::<Object>::from_handle(Self::undefined(this)));
    }

    #[inline]
    pub unsafe fn check_call_f64(this: *mut Self, expected: f64, a: f64, b: f64) {
        Self::check_call_with_a_and_b(
            this,
            DirectHandle::<Object>::from_handle(Self::new_number(this, expected)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, a)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, b)),
        );
    }

    #[inline]
    pub unsafe fn check_true(this: *mut Self, a: DirectHandle<Object>) {
        Self::check_call_with_a(this, DirectHandle::<Object>::from_handle(Self::true_value(this)), a);
    }

    #[inline]
    pub unsafe fn check_true_with_b(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        Self::check_call_with_a_and_b(this, DirectHandle::<Object>::from_handle(Self::true_value(this)), a, b);
    }

    #[inline]
    pub unsafe fn check_true_f64(this: *mut Self, a: f64, b: f64) {
        Self::check_call_with_a_and_b(
            this,
            DirectHandle::<Object>::from_handle(Self::true_value(this)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, a)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, b)),
        );
    }

    #[inline]
    pub unsafe fn check_false(this: *mut Self, a: DirectHandle<Object>) {
        Self::check_call_with_a(this, DirectHandle::<Object>::from_handle(Self::false_value(this)), a);
    }

    #[inline]
    pub unsafe fn check_false_with_b(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        Self::check_call_with_a_and_b(this, DirectHandle::<Object>::from_handle(Self::false_value(this)), a, b);
    }

    #[inline]
    pub unsafe fn check_false_f64(this: *mut Self, a: f64, b: f64) {
        Self::check_call_with_a_and_b(
            this,
            DirectHandle::<Object>::from_handle(Self::false_value(this)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, a)),
            DirectHandle::<Object>::from_handle(Self::new_number(this, b)),
        );
    }

    #[inline]
    pub unsafe fn build_function(ret: *mut basic_string<i8>, this: *mut Self, param_count: i32) {
        <basic_string<i8>>::construct_with_s(ret, c"(function(".as_ptr(), rt::zeroed!(allocator<i8>));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            <basic_string<i8>>::add_assign_i8(ret, b'a' as i8);
            for i in 1..param_count {
                <basic_string<i8>>::add_assign_i8(ret, b',' as i8);
                <basic_string<i8>>::add_assign_i8(ret, (b'a' as i32).wrapping_add(i) as i8);
            }
        }
        <basic_string<i8>>::add_assign_2(ret, c"){})".as_ptr());
        core::mem::forget(_function_string);
    }
}

pub trait Call<Arg1, Args0>: Sized {
    unsafe fn call(this: *mut FunctionTester, arg1: Arg1, args: Args0) -> MaybeHandle<Object>;
}

impl Call<DirectHandle<SwissNameDictionary>, DirectHandle<Name>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1::<DirectHandle<SwissNameDictionary>, DirectHandle<Name>, SwissNameDictionary, Name>(
            this, arg1, args,
        )
    }
}

impl Call<Handle<Object>, Handle<Object>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Object>, args: Handle<Object>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1::<Handle<Object>, Handle<Object>, Object, Object>(this, arg1, args)
    }
}

impl Call<DirectHandle<SwissNameDictionary>, Handle<Smi>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: DirectHandle<SwissNameDictionary>, args: Handle<Smi>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_smi_swiss_name_dictionary(this, arg1, args)
    }
}

impl Call<Handle<Code>, Handle<FixedArray>> for FunctionTester {
    #[inline(always)]
    unsafe fn call(this: *mut Self, arg1: Handle<Code>, args: Handle<FixedArray>) -> MaybeHandle<Object> {
        FunctionTester::call_with_arg1_fixed_array(this, arg1, args)
    }
}

pub unsafe fn compile_run(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let v8_isolate = isolate as *mut v8_isolate::Isolate;
    let context = v8_isolate::Isolate::get_current_context(v8_isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<v8_primitive::String>::to_local_checked(&mut v8_primitive::String::new_from_utf8(
            v8_isolate,
            source,
            NewStringType::Normal,
            -1,
        )),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
}

impl FunctionTester {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, source: *const i8, flags: u32) {
        (*this).isolate = isolate;
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        (*this).function = Self::new_function(this, source);
        (*this).flags = flags;
        Self::compile(this, (*this).function);
        let supported_flags = OptimizedCompilationInfo::INLINING;
        check_eq_2!(0, (*this).flags & !supported_flags, c"0u == flags_ & ~supported_flags");
    }

    pub unsafe fn construct_with_graph(this: *mut Self, isolate: *mut Isolate, graph: *mut TFGraph, param_count: i32) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t, basic_string<i8>);
            Self::build_function(t.p(), this, param_count);
            Self::new_function(this, <basic_string<i8>>::c_str(t.live()))
        };
        (*this).flags = 0;
        Self::compile_graph(this, graph);
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn construct_with_code(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        param_count: i32,
    ) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t, basic_string<i8>);
            FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
            Self::build_function(t.p(), this, param_count);
            Self::new_function(this, <basic_string<i8>>::c_str(t.live()))
        };
        (*this).flags = 0;
        check_le_2!(0, param_count, c"0 <= param_count");
        check!(!code.is_null(), c"!code.is_null()");
        Self::compile(this, (*this).function);
        JSFunction::update_code(
            (*this).function.arrow().arrow(),
            isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn check_throws(this: *mut Self, a: DirectHandle<Object>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result =
            MaybeDirectHandle::<Object>::from_maybe_handle(Self::call_with_arg1_object_direct_handle(this, a));
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_with_b(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(
            Self::call_with_arg1_object_direct_handle_object(this, a, b),
        );
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_return_message(this: *mut Self, a: DirectHandle<Object>) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result =
            MaybeDirectHandle::<Object>::from_maybe_handle(Self::call_with_arg1_object_direct_handle(this, a));
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!TryCatch::message(try_catch).base.base.is_empty(), c"!try_catch.Message().IsEmpty()");
        TryCatch::message(try_catch)
    }

    pub unsafe fn check_throws_return_message_with_b(
        this: *mut Self,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
    ) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct((*this).isolate as *mut v8_isolate::Isolate));
        let no_result = MaybeDirectHandle::<Object>::from_maybe_handle(
            Self::call_with_arg1_object_direct_handle_object(this, a, b),
        );
        check!(Isolate::has_exception((*this).isolate), c"isolate->has_exception()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!TryCatch::message(try_catch).base.base.is_empty(), c"!try_catch.Message().IsEmpty()");
        TryCatch::message(try_catch)
    }

    pub unsafe fn check_call_with_a_and_b_and_c_and_d(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
        c: DirectHandle<Object>,
        d: DirectHandle<Object>,
    ) {
        let result = DirectHandle::<Object>::from_handle(
            Self::call_with_arg1_object_direct_handle_object_object(this, a, b, c, d).to_handle_checked(),
        );
        check!(
            Object::same_value(expected.deref_object(), result.deref_object()),
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn new_function(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(Utils::open_handle_function(Local::<
            Function,
        >::deref(
            &Local::<Function>::cast(compile_run((*this).isolate, source)),
        )))
    }

    pub unsafe fn new_object(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        cast::<Handle<JSReceiver>, Handle<JSObject>, JSObject, JSReceiver>(Utils::open_handle_object(Local::<
            v8_object::Object,
        >::deref(
            &Local::<v8_object::Object>::cast(compile_run((*this).isolate, source)),
        )))
    }

    pub unsafe fn new_string(this: *mut Self, string: *const i8) -> Handle<String> {
        Factory::internalize_utf8_string(
            Isolate::factory((*this).isolate),
            basic_string_view::<i8, CharTraitsI8>::from_s(string),
        )
    }

    pub unsafe fn new_number(this: *mut Self, value: f64) -> Handle<Object> {
        Handle::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            value,
        ))
    }

    pub unsafe fn infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle_heap_number(FactoryBase::<Factory>::infinity_value::<Isolate>(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn minus_infinity(this: *mut Self) -> DirectHandle<Object> {
        DirectHandle::from_handle(Self::new_number(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<HeapNumber>(FactoryBase::<Factory>::nan_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<Undefined>(FactoryBase::<Factory>::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn null(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<Null>(FactoryBase::<Factory>::null_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn true_value(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<True>(FactoryBase::<Factory>::true_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn false_value(this: *mut Self) -> Handle<Object> {
        Handle::from_handle::<False>(FactoryBase::<Factory>::false_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>
        ))
    }

    pub unsafe fn compile(this: *mut Self, f: Handle<JSFunction>) -> Handle<JSFunction> {
        rt::object!(zone = Zone::construct(Isolate::allocator((*this).isolate), c"Compile".as_ptr()));
        Self::optimize(this, f, zone, (*this).flags)
    }

    /// Compile the given machine graph instead of the source of the function
    /// and replace the JSFunction's code with the result.
    pub unsafe fn compile_graph(this: *mut Self, graph: *mut TFGraph) -> Handle<JSFunction> {
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared((*this).function.arrow().arrow()),
            (*this).isolate,
        );
        rt::object!(zone = Zone::construct(Isolate::allocator((*this).isolate), c"CompileGraph".as_ptr()));
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                zone,
                (*this).isolate,
                shared,
                (*this).function,
                CodeKind::TURBOFAN_JS
            )
        );
        let call_descriptor = Linkage::compute_incoming(zone, info);
        let code = DirectHandle::<Code>::from_handle(
            Pipeline::generate_code_for_testing_with_call_descriptor(
                info,
                (*this).isolate,
                call_descriptor,
                graph,
                &AssemblerOptions::default((*this).isolate),
                std::ptr::null_mut::<Schedule>(),
            )
            .to_handle_checked(),
        );
        JSFunction::update_optimized_code(
            (*this).function.arrow().arrow(),
            (*this).isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        (*this).function
    }

    /// Takes a JSFunction and runs it through the test version of the optimizing
    /// pipeline, allocating the temporary compilation artifacts in a given Zone.
    /// For possible {flags} values, look at OptimizedCompilationInfo::Flag.
    pub unsafe fn optimize(
        this: *mut Self,
        target_function: Handle<JSFunction>,
        zone: *mut Zone,
        flags: u32,
    ) -> Handle<JSFunction> {
        let shared = Handle::<SharedFunctionInfo>::with_object(
            JSFunction::shared(target_function.arrow().arrow()),
            (*this).isolate,
        );
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_isolate(shared.arrow().arrow(), (*this).isolate);
        check!(is_compiled_scope.is_compiled() || Compiler::compile((*this).isolate, DirectHandle::<JSFunction>::from_handle(target_function), ClearExceptionFlag::CLEAR_EXCEPTION, &raw mut is_compiled_scope), c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, target_function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
        check_not_null!(zone, c"(zone) != nullptr");
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                zone,
                (*this).isolate,
                shared,
                target_function,
                CodeKind::TURBOFAN_JS
            )
        );
        if (flags & !OptimizedCompilationInfo::INLINING) != 0 {
            unimplemented!();
        }
        if (flags & OptimizedCompilationInfo::INLINING) != 0 {
            OptimizedCompilationInfo::set_inlining(info);
        }
        check!(
            SharedFunctionInfo::has_bytecode_array(OptimizedCompilationInfo::shared_info(info).arrow().arrow()),
            c"info.shared_info()->HasBytecodeArray()"
        );
        JSFunction::ensure_feedback_vector(
            (*this).isolate,
            DirectHandle::<JSFunction>::from_handle(target_function),
            &raw mut is_compiled_scope,
        );
        let code = DirectHandle::<Code>::from_handle(
            Pipeline::generate_code_for_testing(info, (*this).isolate).to_handle_checked(),
        );
        JSFunction::update_optimized_code(
            target_function.arrow().arrow(),
            (*this).isolate,
            code.deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        target_function
    }
}
