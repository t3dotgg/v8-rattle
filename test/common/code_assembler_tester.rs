// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/code-assembler-tester.h

use crate::builtin_definitions::builtin;
use crate::lib::functional::{__policy_storage, function, function_2, function_5};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::flags::Flags;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::compiler::CompilationJobStatus;
use crate::src::codegen::interface_descriptors::{CallInterfaceDescriptor, JSTrampolineDescriptor};
use crate::src::common::globals::StubCallMode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::compiler::code_assembler_compilation_job::CodeAssemblerCompilationJob;
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptorFlag, Linkage};
use crate::src::compiler::operator::OperatorProperty;
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{HandleScope, Handle_2};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTester {
    pub isolate: Ptr<Isolate>,
    pub job: unique_ptr<CodeAssemblerCompilationJob, default_delete<CodeAssemblerCompilationJob>>,
    pub scope: HandleScope,
    pub code: Handle_2<Code>,
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scope.destroy();
        self.job.destroy::<(), (), (), ()>();
    }

    #[inline]
    pub unsafe fn construct_with_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        descriptor: Ptr<CallInterfaceDescriptor>,
        name: Ptr<i8>,
    ) {
        self.m().isolate = isolate;
        self.m().job = {
            rt::object!(
                function<*const __policy_storage, *mut CodeAssemblerState>,
                t = function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<
                    CodeAssemblerTesterClosure_7,
                >(CodeAssemblerTesterClosure_7 { _empty: 0 })
            );
            rt::object!(
                function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
                t_2 = function_5::<*const __policy_storage, Builtin, *mut Handle_2<Code>>::construct::<
                    CodeAssemblerTesterClosure_4,
                >(CodeAssemblerTesterClosure_4 { this_: self.p() })
            );
            rt::object!(
                function_2<*mut Zone, *mut CallDescriptor>,
                t_3 = function_2::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure>(
                    CodeAssemblerTesterClosure { descriptor }
                )
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t,
                t_2,
                t_3,
                if (*descriptor).eq(JSTrampolineDescriptor::new().base.base.base) {
                    CodeKind::FOR_TESTING_JS
                } else {
                    CodeKind::FOR_TESTING
                },
                name,
            )
        };
        self.m().scope = HandleScope::new(isolate);
        self.m().code = Handle_2::<Code>::new();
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
    pub this_: Ptr<CodeAssemblerTester>,
}

impl CodeAssemblerTesterClosure_4 {
    #[inline]
    pub unsafe fn call(&self, p1: Builtin, code: Handle_2<Code>) { self.this_.m().code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure {
    pub descriptor: Ptr<CallInterfaceDescriptor>,
}

impl CodeAssemblerTesterClosure {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        Linkage::get_stub_call_descriptor(
            zone,
            self.descriptor,
            self.descriptor.get_stack_parameter_count(),
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            StubCallMode::CallCodeObject,
        )
    }
}

impl CodeAssemblerTester {
    /// Test generating code for a JS function without arguments adaptation.
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, name: Ptr<i8>) {
        self.construct_with_descriptor(isolate, Ptr::to(&mut JSTrampolineDescriptor::new().base.base.base), name);
    }

    /// Test generating code for a JS function with given JS parameter count
    /// (see JSParameterCount(n)).
    #[inline]
    pub unsafe fn construct_with_parameter_count(&self, isolate: Ptr<Isolate>, parameter_count: i32, name: Ptr<i8>) {
        self.m().isolate = isolate;
        self.m().job = {
            rt::object!(
                function<*const __policy_storage, *mut CodeAssemblerState>,
                t = function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<
                    CodeAssemblerTesterClosure_8,
                >(CodeAssemblerTesterClosure_8 { _empty: 0 })
            );
            rt::object!(
                function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
                t_2 = function_5::<*const __policy_storage, Builtin, *mut Handle_2<Code>>::construct::<
                    CodeAssemblerTesterClosure_5,
                >(CodeAssemblerTesterClosure_5 { this_: self.p() })
            );
            rt::object!(
                function_2<*mut Zone, *mut CallDescriptor>,
                t_3 = function_2::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure_2>(
                    CodeAssemblerTesterClosure_2 { parameter_count }
                )
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t,
                t_2,
                t_3,
                CodeKind::FOR_TESTING_JS,
                name,
            )
        };
        self.m().scope = HandleScope::new(isolate);
        self.m().code = Handle_2::<Code>::new();
        // Parameter count must include at least the receiver.
        rt::dcheck!(1 <= parameter_count);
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
    pub this_: Ptr<CodeAssemblerTester>,
}

impl CodeAssemblerTesterClosure_5 {
    #[inline]
    pub unsafe fn call(&self, p1: Builtin, code: Handle_2<Code>) { self.this_.m().code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_2 {
    pub parameter_count: i32,
}

impl CodeAssemblerTesterClosure_2 {
    #[inline]
    pub unsafe fn call(&self, zone: Ptr<Zone>) -> Ptr<CallDescriptor> {
        Linkage::get_js_call_descriptor(
            zone,
            false,
            self.parameter_count,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(CallDescriptorFlag::NoFlags),
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }
}

impl CodeAssemblerTester {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_with_call_descriptor(
        &self,
        isolate: Ptr<Isolate>,
        call_descriptor: Ptr<CallDescriptor>,
        name: Ptr<i8>,
    ) {
        self.m().isolate = isolate;
        self.m().job = {
            rt::object!(
                function<*const __policy_storage, *mut CodeAssemblerState>,
                t = function::<*const __policy_storage, *mut CodeAssemblerState>::construct::<
                    CodeAssemblerTesterClosure_9,
                >(CodeAssemblerTesterClosure_9 { _empty: 0 })
            );
            rt::object!(
                function_5<*const __policy_storage, Builtin, *mut Handle_2<Code>>,
                t_2 = function_5::<*const __policy_storage, Builtin, *mut Handle_2<Code>>::construct::<
                    CodeAssemblerTesterClosure_6,
                >(CodeAssemblerTesterClosure_6 { this_: self.p() })
            );
            rt::object!(
                function_2<*mut Zone, *mut CallDescriptor>,
                t_3 = function_2::<*mut Zone, *mut CallDescriptor>::construct_2::<CodeAssemblerTesterClosure_3>(
                    CodeAssemblerTesterClosure_3 { call_descriptor }
                )
            );
            CodeAssemblerCompilationJob::new_job_for_testing(
                isolate,
                builtin::NoBuiltinId,
                t,
                t_2,
                t_3,
                CodeKind::FOR_TESTING,
                name,
            )
        };
        self.m().scope = HandleScope::new(isolate);
        self.m().code = Handle_2::<Code>::new();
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
    pub this_: Ptr<CodeAssemblerTester>,
}

impl CodeAssemblerTesterClosure_6 {
    #[inline]
    pub unsafe fn call(&self, p1: Builtin, code: Handle_2<Code>) { self.this_.m().code = code; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTesterClosure_3 {
    pub call_descriptor: Ptr<CallDescriptor>,
}

impl CodeAssemblerTesterClosure_3 {
    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Zone>) -> Ptr<CallDescriptor> { self.call_descriptor }
}

impl CodeAssemblerTester {
    #[inline]
    pub unsafe fn state(&self) -> Ptr<CodeAssemblerState> { self.job.code_assembler_state.p() }

    /// Direct low-level access to the machine assembler, for testing only.
    #[inline]
    pub unsafe fn raw_assembler_for_testing(&self) -> Ptr<RawMachineAssembler> { self.job.raw_assembler() }

    #[inline]
    pub unsafe fn generate_code(&self) -> Handle_2<Code> {
        self.generate_code_with_options(Ptr::to(&mut AssemblerOptions::default(self.scope.isolate())))
    }

    #[inline]
    pub unsafe fn generate_code_with_options(&self, options: Ptr<AssemblerOptions>) -> Handle_2<Code> {
        // The use of a CompilationJob is awkward, but is done to avoid duplicating
        // pipeline code.
        self.job.m().assembler_options = *options;
        if self.state().inside_block() {
            Ptr::to(&mut rt::scoped(CodeAssembler::new(self.state())).0).unreachable();
        }
        let _cmp = matches!(self.job.prepare_job(self.isolate), CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->PrepareJob(isolate_)");
        let _cmp = matches!(
            self.job
                .execute_job(self.isolate.counters().runtime_call_stats(), self.isolate.main_thread_local_isolate()),
            CompilationJobStatus::SUCCEEDED
        );
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->ExecuteJob(isolate_->counters()->runtime_call_stats(), isolate_->main_thread_local_isolate())");
        let _cmp = matches!(self.job.finalize_job(self.isolate), CompilationJobStatus::SUCCEEDED);
        rt::check!(_cmp, v8_fatal, c"CompilationJob::SUCCEEDED == job_->FinalizeJob(isolate_)");
        check!(!self.code.base.is_null(), c"!code_.is_null()");
        self.code
    }

    #[inline]
    pub unsafe fn generate_code_close_and_escape(&self) -> Handle_2<Code> {
        self.scope.close_and_escape(self.generate_code())
    }
}

impl rt::Destroy for CodeAssemblerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut CodeAssemblerTester) { CodeAssemblerTester::destroy(&*this) }
}
