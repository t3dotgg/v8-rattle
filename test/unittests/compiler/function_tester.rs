// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/function-tester.cc, test/unittests/compiler/function-tester.h

use crate::include::{v8_isolate, v8_object, v8_primitive};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::Local;
use crate::include::v8_message::Message;
use crate::include::v8_primitive::NewStringType;
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, check_le, check_not_null, unimplemented};
use crate::src::base::vector::Vector;
use crate::src::builtins::builtins_utils::New;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::{ClearExceptionFlag, Compiler};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub isolate: Ptr<Isolate>,
    pub function: Handle_2<JSFunction>,
    pub flags: u32,
}

impl FunctionTester {
    #[inline]
    pub unsafe fn call(&self) -> MaybeHandle<Object> {
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::new(),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_bigint(&self, arg1: DirectHandle<BigInt>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_bigint(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_boolean(&self, arg1: DirectHandle<Boolean>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_boolean(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_heap_number(&self, arg1: DirectHandle<HeapNumber>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_heap_number(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle_object_object(
        &self,
        arg1: DirectHandle<Object, Handle<Object>>,
        args: DirectHandle<Object, Handle<Object>>,
        args_2: DirectHandle<Object, Handle<Object>>,
        args_3: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [arg1, args, args_2, args_3];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle_object(
        &self,
        arg1: DirectHandle<Object, Handle<Object>>,
        args: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [arg1, args];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_direct_handle(
        &self,
        arg1: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] = [arg1];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_direct_handle(&self, arg1: DirectHandle<Smi, Handle<Smi>>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_smi(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_name_object(
        &self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
        args_2: DirectHandle<Object, Handle<Object>>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
            args_2,
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_3),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_name_swiss_name_dictionary(
        &self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_name(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_handle_object(
        &self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
        args_2: DirectHandle<Object, Handle<Object>>,
        args_3: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
            args_2,
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args_3),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_handle_swiss_name_dictionary(
        &self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_direct_handle_swiss_name_dictionary(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_smi(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_swiss_name_dictionary(
        &self,
        arg1: DirectHandle<SwissNameDictionary>,
    ) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_swiss_name_dictionary(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_undefined(&self, arg1: DirectHandle<Undefined>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_direct_handle_undefined(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_fixed_array(
        &self,
        arg1: Handle_2<Code>,
        args: Handle_2<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle_code(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle_fixed_array(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_js_function(&self, arg1: Handle_2<JSFunction>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_js_function(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_handle_object_object(
        &self,
        arg1: Handle<Object>,
        args: Handle<Object>,
        args_2: Handle<Object>,
        args_3: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (3usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 4] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_2),
            DirectHandle::<Object, Handle<Object>>::from_handle(args_3),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_handle_object(
        &self,
        arg1: Handle<Object>,
        args: Handle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = (1usize + 1) as i32;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 2] = [
            DirectHandle::<Object, Handle<Object>>::from_handle(arg1),
            DirectHandle::<Object, Handle<Object>>::from_handle(args),
        ];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_object_handle(&self, arg1: Handle<Object>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_smi_handle(&self, arg1: Handle<Smi>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_smi(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_with_arg1_string(&self, arg1: Handle_2<String>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object, Handle<Object>>; 1] =
            [DirectHandle::<Object, Handle<Object>>::from_handle_string(arg1)];
        Execution::call(
            self.isolate,
            DirectHandle::from_handle_js_function(self.function),
            DirectHandle::from_handle(self.undefined()),
            Vector::with_data(call_args.p().cast(), nof_args as usize),
        )
    }

    #[inline]
    pub unsafe fn call_checked<T: Copy, U: Copy>(&self) -> DirectHandle<T, U>
    where
        U: New,
    {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(self.call().to_handle_checked_2());
        cast::<T, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_2<T: Copy, Args0: Copy, Args1: Copy, U: Copy>(
        &self,
        args: Args0,
        args_2: Args1,
    ) -> DirectHandle<T, U>
    where
        Self: CallSwissNameDictionary<Args0, Args1>,
        U: New,
    {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            <Self as CallSwissNameDictionary<Args0, Args1>>::call(self, args, args_2).to_handle_checked_2(),
        );
        cast::<T, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_3<T: Copy, Args0: Copy, U: Copy>(&self, args: Args0) -> DirectHandle<T, U>
    where
        Self: Call<Args0>,
        U: New,
    {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            <Self as Call<Args0>>::call(self, args).to_handle_checked_2(),
        );
        cast::<T, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn call_checked_name(
        &self,
        args: DirectHandle<SwissNameDictionary>,
        args_2: DirectHandle<Name>,
        args_3: DirectHandle<Object, Handle<Object>>,
        args_4: Handle<Smi>,
    ) -> DirectHandle<Boolean> {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            self.call_with_arg1_name_object(args, args_2, args_3, args_4).to_handle_checked_2(),
        );
        cast::<Boolean, Object, _, _>(result)
    }

    #[inline]
    pub unsafe fn check_call_with_object_and_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
        c: DirectHandle<Object, Handle<Object>>,
    ) {
        self.check_call_with_object_and_object_and_object_and_object(
            expected,
            a,
            b,
            c,
            DirectHandle::from_handle(self.undefined()),
        );
    }

    #[inline]
    pub unsafe fn check_call_with_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
    ) {
        self.check_call_with_object_and_object_and_object(expected, a, b, DirectHandle::from_handle(self.undefined()));
    }

    #[inline]
    pub unsafe fn check_call_with_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: DirectHandle<Object, Handle<Object>>,
    ) {
        self.check_call_with_object_and_object(expected, a, DirectHandle::from_handle(self.undefined()));
    }

    #[inline]
    pub unsafe fn check_call(&self, expected: DirectHandle<Object, Handle<Object>>) {
        self.check_call_with_object(expected, DirectHandle::from_handle(self.undefined()));
    }

    #[inline]
    pub unsafe fn check_call_f64(&self, expected: f64, a: f64, b: f64) {
        self.check_call_with_object_and_object(
            DirectHandle::from_handle(self.new_number(expected)),
            DirectHandle::from_handle(self.new_number(a)),
            DirectHandle::from_handle(self.new_number(b)),
        );
    }

    #[inline]
    pub unsafe fn check_true(&self, a: DirectHandle<Object, Handle<Object>>) {
        self.check_call_with_object(DirectHandle::from_handle(self.true_value()), a);
    }

    #[inline]
    pub unsafe fn check_true_with_object(
        &self,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
    ) {
        self.check_call_with_object_and_object(DirectHandle::from_handle(self.true_value()), a, b);
    }

    #[inline]
    pub unsafe fn check_true_f64(&self, a: f64, b: f64) {
        self.check_call_with_object_and_object(
            DirectHandle::from_handle(self.true_value()),
            DirectHandle::from_handle(self.new_number(a)),
            DirectHandle::from_handle(self.new_number(b)),
        );
    }

    #[inline]
    pub unsafe fn check_false(&self, a: DirectHandle<Object, Handle<Object>>) {
        self.check_call_with_object(DirectHandle::from_handle(self.false_value()), a);
    }

    #[inline]
    pub unsafe fn check_false_with_object(
        &self,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
    ) {
        self.check_call_with_object_and_object(DirectHandle::from_handle(self.false_value()), a, b);
    }

    #[inline]
    pub unsafe fn check_false_f64(&self, a: f64, b: f64) {
        self.check_call_with_object_and_object(
            DirectHandle::from_handle(self.false_value()),
            DirectHandle::from_handle(self.new_number(a)),
            DirectHandle::from_handle(self.new_number(b)),
        );
    }

    #[inline]
    pub unsafe fn build_function(&self, ret: Ptr<string>, param_count: i32) {
        *ret.m() = string::with_value(c"(function(".p(), rt::zeroed!(allocator<i8>));
        let _function_string = rt::guard(ret);
        if param_count > 0 {
            ret.add_assign_i8(b'a' as i8);
            for i in 1..param_count {
                ret.add_assign_i8(b',' as i8);
                ret.add_assign_i8((b'a' as i32).wrapping_add(i) as i8);
            }
        }
        ret.add_assign_2(c"){})".p());
        core::mem::forget(_function_string);
    }
}

rt::forward!(FunctionTester as Call<DirectHandle<BigInt>>: call(&self, arg1: DirectHandle<BigInt>) -> MaybeHandle<Object> = Self::call_with_arg1_bigint);
rt::forward!(FunctionTester as Call<DirectHandle<Boolean>>: call(&self, arg1: DirectHandle<Boolean>) -> MaybeHandle<Object> = Self::call_with_arg1_boolean);
rt::forward!(FunctionTester as Call<DirectHandle<HeapNumber>>: call(&self, arg1: DirectHandle<HeapNumber>) -> MaybeHandle<Object> = Self::call_with_arg1_heap_number);
rt::forward!(FunctionTester as Call<DirectHandle<Smi, Handle<Smi>>>: call(&self, arg1: DirectHandle<Smi, Handle<Smi>>) -> MaybeHandle<Object> = Self::call_with_arg1_smi_direct_handle);
rt::forward!(FunctionTester as CallSwissNameDictionary<DirectHandle<SwissNameDictionary>, DirectHandle<Name>>: call(&self, arg1: DirectHandle<SwissNameDictionary>, args: DirectHandle<Name>) -> MaybeHandle<Object> = Self::call_with_arg1_name_swiss_name_dictionary);
rt::forward!(FunctionTester as CallSwissNameDictionary<DirectHandle<SwissNameDictionary>, Handle<Smi>>: call(&self, arg1: DirectHandle<SwissNameDictionary>, args: Handle<Smi>) -> MaybeHandle<Object> = Self::call_with_arg1_smi_handle_swiss_name_dictionary);
rt::forward!(FunctionTester as Call<DirectHandle<SwissNameDictionary>>: call(&self, arg1: DirectHandle<SwissNameDictionary>) -> MaybeHandle<Object> = Self::call_with_arg1_swiss_name_dictionary);
rt::forward!(FunctionTester as Call<DirectHandle<Undefined>>: call(&self, arg1: DirectHandle<Undefined>) -> MaybeHandle<Object> = Self::call_with_arg1_undefined);
rt::forward!(FunctionTester as CallSwissNameDictionary<Handle_2<Code>, Handle_2<FixedArray>>: call(&self, arg1: Handle_2<Code>, args: Handle_2<FixedArray>) -> MaybeHandle<Object> = Self::call_with_arg1_fixed_array);
rt::forward!(FunctionTester as Call<Handle<Smi>>: call(&self, arg1: Handle<Smi>) -> MaybeHandle<Object> = Self::call_with_arg1_smi_handle);
rt::forward!(FunctionTester as Call<Handle_2<String>>: call(&self, arg1: Handle_2<String>) -> MaybeHandle<Object> = Self::call_with_arg1_string);

pub trait Call<Arg1>: Sized {
    unsafe fn call(&self, arg1: Arg1) -> MaybeHandle<Object>;
}

pub trait CallSwissNameDictionary<Arg1, Args0>: Sized {
    unsafe fn call(&self, arg1: Arg1, args: Args0) -> MaybeHandle<Object>;
}

pub unsafe fn compile_run(isolate: Ptr<Isolate>, source: Ptr<i8>) -> Local<Value> {
    let v8_isolate = isolate.cast::<v8_isolate::Isolate>();
    let context = v8_isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(
        context,
        Ptr::to(&mut v8_primitive::String::new_from_utf8(v8_isolate, source, NewStringType::Normal, -1))
            .to_local_checked(),
        Ptr::null(),
    ))
    .to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

impl FunctionTester {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, source: Ptr<i8>, flags: u32) {
        self.m().isolate = isolate;
        V8_FLAGS.allow_natives_syntax.set(true);
        self.m().function = self.new_function(source);
        self.m().flags = flags;
        self.compile(self.function);
        let supported_flags = OptimizedCompilationInfo::INLINING;
        check_eq!(0, self.flags & !supported_flags, c"0u == flags_ & ~supported_flags");
    }

    pub unsafe fn construct_with_graph(&self, isolate: Ptr<Isolate>, graph: Ptr<TFGraph>, param_count: i32) {
        self.m().isolate = isolate;
        self.m().function = {
            rt::object!(string, t = self.build_function(param_count));
            self.new_function(t.c_str())
        };
        self.m().flags = 0;
        self.compile_graph(graph);
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn construct_with_code(&self, isolate: Ptr<Isolate>, code: DirectHandle<Code>, param_count: i32) {
        self.m().isolate = isolate;
        self.m().function = {
            V8_FLAGS.allow_natives_syntax.set(true);
            rt::object!(string, t = self.build_function(param_count));
            self.new_function(t.c_str())
        };
        self.m().flags = 0;
        check_le!(0, param_count, c"0 <= param_count");
        check!(!code.is_null(), c"!code.is_null()");
        self.compile(self.function);
        self.function.update_code(isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn check_throws(&self, a: DirectHandle<Object, Handle<Object>>) {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_object_direct_handle(a));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_with_object(
        &self,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
    ) {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_object_direct_handle_object(a, b));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
    }

    pub unsafe fn check_throws_return_message(&self, a: DirectHandle<Object, Handle<Object>>) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_object_direct_handle(a));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!try_catch.message().base.is_empty(), c"!try_catch.Message().IsEmpty()");
        try_catch.message()
    }

    pub unsafe fn check_throws_return_message_with_object(
        &self,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
    ) -> Local<Message> {
        rt::object!(try_catch = TryCatch::construct(self.isolate.cast()));
        let no_result = MaybeDirectHandle::from_maybe_handle(self.call_with_arg1_object_direct_handle_object(a, b));
        check!(self.isolate.has_exception(), c"isolate->has_exception()");
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(no_result.is_null(), c"no_result.is_null()");
        check!(!try_catch.message().base.is_empty(), c"!try_catch.Message().IsEmpty()");
        try_catch.message()
    }

    pub unsafe fn check_call_with_object_and_object_and_object_and_object(
        &self,
        expected: DirectHandle<Object, Handle<Object>>,
        a: DirectHandle<Object, Handle<Object>>,
        b: DirectHandle<Object, Handle<Object>>,
        c: DirectHandle<Object, Handle<Object>>,
        d: DirectHandle<Object, Handle<Object>>,
    ) {
        let result = DirectHandle::<Object, Handle<Object>>::from_handle(
            self.call_with_arg1_object_direct_handle_object_object(a, b, c, d).to_handle_checked_2(),
        );
        check!(
            Object::same_value(expected.deref_object(), result.deref_object()),
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn new_function(&self, source: Ptr<i8>) -> Handle_2<JSFunction> {
        cast::<JSFunction, JSReceiver, _, _>(Utils::open_handle_function(
            Local::<Function>::cast(compile_run(self.isolate, source)).deref(),
        ))
    }

    pub unsafe fn new_object(&self, source: Ptr<i8>) -> Handle_2<JSObject> {
        cast::<JSObject, JSReceiver, _, _>(Utils::open_handle_object(
            Local::<v8_object::Object>::cast(compile_run(self.isolate, source)).deref(),
        ))
    }

    pub unsafe fn new_string(&self, string: Ptr<i8>) -> Handle_2<String> {
        self.isolate.factory().internalize_utf8_string(string_view::from_value(string))
    }

    pub unsafe fn new_number(&self, value: f64) -> Handle<Object> {
        Handle::from_handle_number(self.isolate.factory().new_number_young(value))
    }

    pub unsafe fn infinity(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_heap_number(self.isolate.factory().infinity_value())
    }

    pub unsafe fn minus_infinity(&self) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle(self.new_number(-f64::INFINITY))
    }

    pub unsafe fn nan(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().nan_value()) }

    pub unsafe fn undefined(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().undefined_value()) }

    pub unsafe fn null(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().null_value()) }

    pub unsafe fn true_value(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().true_value()) }

    pub unsafe fn false_value(&self) -> Handle<Object> { Handle::from_handle(self.isolate.factory().false_value()) }

    pub unsafe fn compile(&self, f: Handle_2<JSFunction>) -> Handle_2<JSFunction> {
        rt::object!(zone = Zone::construct(self.isolate.allocator(), c"Compile".p()));
        self.optimize(f, zone, self.flags)
    }

    /// Compile the given machine graph instead of the source of the function
    /// and replace the JSFunction's code with the result.
    pub unsafe fn compile_graph(&self, graph: Ptr<TFGraph>) -> Handle_2<JSFunction> {
        let shared = Handle_2::with_object(self.function.shared(), self.isolate);
        rt::object!(zone = Zone::construct(self.isolate.allocator(), c"CompileGraph".p()));
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                zone,
                self.isolate,
                shared,
                self.function,
                CodeKind::TURBOFAN_JS
            )
        );
        let call_descriptor = Linkage::compute_incoming(zone, info);
        let code = <DirectHandle<Code>>::from_handle(
            Pipeline::generate_code_for_testing_with_call_descriptor(
                info,
                self.isolate,
                call_descriptor,
                graph,
                Ptr::to(&mut AssemblerOptions::default(self.isolate)),
                Ptr::null(),
            )
            .to_handle_checked(),
        );
        self.function.update_optimized_code(self.isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.function
    }

    /// Takes a JSFunction and runs it through the test version of the optimizing
    /// pipeline, allocating the temporary compilation artifacts in a given Zone.
    /// For possible {flags} values, look at OptimizedCompilationInfo::Flag.
    pub unsafe fn optimize(
        &self,
        target_function: Handle_2<JSFunction>,
        zone: Ptr<Zone>,
        flags: u32,
    ) -> Handle_2<JSFunction> {
        let shared = Handle_2::with_object(target_function.shared(), self.isolate);
        let mut is_compiled_scope = shared.is_compiled_scope_isolate(self.isolate);
        check!(is_compiled_scope.is_compiled() || Compiler::compile(self.isolate, DirectHandle::from_handle(target_function), ClearExceptionFlag::CLEAR_EXCEPTION, is_compiled_scope.p()), c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, target_function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
        check_not_null!(zone, c"(zone) != nullptr");
        rt::object!(
            info = OptimizedCompilationInfo::construct_with_zone(
                zone,
                self.isolate,
                shared,
                target_function,
                CodeKind::TURBOFAN_JS
            )
        );
        if (flags & !OptimizedCompilationInfo::INLINING) != 0 {
            unimplemented!();
        }
        if (flags & OptimizedCompilationInfo::INLINING) != 0 {
            info.set_inlining();
        }
        check!(info.shared_info().has_bytecode_array(), c"info.shared_info()->HasBytecodeArray()");
        JSFunction::ensure_feedback_vector(
            self.isolate,
            DirectHandle::from_handle(target_function),
            is_compiled_scope.p(),
        );
        let code = <DirectHandle<Code>>::from_handle(
            Pipeline::generate_code_for_testing(info, self.isolate).to_handle_checked(),
        );
        target_function.update_optimized_code(self.isolate, code.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        target_function
    }
}
