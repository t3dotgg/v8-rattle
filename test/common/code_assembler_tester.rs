// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/code-assembler-tester.h

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::fast::scope::Call;
use crate::lib::functional::{__policy_storage, function, function_3, function_82};
use crate::lib::memory::UniquePtrCodeAssemblerCompilationJob;
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::{CompilationJobStatus, OptimizedCompilationJob};
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, JSTrampolineDescriptor};
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::copies::base::logging::cmp_eq_impl_compilation_job_status;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, HandleScope};
use crate::src::logging::counters::Counters;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester {
    pub isolate: *mut Isolate,
    pub job: UniquePtrCodeAssemblerCompilationJob,
    pub scope: HandleScope,
    pub code: Handle<Code>,
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        HandleScope::destroy(&raw mut (*this).scope);
        UniquePtrCodeAssemblerCompilationJob::destroy::<(), (), ()>(&raw mut (*this).job);
    }

    #[inline]
    pub unsafe fn construct_with_descriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        descriptor: *const CallInterfaceDescriptor,
        name: *const i8,
    ) {
        (*this).isolate = isolate;
        (*this).job = {
            rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, function_82);
            rt::temp!(t_3, function_3<*mut Zone, *mut CallDescriptor>);
            function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<CodeAssemblerTesterClosure_7>(
                t.p(),
                CodeAssemblerTesterClosure_7 { _empty: 0 },
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t.live(),
                {
                    function_82::construct::<CodeAssemblerTesterClosure_4>(
                        t_2.p(),
                        CodeAssemblerTesterClosure_4 { this_: this },
                    );
                    t_2.live()
                },
                {
                    function_3::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure_2>(
                        t_3.p(),
                        CodeAssemblerTesterClosure_2 { descriptor },
                    );
                    t_3.live()
                },
                if (*descriptor).eq(JSTrampolineDescriptor::new().base.base.base) {
                    CodeKind::FOR_TESTING_JS
                } else {
                    CodeKind::FOR_TESTING
                },
                name,
            )
        };
        (*this).scope = HandleScope::new(isolate);
        (*this).code = Handle::<Code>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_4 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTesterClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_2 {
    pub descriptor: *const CallInterfaceDescriptor,
}

impl CodeAssemblerTesterClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::get_stub_call_descriptor(
            zone,
            (*this).descriptor,
            (*(*this).descriptor).get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl CodeAssemblerTester {
    /// Test generating code for a JS function without arguments adaptation.
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, name: *const i8) {
        Self::construct_with_descriptor(this, isolate, &JSTrampolineDescriptor::new().base.base.base, name);
    }

    /// Test generating code for a JS function with given JS parameter count
    /// (see JSParameterCount(n)).
    #[inline]
    pub unsafe fn construct_with_parameter_count(
        this: *mut Self,
        isolate: *mut Isolate,
        parameter_count: i32,
        name: *const i8,
    ) {
        (*this).isolate = isolate;
        (*this).job = {
            rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, function_82);
            rt::temp!(t_3, function_3<*mut Zone, *mut CallDescriptor>);
            function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<CodeAssemblerTesterClosure_8>(
                t.p(),
                CodeAssemblerTesterClosure_8 { _empty: 0 },
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t.live(),
                {
                    function_82::construct::<CodeAssemblerTesterClosure_5>(
                        t_2.p(),
                        CodeAssemblerTesterClosure_5 { this_: this },
                    );
                    t_2.live()
                },
                {
                    function_3::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure_3>(
                        t_3.p(),
                        CodeAssemblerTesterClosure_3 { parameter_count },
                    );
                    t_3.live()
                },
                CodeKind::FOR_TESTING_JS,
                name,
            )
        };
        (*this).scope = HandleScope::new(isolate);
        (*this).code = Handle::<Code>::new();
        // Parameter count must include at least the receiver.
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_5 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTesterClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_3 {
    pub parameter_count: i32,
}

impl CodeAssemblerTesterClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::get_js_call_descriptor(
            zone,
            false,
            (*this).parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }
}

impl CodeAssemblerTester {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_call_descriptor(
        this: *mut Self,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        name: *const i8,
    ) {
        (*this).isolate = isolate;
        (*this).job = {
            rt::temp!(t, function<*const __policy_storage, *mut CodeAssemblerState>);
            rt::temp!(t_2, function_82);
            rt::temp!(t_3, function_3<*mut Zone, *mut CallDescriptor>);
            function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<CodeAssemblerTesterClosure_9>(
                t.p(),
                CodeAssemblerTesterClosure_9 { _empty: 0 },
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t.live(),
                {
                    function_82::construct::<CodeAssemblerTesterClosure_6>(
                        t_2.p(),
                        CodeAssemblerTesterClosure_6 { this_: this },
                    );
                    t_2.live()
                },
                {
                    function_3::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure>(
                        t_3.p(),
                        CodeAssemblerTesterClosure { call_descriptor },
                    );
                    t_3.live()
                },
                CodeKind::FOR_TESTING,
                name,
            )
        };
        (*this).scope = HandleScope::new(isolate);
        (*this).code = Handle::<Code>::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_6 {
    pub this_: *mut CodeAssemblerTester,
}

impl CodeAssemblerTesterClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) { (*(*this).this_).code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure {
    pub call_descriptor: *mut CallDescriptor,
}

impl CodeAssemblerTesterClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Zone) -> *mut CallDescriptor { (*this).call_descriptor }
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn state(this: *mut Self) -> *mut CodeAssemblerState {
        &raw mut (*(*this).job.arrow()).code_assembler_state
    }

    /// Direct low-level access to the machine assembler, for testing only.
    #[inline]
    pub unsafe fn raw_assembler_for_testing(this: *mut Self) -> *mut RawMachineAssembler {
        CodeAssemblerCompilationJob::raw_assembler((*this).job.arrow())
    }

    #[inline]
    pub unsafe fn generate_code(this: *mut Self) -> Handle<Code> {
        Self::generate_code_with_options(
            this,
            &AssemblerOptions::default(HandleScope::isolate(&raw const (*this).scope)),
        )
    }

    #[inline]
    pub unsafe fn generate_code_with_options(this: *mut Self, options: *const AssemblerOptions) -> Handle<Code> {
        // The use of a CompilationJob is awkward, but is done to avoid duplicating
        // pipeline code.
        (*(*this).job.arrow()).assembler_options = *options;
        if CodeAssemblerState::inside_block(Self::state(this)) {
            CodeAssembler::unreachable(&mut rt::scoped(CodeAssembler::new(Self::state(this))).0);
        }
        let _cmp = cmp_eq_impl_compilation_job_status(
            CompilationJobStatus::SUCCEEDED,
            OptimizedCompilationJob::prepare_job((*this).job.arrow() as *mut OptimizedCompilationJob, (*this).isolate),
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->PrepareJob(isolate_)");
        let _cmp = cmp_eq_impl_compilation_job_status(
            CompilationJobStatus::SUCCEEDED,
            OptimizedCompilationJob::execute_job(
                (*this).job.arrow() as *mut OptimizedCompilationJob,
                Counters::runtime_call_stats(Isolate::counters((*this).isolate)),
                Isolate::main_thread_local_isolate((*this).isolate),
            ),
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->ExecuteJob(isolate_->counters()->runtime_call_stats(), isolate_->main_thread_local_isolate())");
        let _cmp = cmp_eq_impl_compilation_job_status(
            CompilationJobStatus::SUCCEEDED,
            OptimizedCompilationJob::finalize_job((*this).job.arrow() as *mut OptimizedCompilationJob, (*this).isolate),
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->FinalizeJob(isolate_)");
        check!(!(*this).code.base.is_null(), c"!code_.is_null()");
        (*this).code
    }

    #[inline]
    pub unsafe fn generate_code_close_and_escape(this: *mut Self) -> Handle<Code> {
        HandleScope::close_and_escape::<Code>(&raw mut (*this).scope, Self::generate_code(this))
    }
}

impl rt::Destroy for CodeAssemblerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerTester) { CodeAssemblerTester::destroy(this) }
}

impl Call<Builtin, Handle<Code>> for CodeAssemblerTesterClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) {
        CodeAssemblerTesterClosure_4::call(this, p1, code)
    }
}

impl minimize_command::Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for CodeAssemblerTesterClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        CodeAssemblerTesterClosure_2::call(this, zone)
    }
}

impl Call<Builtin, Handle<Code>> for CodeAssemblerTesterClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) {
        CodeAssemblerTesterClosure_5::call(this, p1, code)
    }
}

impl minimize_command::Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for CodeAssemblerTesterClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        CodeAssemblerTesterClosure_3::call(this, zone)
    }
}

impl Call<Builtin, Handle<Code>> for CodeAssemblerTesterClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: Builtin, code: Handle<Code>) {
        CodeAssemblerTesterClosure_6::call(this, p1, code)
    }
}

impl minimize_command::Call<*mut Zone, *mut CallDescriptor, 0, (), 0> for CodeAssemblerTesterClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut Zone) -> *mut CallDescriptor {
        CodeAssemblerTesterClosure::call(this, p1)
    }
}
