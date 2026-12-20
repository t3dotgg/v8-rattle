// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/function-tester.cc, test/unittests/compiler/function-tester.h

use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{
    Local_Function, Local_Message, Local_Object, Local_Value, MaybeLocal_String_, MaybeLocal_Value,
    v8_Local_Script_c65f6, v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_primitive::{String_, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::{CmpLEImpl_i32_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage};
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::Compiler;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::linkage::Linkage;
use crate::src::compiler::pipeline::Pipeline;
use crate::src::compiler::schedule::Schedule;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue_bool, v8_flags};
use crate::src::handles::handles::{
    DirectHandle_ArrayList, DirectHandle_BigInt, DirectHandle_Boolean, DirectHandle_Code, DirectHandle_FixedArray,
    DirectHandle_HeapNumber, DirectHandle_JSFunction, DirectHandle_Name, DirectHandle_Object, DirectHandle_Oddball,
    DirectHandle_Smi, DirectHandle_SwissNameDictionary, DirectHandle_Undefined, Handle_Code, Handle_FixedArray,
    Handle_JSFunction, Handle_JSObject, Handle_Object, Handle_SharedFunctionInfo, Handle_Smi, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_Object, MaybeHandle_Object};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_ArrayList_Object_DirectHandle, Cast_FixedArray_Object_DirectHandle, Cast_HeapNumber_Object_DirectHandle,
    Cast_JSFunction_JSReceiver_Handle, Cast_JSObject_JSReceiver_Handle, Cast_Oddball_Object_DirectHandle,
    Cast_Smi_Object_DirectHandle,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::src::objects::casting::{Cast_022d, Cast_Boolean_Object_DirectHandle};

pub unsafe fn CompileRun(isolate: *mut Isolate, source: *const i8) -> Local_Value {
    let v8_isolate = isolate as *mut crate::include::v8_isolate::Isolate;
    let context = crate::include::v8_isolate::Isolate::GetCurrentContext(v8_isolate);
    let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
        context,
        MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(v8_isolate, source, new_string_type::kNormal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal_Value::ToLocalChecked(&mut Script::Run(v8_Local_Script_c65f6::op_arrow(&raw const script), context))
}

impl FunctionTester {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, source: *const i8, flags: u32) {
        (*this).isolate = isolate;
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        (*this).function = Self::NewFunction(this, source);
        (*this).flags_ = flags;
        Self::Compile(this, (*this).function);
        let supported_flags: u32 = OptimizedCompilationInfo::kInlining;
        let _cmp = CmpEQImpl_u32_u32(0, (*this).flags_ & !supported_flags);
        rt::check!(_cmp, V8_Fatal, c"0u == flags_ & ~supported_flags");
    }

    pub unsafe fn ctor_TFGraph_ptr(this: *mut Self, isolate: *mut Isolate, graph: *mut TFGraph, param_count: i32) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t_1, string);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, string::c_str(t_1.live()))
        };
        (*this).flags_ = 0;
        Self::CompileGraph(this, graph);
    }

    pub unsafe fn ctor_DirectHandle_Code(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle_Code,
        param_count: i32,
    ) {
        (*this).isolate = isolate;
        (*this).function = {
            rt::temp!(t_1, string);
            FlagValue_bool::Set(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
            Self::BuildFunction(t_1.p(), this, param_count);
            Self::NewFunction(this, string::c_str(t_1.live()))
        };
        (*this).flags_ = 0;
        let _cmp = CmpLEImpl_i32_i32(0, param_count);
        rt::check!(_cmp, V8_Fatal, c"0 <= param_count");
        rt::check!(!code.is_null(), V8_Fatal, c"!code.is_null()");
        Self::Compile(this, (*this).function);
        JSFunction::UpdateCode((*this).function.op_arrow().op_arrow(), isolate, code.op_deref(), UPDATE_WRITE_BARRIER);
    }

    pub unsafe fn CheckThrows(this: *mut Self, a: DirectHandle_Object) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result =
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_DirectHandle_Object(this, a));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrows_DirectHandle_Object(this: *mut Self, a: DirectHandle_Object, b: DirectHandle_Object) {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_67ea(this, a, b));
        rt::check!(Isolate::has_exception((*this).isolate), V8_Fatal, c"isolate->has_exception()");
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(no_result.is_null(), V8_Fatal, c"no_result.is_null()");
    }

    pub unsafe fn CheckThrowsReturnMessage(this: *mut Self, a: DirectHandle_Object) -> Local_Message {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result =
            MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_DirectHandle_Object(this, a));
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

    pub unsafe fn CheckThrowsReturnMessage_DirectHandle_Object(
        this: *mut Self,
        a: DirectHandle_Object,
        b: DirectHandle_Object,
    ) -> Local_Message {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, (*this).isolate as *mut crate::include::v8_isolate::Isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        let no_result = MaybeDirectHandle_Object::new_Object_MaybeHandle_Object(Self::Call_67ea(this, a, b));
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

    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_579ce(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: DirectHandle_Object,
        b: DirectHandle_Object,
        c: DirectHandle_Object,
        d: DirectHandle_Object,
    ) {
        let result = DirectHandle_Object::new_Object(Self::Call_7d68(this, a, b, c, d).ToHandleChecked());
        rt::check!(
            Object::SameValue(expected.op_deref(), result.op_deref()),
            V8_Fatal,
            c"Object::SameValue(*expected, *result)"
        );
    }

    pub unsafe fn NewFunction(this: *mut Self, source: *const i8) -> Handle_JSFunction {
        Cast_JSFunction_JSReceiver_Handle(
            Utils::OpenHandle_Function_ptr(
                Local_Function::op_deref(&Local_Function::Cast_Value(CompileRun((*this).isolate, source))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewObject(this: *mut Self, source: *const i8) -> Handle_JSObject {
        Cast_JSObject_JSReceiver_Handle(
            Utils::OpenHandle_Object_ptr(
                Local_Object::op_deref(&Local_Object::Cast_Value(CompileRun((*this).isolate, source))),
                false,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NewString(this: *mut Self, string: *const i8) -> Handle_String_ {
        Factory::InternalizeUtf8String(Isolate::factory((*this).isolate), string_view::__Cr_new_i8_ptr_1bb49(string))
    }

    pub unsafe fn NewNumber(this: *mut Self, value: f64) -> Handle_Object {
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
        DirectHandle_Object::new_Object(Self::NewNumber(this, -f64::INFINITY))
    }

    pub unsafe fn nan(this: *mut Self) -> Handle_Object {
        Handle_Object::new_HeapNumber(FactoryBase_Factory::nan_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn undefined(this: *mut Self) -> Handle_Object {
        Handle_Object::new_Undefined(FactoryBase_Factory::undefined_value(
            Isolate::factory((*this).isolate) as *mut FactoryBase_Factory
        ))
    }

    pub unsafe fn null(this: *mut Self) -> Handle_Object {
        Handle_Object::new_Null(FactoryBase_Factory::null_value(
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
        Self::Optimize(this, f, &raw mut zone, (*this).flags_)
    }

    // Compile the given machine graph instead of the source of the function
    // and replace the JSFunction's code with the result.
    pub unsafe fn CompileGraph(this: *mut Self, graph: *mut TFGraph) -> Handle_JSFunction {
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared((*this).function.op_arrow().op_arrow()),
            (*this).isolate,
        );
        let mut zone = rt::room!(Zone);
        Zone::ctor(&raw mut zone, Isolate::allocator((*this).isolate), c"CompileGraph".as_ptr());
        let _zone = rt::guard(&raw mut zone);
        rt::large!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            &raw mut zone,
            (*this).isolate,
            shared,
            (*this).function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        let call_descriptor = Linkage::ComputeIncoming(&raw mut zone, info);
        let code = DirectHandle_Code::new_Code(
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
            (*this).function.op_arrow().op_arrow(),
            (*this).isolate,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        (*this).function
    }

    pub unsafe fn Optimize(
        this: *mut Self,
        target_function: Handle_JSFunction,
        zone: *mut Zone,
        flags: u32,
    ) -> Handle_JSFunction {
        let shared = Handle_SharedFunctionInfo::new_Tagged_SharedFunctionInfo_Isolate_ptr(
            JSFunction::shared(target_function.op_arrow().op_arrow()),
            (*this).isolate,
        );
        let mut is_compiled_scope =
            SharedFunctionInfo::is_compiled_scope_Isolate(shared.op_arrow().op_arrow(), (*this).isolate);
        rt::check!(is_compiled_scope.is_compiled() || Compiler::Compile((*this).isolate, DirectHandle_JSFunction::new_JSFunction(target_function), Compiler::CLEAR_EXCEPTION, &raw mut is_compiled_scope), V8_Fatal, c"is_compiled_scope.is_compiled() || Compiler::Compile(isolate, target_function, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)");
        rt::check!(!zone.is_null(), V8_Fatal, c"(zone) != nullptr");
        rt::large!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__ac288(
            info,
            zone,
            (*this).isolate,
            shared,
            target_function,
            code_kind::TURBOFAN_JS,
        );
        let _info = rt::guard(info);
        if (flags & !(OptimizedCompilationInfo::kInlining as i32) as u32) != 0 {
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
        }
        if (flags & OptimizedCompilationInfo::kInlining) != 0 {
            OptimizedCompilationInfo::set_inlining(info);
        }
        rt::check!(
            SharedFunctionInfo::HasBytecodeArray(OptimizedCompilationInfo::shared_info(info).op_arrow().op_arrow()),
            V8_Fatal,
            c"info.shared_info()->HasBytecodeArray()"
        );
        JSFunction::EnsureFeedbackVector(
            (*this).isolate,
            DirectHandle_JSFunction::new_JSFunction(target_function),
            &raw mut is_compiled_scope,
        );
        let code =
            DirectHandle_Code::new_Code(Pipeline::GenerateCodeForTesting(info, (*this).isolate).ToHandleChecked());
        JSFunction::UpdateOptimizedCode(
            target_function.op_arrow().op_arrow(),
            (*this).isolate,
            code.op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        target_function
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionTester {
    pub isolate: *mut Isolate,
    pub function: Handle_JSFunction,
    pub flags_: u32,
}

impl FunctionTester {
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
    pub unsafe fn Call_DirectHandle_BigInt(this: *mut Self, arg1: DirectHandle_BigInt) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_BigInt_DirectHandle_BigInt(arg1)];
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
    pub unsafe fn Call_DirectHandle_Boolean(this: *mut Self, arg1: DirectHandle_Boolean) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Boolean_DirectHandle_Boolean(arg1)];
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
    pub unsafe fn Call_DirectHandle_HeapNumber(this: *mut Self, arg1: DirectHandle_HeapNumber) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] =
            [DirectHandle_Object::new_HeapNumber_DirectHandle_HeapNumber(arg1)];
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
    pub unsafe fn Call_7d68(
        this: *mut Self,
        arg1: DirectHandle_Object,
        args: DirectHandle_Object,
        args_3: DirectHandle_Object,
        args_4: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 4] = [arg1, args, args_3, args_4];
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
    pub unsafe fn Call_67ea(
        this: *mut Self,
        arg1: DirectHandle_Object,
        args: DirectHandle_Object,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] = [arg1, args];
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
    pub unsafe fn Call_DirectHandle_Object(this: *mut Self, arg1: DirectHandle_Object) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [arg1];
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
    pub unsafe fn Call_DirectHandle_Smi(this: *mut Self, arg1: DirectHandle_Smi) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Smi_DirectHandle_Smi(arg1)];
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
    pub unsafe fn Call_b2a4(
        this: *mut Self,
        arg1: DirectHandle_SwissNameDictionary,
        args: DirectHandle_Name,
        args_3: DirectHandle_Object,
        args_4: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_SwissNameDictionary(arg1),
            DirectHandle_Object::new_Name_DirectHandle_Name(args),
            args_3,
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
    pub unsafe fn Call_bddc(
        this: *mut Self,
        arg1: DirectHandle_SwissNameDictionary,
        args: DirectHandle_Name,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_SwissNameDictionary(arg1), DirectHandle_Object::new_Name_DirectHandle_Name(args)];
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
    pub unsafe fn Call_90ba(
        this: *mut Self,
        arg1: DirectHandle_SwissNameDictionary,
        args: Handle_Smi,
        args_3: DirectHandle_Object,
        args_4: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 3usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 4] = [
            DirectHandle_Object::new_SwissNameDictionary(arg1),
            DirectHandle_Object::new_Smi(args),
            args_3,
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
    pub unsafe fn Call_e8e1(
        this: *mut Self,
        arg1: DirectHandle_SwissNameDictionary,
        args: Handle_Smi,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_SwissNameDictionary(arg1), DirectHandle_Object::new_Smi(args)];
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
    pub unsafe fn Call_DirectHandle_SwissNameDictionary(
        this: *mut Self,
        arg1: DirectHandle_SwissNameDictionary,
    ) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_SwissNameDictionary(arg1)];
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
    pub unsafe fn Call_DirectHandle_Undefined(this: *mut Self, arg1: DirectHandle_Undefined) -> MaybeHandle_Object {
        let nof_args: i32 = 1;
        let mut call_args: [DirectHandle_Object; 1] = [DirectHandle_Object::new_Undefined_DirectHandle_Undefined(arg1)];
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
    pub unsafe fn Call_Handle_Code_Handle_FixedArray(
        this: *mut Self,
        arg1: Handle_Code,
        args: Handle_FixedArray,
    ) -> MaybeHandle_Object {
        let nof_args = 1usize.wrapping_add(1) as i32;
        let mut call_args: [DirectHandle_Object; 2] =
            [DirectHandle_Object::new_Code(arg1), DirectHandle_Object::new_FixedArray(args)];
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
    pub unsafe fn Call_Handle_Object_f92c(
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
    pub unsafe fn CallChecked_ArrayList(this: *mut Self) -> DirectHandle_ArrayList {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_ArrayList_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Boolean_81e3(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
        args_2: DirectHandle_Name,
        args_3: DirectHandle_Object,
        args_4: Handle_Smi,
    ) -> DirectHandle_Boolean {
        let result =
            DirectHandle_Object::new_Object(Self::Call_b2a4(this, args, args_2, args_3, args_4).ToHandleChecked());
        Cast_Boolean_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Boolean(this: *mut Self) -> DirectHandle_Boolean {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_Boolean_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_FixedArray_7049(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
        args_2: Handle_Smi,
    ) -> DirectHandle_FixedArray {
        let result = DirectHandle_Object::new_Object(Self::Call_e8e1(this, args, args_2).ToHandleChecked());
        Cast_FixedArray_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_FixedArray_9405(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
    ) -> DirectHandle_FixedArray {
        let result =
            DirectHandle_Object::new_Object(Self::Call_DirectHandle_SwissNameDictionary(this, args).ToHandleChecked());
        Cast_FixedArray_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_FixedArray_081c(
        this: *mut Self,
        args: Handle_Code,
        args_2: Handle_FixedArray,
    ) -> DirectHandle_FixedArray {
        let result = DirectHandle_Object::new_Object(
            Self::Call_Handle_Code_Handle_FixedArray(this, args, args_2).ToHandleChecked(),
        );
        Cast_FixedArray_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_FixedArray(this: *mut Self) -> DirectHandle_FixedArray {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_FixedArray_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_HeapNumber(this: *mut Self) -> DirectHandle_HeapNumber {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_HeapNumber_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Oddball(this: *mut Self) -> DirectHandle_Oddball {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_Oddball_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_DirectHandle_BigInt(this: *mut Self, args: DirectHandle_BigInt) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_DirectHandle_BigInt(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_DirectHandle_Boolean(
        this: *mut Self,
        args: DirectHandle_Boolean,
    ) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_DirectHandle_Boolean(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_DirectHandle_HeapNumber(
        this: *mut Self,
        args: DirectHandle_HeapNumber,
    ) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_DirectHandle_HeapNumber(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_DirectHandle_Smi(this: *mut Self, args: DirectHandle_Smi) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_DirectHandle_Smi(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_f92b(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
        args_2: DirectHandle_Name,
    ) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_bddc(this, args, args_2).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_DirectHandle_Undefined(
        this: *mut Self,
        args: DirectHandle_Undefined,
    ) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_DirectHandle_Undefined(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi_Handle_String_(this: *mut Self, args: Handle_String_) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_String_(this, args).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_Smi(this: *mut Self) -> DirectHandle_Smi {
        let result = DirectHandle_Object::new_Object(Self::Call(this).ToHandleChecked());
        Cast_Smi_Object_DirectHandle(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_c7f0(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
        args_2: Handle_Smi,
    ) -> DirectHandle_SwissNameDictionary {
        let result = DirectHandle_Object::new_Object(Self::Call_e8e1(this, args, args_2).ToHandleChecked());
        Cast_022d(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_6e2b(
        this: *mut Self,
        args: DirectHandle_SwissNameDictionary,
    ) -> DirectHandle_SwissNameDictionary {
        let result =
            DirectHandle_Object::new_Object(Self::Call_DirectHandle_SwissNameDictionary(this, args).ToHandleChecked());
        Cast_022d(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn CallChecked_SwissNameDictionary_Handle_Smi(
        this: *mut Self,
        args: Handle_Smi,
    ) -> DirectHandle_SwissNameDictionary {
        let result = DirectHandle_Object::new_Object(Self::Call_Handle_Smi(this, args).ToHandleChecked());
        Cast_022d(result, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_5153a(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: DirectHandle_Object,
        b: DirectHandle_Object,
        c: DirectHandle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_579ce(
            this,
            expected,
            a,
            b,
            c,
            DirectHandle_Object::new_Object(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: DirectHandle_Object,
        b: DirectHandle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_5153a(
            this,
            expected,
            a,
            b,
            DirectHandle_Object::new_Object(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall_DirectHandle_Object_DirectHandle_Object(
        this: *mut Self,
        expected: DirectHandle_Object,
        a: DirectHandle_Object,
    ) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            expected,
            a,
            DirectHandle_Object::new_Object(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, expected: DirectHandle_Object) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            expected,
            DirectHandle_Object::new_Object(Self::undefined(this)),
        );
    }

    #[inline]
    pub unsafe fn CheckCall_f64(this: *mut Self, expected: f64, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle_Object::new_Object(Self::NewNumber(this, expected)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, a)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, b)),
        );
    }

    #[inline]
    pub unsafe fn CheckTrue(this: *mut Self, a: DirectHandle_Object) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            a,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_DirectHandle_Object(this: *mut Self, a: DirectHandle_Object, b: DirectHandle_Object) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckTrue_f64(this: *mut Self, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle_Object::new_Object(Self::true_value(this)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, a)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, b)),
        );
    }

    #[inline]
    pub unsafe fn CheckFalse(this: *mut Self, a: DirectHandle_Object) {
        Self::CheckCall_DirectHandle_Object_DirectHandle_Object(
            this,
            DirectHandle_Object::new_Object(Self::false_value(this)),
            a,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse_DirectHandle_Object(this: *mut Self, a: DirectHandle_Object, b: DirectHandle_Object) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle_Object::new_Object(Self::false_value(this)),
            a,
            b,
        );
    }

    #[inline]
    pub unsafe fn CheckFalse_f64(this: *mut Self, a: f64, b: f64) {
        Self::compiler_CheckCall_DirectHandle_Object_DirectHandle_Object_DirectH_c29ff(
            this,
            DirectHandle_Object::new_Object(Self::false_value(this)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, a)),
            DirectHandle_Object::new_Object(Self::NewNumber(this, b)),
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
