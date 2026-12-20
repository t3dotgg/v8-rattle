// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/code-assembler-tester.h

use crate::builtin_definitions::builtin;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_8eaa9, __Cr_function_fn_101aa, __policy_storage,
};
use crate::lib::__memory::unique_ptr::unique_ptr_CodeAssemblerCompilationJob;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::{CompilationJob, OptimizedCompilationJob};
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, JSTrampolineDescriptor};
use crate::src::common::globals::stub_call_mode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, HandleScope};
use crate::src::logging::counters::Counters;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester {
    pub isolate_: *mut Isolate,
    pub job_: unique_ptr_CodeAssemblerCompilationJob,
    pub scope_: HandleScope,
    pub code_: Handle<Code>,
}

impl rt::Destroy for CodeAssemblerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerTester) { CodeAssemblerTester::dtor(this) }
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        HandleScope::dtor(&raw mut (*this).scope_);
        unique_ptr_CodeAssemblerCompilationJob::__Cr_dtor_7c9bd(&raw mut (*this).job_);
    }

    #[inline]
    pub unsafe fn ctor_CallInterfaceDescriptor_ref(
        this: *mut Self,
        isolate: *mut Isolate,
        descriptor: *const CallInterfaceDescriptor,
        name: *const i8,
    ) {
        (*this).isolate_ = isolate;
        (*this).job_ = {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, __Cr_function_fn_101aa);
            rt::temp!(t_3, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_Lambda_void_Lambda_647_dc8db(t_1.p(), CodeAssemblerTester_ctor_Lambda_27 { _empty: 0 });
            CodeAssemblerCompilationJob::NewJobForTesting(
                isolate,
                builtin::NoBuiltinId,
                t_1.live(),
                {
                    __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_eae3b(
                        t_2.p(),
                        CodeAssemblerTester_ctor_Lambda_28 { this_: this },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_ad980(
                        t_3.p(),
                        CodeAssemblerTester_ctor_Lambda_29 { descriptor },
                    );
                    t_3.live()
                },
                if (*descriptor).op_eq(JSTrampolineDescriptor::new().base.base.base) {
                    code_kind::FOR_TESTING_JS
                } else {
                    code_kind::FOR_TESTING
                },
                name,
            )
        };
        (*this).scope_ = HandleScope::new(isolate);
        (*this).code_ = Handle::<Code>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_27 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_28 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTester_ctor_Lambda_28 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code_ = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_29 {
    pub descriptor: *const CallInterfaceDescriptor,
}

impl CodeAssemblerTester_ctor_Lambda_29 {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::GetStubCallDescriptor(
            zone,
            (*this).descriptor,
            (*(*this).descriptor).GetStackParameterCount(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        )
    }
}

impl CodeAssemblerTester {
    /// Test generating code for a JS function without arguments adaptation.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, name: *const i8) {
        Self::ctor_CallInterfaceDescriptor_ref(this, isolate, &JSTrampolineDescriptor::new().base.base.base, name);
    }

    /// Test generating code for a JS function with given JS parameter count
    /// (see JSParameterCount(n)).
    #[inline]
    pub unsafe fn ctor_i32(this: *mut Self, isolate: *mut Isolate, parameter_count: i32, name: *const i8) {
        (*this).isolate_ = isolate;
        (*this).job_ = {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, __Cr_function_fn_101aa);
            rt::temp!(t_3, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_Lambda_void_Lambda_647_b06bc(t_1.p(), CodeAssemblerTester_ctor_Lambda_49 { _empty: 0 });
            CodeAssemblerCompilationJob::NewJobForTesting(
                isolate,
                builtin::NoBuiltinId,
                t_1.live(),
                {
                    __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_84c70(
                        t_2.p(),
                        CodeAssemblerTester_ctor_Lambda_50 { this_: this },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_82112(
                        t_3.p(),
                        CodeAssemblerTester_ctor_Lambda_51 { parameter_count },
                    );
                    t_3.live()
                },
                code_kind::FOR_TESTING_JS,
                name,
            )
        };
        (*this).scope_ = HandleScope::new(isolate);
        (*this).code_ = Handle::<Code>::new();
        // Parameter count must include at least the receiver.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_49 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_50 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTester_ctor_Lambda_50 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code_ = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_51 {
    pub parameter_count: i32,
}

impl CodeAssemblerTester_ctor_Lambda_51 {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::GetJSCallDescriptor(
            zone,
            false,
            (*this).parameter_count,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
        )
    }
}

impl CodeAssemblerTester {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_CallDescriptor_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        name: *const i8,
    ) {
        (*this).isolate_ = isolate;
        (*this).job_ = {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, __Cr_function_fn_101aa);
            rt::temp!(t_3, __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>);
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_ctor_Lambda_void_Lambda_647_64b84(t_1.p(), CodeAssemblerTester_ctor_Lambda_65 { _empty: 0 });
            CodeAssemblerCompilationJob::NewJobForTesting(
                isolate,
                builtin::NoBuiltinId,
                t_1.live(),
                {
                    __Cr_function_fn_101aa::__Cr_ctor_Lambda_void_Lambda_647_d2ee9(
                        t_2.p(),
                        CodeAssemblerTester_ctor_Lambda_66 { this_: this },
                    );
                    t_2.live()
                },
                {
                    __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_ctor_Lambda_void_Lambda_647_20972(
                        t_3.p(),
                        CodeAssemblerTester_ctor_Lambda_67 { call_descriptor },
                    );
                    t_3.live()
                },
                code_kind::FOR_TESTING,
                name,
            )
        };
        (*this).scope_ = HandleScope::new(isolate);
        (*this).code_ = Handle::<Code>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_66 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTester_ctor_Lambda_66 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code_ = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester_ctor_Lambda_67 {
    pub call_descriptor: *mut CallDescriptor,
}

impl CodeAssemblerTester_ctor_Lambda_67 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Zone) -> *mut CallDescriptor { (*this).call_descriptor }
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut CodeAssemblerState {
        &raw mut (*(*this).job_.op_arrow()).code_assembler_state_
    }

    /// Direct low-level access to the machine assembler, for testing only.
    #[inline]
    pub unsafe fn raw_assembler_for_testing(this: *mut Self) -> *mut RawMachineAssembler {
        CodeAssemblerCompilationJob::raw_assembler((*this).job_.op_arrow())
    }

    #[inline]
    pub unsafe fn GenerateCode(this: *mut Self) -> Handle<Code> {
        Self::GenerateCode_AssemblerOptions_ref(
            this,
            &AssemblerOptions::Default_(HandleScope::isolate(&raw const (*this).scope_)),
        )
    }

    #[inline]
    pub unsafe fn GenerateCode_AssemblerOptions_ref(this: *mut Self, options: *const AssemblerOptions) -> Handle<Code> {
        // The use of a CompilationJob is awkward, but is done to avoid duplicating
        // pipeline code.
        (*(*this).job_.op_arrow()).assembler_options_ = *options;
        if CodeAssemblerState::InsideBlock(Self::state(this)) {
            CodeAssembler::Unreachable(&mut rt::scoped(CodeAssembler::new(Self::state(this))).0);
        }
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            CompilationJob::SUCCEEDED,
            OptimizedCompilationJob::PrepareJob(
                (*this).job_.op_arrow() as *mut OptimizedCompilationJob,
                (*this).isolate_,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job_->PrepareJob(isolate_)");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            CompilationJob::SUCCEEDED,
            OptimizedCompilationJob::ExecuteJob(
                (*this).job_.op_arrow() as *mut OptimizedCompilationJob,
                Counters::runtime_call_stats(Isolate::counters((*this).isolate_)),
                Isolate::main_thread_local_isolate((*this).isolate_),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job_->ExecuteJob(isolate_->counters()->runtime_call_stats(), isolate_->main_thread_local_isolate())");
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            CompilationJob::SUCCEEDED,
            OptimizedCompilationJob::FinalizeJob(
                (*this).job_.op_arrow() as *mut OptimizedCompilationJob,
                (*this).isolate_,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"CompilationJob::SUCCEEDED == job_->FinalizeJob(isolate_)");
        rt::check!(!(*this).code_.base.is_null(), V8_Fatal, c"!code_.is_null()");
        (*this).code_
    }

    #[inline]
    pub unsafe fn GenerateCodeCloseAndEscape(this: *mut Self) -> Handle<Code> {
        HandleScope::internal_CloseAndEscape_T_254_d0f9d::<Code>(&raw mut (*this).scope_, Self::GenerateCode(this))
    }
}
