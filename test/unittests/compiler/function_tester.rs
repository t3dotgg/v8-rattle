// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/function-tester.cc, test/unittests/compiler/function-tester.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_function::Function;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::{Message, ScriptOrigin};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpLEImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_88ed3, kUnimplementedCodeMessage,
};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::{Boolean, False, Null, True, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_name_dictionary::SwissNameDictionary;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::zone::zone::Zone;

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate);
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            v8_isolate,
            source,
            new_string_type::kNormal,
            -1,
        )),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(Local::<Script>::op_arrow(&raw const script), context))
}

impl FunctionTester {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, source: *const i8, flags: u32) {
        (*this).isolate = isolate;
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        (*this).function = Self::NewFunction(this, source);
        (*this).flags_ = flags;
        Self::Compile(this, (*this).function);
        let supported_flags = OptimizedCompilationInfo::kInlining;
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(0, (*this).flags_ & !supported_flags);
        rt::check!(_cmp, V8_Fatal, c"0u == flags_ & ~supported_flags");
    }

    pub unsafe fn ctor_TFGraph_ptr(this: *mut Self, isolate: *mut Isolate, graph: *mut TFGraph, param_count: i32) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t_1, basic_string<i8>);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()))
        };
        (*this).flags_ = 0;
        Self::CompileGraph(this, graph);
    }

    /// Assumes JSTrampolineDescriptor call interface.
    /// TODO(ishell): deduce param count from Code object and make sure it works
    /// for kDontAdaptArgumentsSentinel.
    pub unsafe fn ctor_DirectHandle_Code(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        param_count: i32,
    ) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t_1, basic_string<i8>);
            FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, <basic_string<i8>>::__Cr_c_str_const_e0295(t_1.live()))
        };
        (*this).flags_ = 0;
        let _cmp = CmpLEImpl_i32_i32(0, param_count);
        rt::check!(_cmp, V8_Fatal, c"0 <= param_count");
        rt::check!(!code.is_null(), V8_Fatal, c"!code.is_null()");
        Self::Compile(this, (*this).function);
        JSFunction::UpdateCode(
            (*this).function.internal_op_arrow_const_e867b().op_arrow(),
            isolate,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn CheckThrows(this: *mut Self, a: DirectHandle<Object>) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_DirectHandle_Object(this, a));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrows_DirectHandle_Object(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_67ea(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self, a: DirectHandle<Object>) -> Local<Message> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_DirectHandle_Object(this, a));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(!TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"!try_catch.Message().IsEmpty()");
        TryCatch::Message(try_catch)
    }

    pub unsafe fn CheckThrowsReturnMessage_DirectHandle_Object(
        this: *mut Self,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
    ) -> Local<Message> {
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(try_catch);
        let no_result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(Self::Call_67ea(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
        rt::check!(!TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"!try_catch.Message().IsEmpty()");
        TryCatch::Message(try_catch)
    }

    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_579ce(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
        c: DirectHandle<Object>,
        d: DirectHandle<Object>,
    ) {
        let result =
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call_7d68(this, a, b, c, d).ToHandleChecked());
        rt::check!(
            Object::SameValue(expected.internal_op_deref_const_1a7e3(), result.internal_op_deref_const_1a7e3()),
            V8_Fatal,
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn NewFunction(this: *mut Self, source: *const i8) -> Handle<JSFunction> {
        internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSFunction>(
            Utils::OpenHandle_Function_ptr(
                Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                    (*this).isolate,
                    source,
                ))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewObject(this: *mut Self, source: *const i8) -> Handle<JSObject> {
        internal_Cast_T_SourceLocation_520_d4b93::<JSReceiver, JSObject>(
            Utils::OpenHandle_Object_ptr(
                Local::<crate::include::v8_object::Object>::op_deref(
                    &Local::<crate::include::v8_object::Object>::v8_Cast_T_416_d5435::<Value>(CompileRun(
                        (*this).isolate,
                        source,
                    )),
                ),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewString(this: *mut Self, string: *const i8) -> Handle<crate::src::objects::string::String_> {
        Factory::InternalizeUtf8String(
            Isolate::factory((*this).isolate),
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(string),
        )
    }

    pub unsafe fn NewNumber(this: *mut Self, value: f64) -> Handle<Object> {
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
        DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<HeapNumber>(FactoryBase::<Factory>::internal_nan_value_cf2f3(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<Undefined>(FactoryBase::<Factory>::internal_undefined_value_cd139(
            Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
        ))
    }

    pub unsafe fn null(this: *mut Self) -> Handle<Object> {
        Handle::<Object>::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(Isolate::factory(
            (*this).isolate,
        )
            as *mut FactoryBase<Factory>))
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
        Self::Optimize(this, f, zone, (*this).flags_)
    }

    /// Compile the given machine graph instead of the source of the function
    /// and replace the JSFunction's code with the result.
    pub unsafe fn CompileGraph(this: *mut Self, graph: *mut TFGraph) -> Handle<JSFunction> {
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared((*this).function.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate,
        );
        rt::local!(zone, Zone);
        Zone::ctor(zone, Isolate::allocator((*this).isolate), c"CompileGraph".as_ptr());
        let _zone = rt::guard(zone);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            zone,
            (*this).isolate,
            shared,
            (*this).function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        let call_descriptor = Linkage::ComputeIncoming(zone, info);
        let code = DirectHandle::<Code>::internal_new_T_674_f08ef(
            Pipeline::GenerateCodeForTesting_CallDescriptor_ptr(
                info,
                (*this).isolate,
                call_descriptor,
                graph,
                &AssemblerOptions::Default_((*this).isolate),
                std::ptr::null_mut::<Schedule>(),
            )
            .ToHandleChecked(),
        );
        JSFunction::UpdateOptimizedCode(
            (*this).function.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        (*this).function
    }

    /// Takes a JSFunction and runs it through the test version of the optimizing
    /// pipeline, allocating the temporary compilation artifacts in a given Zone.
    /// For possible {flags} values, look at OptimizedCompilationInfo::Flag.
    pub unsafe fn Optimize(
        this: *mut Self,
        target_function: Handle<JSFunction>,
        zone: *mut Zone,
        flags: u32,
    ) -> Handle<JSFunction> {
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(target_function.internal_op_arrow_const_e867b().op_arrow()),
            (*this).isolate,
        );
        let mut is_compiled_scope = SharedFunctionInfo::is_compiled_scope_Isolate(
            shared.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate,
        );
        rt::check!(is_compiled_scope.is_compiled() || Compiler::Compile((*this).isolate, DirectHandle::<JSFunction>::internal_new_T_674_f08ef(target_function), Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope), V8_Fatal, c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, target_function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
        rt::check!(!zone.is_null(), V8_Fatal, c"(zone) != nullptr");
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            zone,
            (*this).isolate,
            shared,
            target_function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        if (flags & !OptimizedCompilationInfo::kInlining) != 0 {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        if (flags & OptimizedCompilationInfo::kInlining) != 0 {
            OptimizedCompilationInfo::set_inlining(info);
        }
        rt::check!(
            SharedFunctionInfo::HasBytecodeArray(
                OptimizedCompilationInfo::shared_info(info).internal_op_arrow_const_e867b().op_arrow()
            ),
            V8_Fatal,
            c"info.shared_info()->HasBytecodeArray()"
        );
        JSFunction::EnsureFeedbackVector(
            (*this).isolate,
            DirectHandle::<JSFunction>::internal_new_T_674_f08ef(target_function),
            &raw mut is_compiled_scope,
        );
        let code = DirectHandle::<Code>::internal_new_T_674_f08ef(
            Pipeline::GenerateCodeForTesting(info, (*this).isolate).ToHandleChecked(),
        );
        JSFunction::UpdateOptimizedCode(
            target_function.internal_op_arrow_const_e867b().op_arrow(),
            (*this).isolate,
            code.internal_op_deref_const_6bcd5(),
            UPDATE_WRITE_BARRIER,
        );
        target_function
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub isolate: *mut Isolate,
    pub function: Handle<JSFunction>,
    pub flags_: u32,
}

impl FunctionTester {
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
    pub unsafe fn compiler_Call_T_43_77b97<T: Copy>(this: *mut Self, arg1: DirectHandle<T>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [DirectHandle::<Object>::new_T_669::<T>(arg1)];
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
    pub unsafe fn compiler_Call_T_43_024cf<T: Copy>(this: *mut Self, arg1: Handle<T>) -> MaybeHandle<Object> {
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
    pub unsafe fn CallChecked<T: Copy>(this: *mut Self) -> DirectHandle<T> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call(this).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, T>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_DirectHandle_SwissNameDictionary<T: Copy>(
        this: *mut Self,
        args: DirectHandle<SwissNameDictionary>,
        args_2: Handle<Smi>,
    ) -> DirectHandle<T> {
        let result =
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call_e8e1(this, args, args_2).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, T>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CallChecked_T_51_141d3<T: Copy, T_2: Copy>(
        this: *mut Self,
        args: DirectHandle<T>,
    ) -> DirectHandle<T_2> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::compiler_Call_T_43_77b97::<T>(this, args).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, T_2>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CallChecked_T_51_7b0ed<T: Copy, T_2: Copy>(
        this: *mut Self,
        args: Handle<T>,
    ) -> DirectHandle<T_2> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::compiler_Call_T_43_024cf::<T>(this, args).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, T_2>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn Call_7d68(
        this: *mut Self,
        arg1: DirectHandle<Object>,
        args: DirectHandle<Object>,
        args_3: DirectHandle<Object>,
        args_4: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [arg1, args, args_3, args_4];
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
    pub unsafe fn Call_67ea(
        this: *mut Self,
        arg1: DirectHandle<Object>,
        args: DirectHandle<Object>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [arg1, args];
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
    pub unsafe fn Call_DirectHandle_Object(this: *mut Self, arg1: DirectHandle<Object>) -> MaybeHandle<Object> {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle<Object>; 1] = [arg1];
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
    pub unsafe fn Call_b2a4(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::new_T_669::<SwissNameDictionary>(arg1),
            DirectHandle::<Object>::new_T_669::<Name>(args),
            args_3,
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
    pub unsafe fn Call_bddc(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: DirectHandle<Name>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::new_T_669::<SwissNameDictionary>(arg1),
            DirectHandle::<Object>::new_T_669::<Name>(args),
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
    pub unsafe fn Call_90ba(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 4] = [
            DirectHandle::<Object>::new_T_669::<SwissNameDictionary>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Smi>(args),
            args_3,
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
    pub unsafe fn Call_e8e1(
        this: *mut Self,
        arg1: DirectHandle<SwissNameDictionary>,
        args: Handle<Smi>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::new_T_669::<SwissNameDictionary>(arg1),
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
    pub unsafe fn Call_Handle_Code_Handle_FixedArray(
        this: *mut Self,
        arg1: Handle<Code>,
        args: Handle<FixedArray>,
    ) -> MaybeHandle<Object> {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle<Object>; 2] = [
            DirectHandle::<Object>::internal_new_T_674_84c5b::<Code>(arg1),
            DirectHandle::<Object>::internal_new_T_674_84c5b::<FixedArray>(args),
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
    pub unsafe fn Call_Handle_Object_f92c(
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
    pub unsafe fn CallChecked_Boolean_81e3(
        this: *mut Self,
        args: DirectHandle<SwissNameDictionary>,
        args_2: DirectHandle<Name>,
        args_3: DirectHandle<Object>,
        args_4: Handle<Smi>,
    ) -> DirectHandle<Boolean> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_b2a4(this, args, args_2, args_3, args_4).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, Boolean>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_FixedArray_081c(
        this: *mut Self,
        args: Handle<Code>,
        args_2: Handle<FixedArray>,
    ) -> DirectHandle<FixedArray> {
        let result = DirectHandle::<Object>::internal_new_T_674_f08ef(
            Self::Call_Handle_Code_Handle_FixedArray(this, args, args_2).ToHandleChecked(),
        );
        internal_Cast_T_SourceLocation_520_cef79::<Object, FixedArray>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_f92b(
        this: *mut Self,
        args: DirectHandle<SwissNameDictionary>,
        args_2: DirectHandle<Name>,
    ) -> DirectHandle<Smi> {
        let result =
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::Call_bddc(this, args, args_2).ToHandleChecked());
        internal_Cast_T_SourceLocation_520_cef79::<Object, Smi>(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_5153a(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
        c: DirectHandle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_579ce(
            this,
            expected,
            a,
            b,
            c,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
        b: DirectHandle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_5153a(
            this,
            expected,
            a,
            b,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall_DirectHandle_Object_DirectHandle_Object(
        this: *mut Self,
        expected: DirectHandle<Object>,
        a: DirectHandle<Object>,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            expected,
            a,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, expected: DirectHandle<Object>) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            expected,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall_f64(this: *mut Self, expected: f64, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, expected)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, a)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, b)),
        );
    }

    #[inline]
    pub unsafe fn CheckTrue(this: *mut Self, a: DirectHandle<Object>) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            a,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_DirectHandle_Object(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_f64(this: *mut Self, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::true_value(this)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, a)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, b)),
        );
    }

    #[inline]
    pub unsafe fn CheckFalse(this: *mut Self, a: DirectHandle<Object>) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::false_value(this)),
            a,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse_DirectHandle_Object(this: *mut Self, a: DirectHandle<Object>, b: DirectHandle<Object>) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::false_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse_f64(this: *mut Self, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::false_value(this)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, a)),
            DirectHandle::<Object>::internal_new_T_674_f08ef(Self::NewNumber(this, b)),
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
