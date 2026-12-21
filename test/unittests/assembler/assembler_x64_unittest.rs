// Copyright 2009 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/assembler/assembler-x64-unittest.cc

use std::ptr;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::{NONE, SideEffectType};
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAssemblerX64TestAssemblerMultiByteNopTest, UniquePtrAssemblerX64TestAssemblerX64AVX2Op256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64AVXSdTest, UniquePtrAssemblerX64TestAssemblerX64AVXSsTest,
    UniquePtrAssemblerX64TestAssemblerX64AVXVNNIINT8Test, UniquePtrAssemblerX64TestAssemblerX64AVXVNNITest,
    UniquePtrAssemblerX64TestAssemblerX64ArithmeticOperationsTest, UniquePtrAssemblerX64TestAssemblerX64BMI1Test,
    UniquePtrAssemblerX64TestAssemblerX64BMI2Test, UniquePtrAssemblerX64TestAssemblerX64BinOp256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64CmpOperations256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64CmpbOperationTest, UniquePtrAssemblerX64TestAssemblerX64ControlFlowTest,
    UniquePtrAssemblerX64TestAssemblerX64ExtractpsTest, UniquePtrAssemblerX64TestAssemblerX64FMA256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64FMASdTest, UniquePtrAssemblerX64TestAssemblerX64FMASsTest,
    UniquePtrAssemblerX64TestAssemblerX64FloatingPoint256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64ImulOperationTest, UniquePtrAssemblerX64TestAssemblerX64Integer256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64JumpTables1Test, UniquePtrAssemblerX64TestAssemblerX64JumpTables2Test,
    UniquePtrAssemblerX64TestAssemblerX64LZCNTTest, UniquePtrAssemblerX64TestAssemblerX64LabelChainingTest,
    UniquePtrAssemblerX64TestAssemblerX64LoopImmediatesTest, UniquePtrAssemblerX64TestAssemblerX64MemoryOperandsTest,
    UniquePtrAssemblerX64TestAssemblerX64OrlOperationsTest, UniquePtrAssemblerX64TestAssemblerX64POPCNTTest,
    UniquePtrAssemblerX64TestAssemblerX64PslldWithXmm15Test, UniquePtrAssemblerX64TestAssemblerX64Regmove256bitTest,
    UniquePtrAssemblerX64TestAssemblerX64ReturnOperationTest, UniquePtrAssemblerX64TestAssemblerX64RollOperationsTest,
    UniquePtrAssemblerX64TestAssemblerX64SSE3Test, UniquePtrAssemblerX64TestAssemblerX64SSESsTest,
    UniquePtrAssemblerX64TestAssemblerX64SSETest, UniquePtrAssemblerX64TestAssemblerX64ShiftImm128bitTest,
    UniquePtrAssemblerX64TestAssemblerX64ShiftImm256bitTest, UniquePtrAssemblerX64TestAssemblerX64StackOperationsTest,
    UniquePtrAssemblerX64TestAssemblerX64SublOperationsTest, UniquePtrAssemblerX64TestAssemblerX64TestlOperationsTest,
    UniquePtrAssemblerX64TestAssemblerX64TestwOperationsTest, UniquePtrAssemblerX64TestAssemblerX64XchglOperationsTest,
    UniquePtrAssemblerX64TestAssemblerX64XorlOperationsTest, UniquePtrAssemblerX64TestAssemblerX64testbwqOperationTest,
    UniquePtrAssemblerX64TestAssemblerX64vmovupsTest, UniquePtrAssemblerX64TestCpuFeaturesProbeImplTest,
    UniquePtrAssemblerX64TestF16CTest, UniquePtrAssemblerX64TestOperandRegisterDependencyTest,
    UniquePtrAssemblerX64TestStackAlignmentForSSE2Test, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_implies, v8_fatal};
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Operand, Operand256, RoundingMode, ScaleFactor,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    R10, R11, R12, R13, R14, R15, R8, R9, RAX, RBP, RBX, RCX, RDI, RDX, RSI, RSP, Register, XMM0, XMM1, XMM10, XMM11,
    XMM12, XMM13, XMM14, XMM15, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, YMM0, YMM1, YMM10, YMM11, YMM12, YMM13,
    YMM14, YMM15, YMM2, YMM3, YMM4, YMM5, YMM6, YMM7, YMM8, YMM9,
};
use crate::src::common::globals::{DOUBLE_SIZE, SIMD128_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::GeneratedCode;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::utils::allocation::JitPermission;
use crate::src::utils::utils::printf;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_usize_2;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const ARG1: Register = RDI;

pub const ARG2: Register = RSI;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ReturnOperationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ReturnOperationTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ReturnOperationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        masm.movq(RAX, ARG2);
        masm.nop();
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(2, result, c"2 == result");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ReturnOperation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 77), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ReturnOperationTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ReturnOperationTest>::new_assembler_x64_test_assembler_x64_return_operation_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ReturnOperationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_RETURN_OPERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ReturnOperationTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ReturnOperationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_RETURN_OPERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ReturnOperationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ReturnOperationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64StackOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64StackOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64StackOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        // We compile without stack frame pointers, so the gdb debugger shows
        // incorrect stack frames when debugging this function (which has them).
        masm.pushq(RBP);
        masm.movq(RBP, RSP);
        masm.pushq(ARG2); // Value at (rbp - 8)
        masm.pushq(ARG2); // Value at (rbp - 16)
        masm.pushq(ARG1); // Value at (rbp - 24)
        masm.popq(RAX);
        masm.popq(RAX);
        masm.popq(RAX);
        masm.popq(RBP);
        masm.nop();
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(2, result, c"2 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_stack_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64StackOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 95)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 95), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 95), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64StackOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64StackOperationsTest>::new_assembler_x64_test_assembler_x64_stack_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64StackOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64StackOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64StackOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64StackOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64StackOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ArithmeticOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that adds arguments returning the sum.
        masm.movq(RAX, ARG2);
        masm.addq(RAX, ARG1);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(5, result, c"5 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_arithmetic_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ArithmeticOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 123)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 123), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 123), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ArithmeticOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ArithmeticOperationsTest>::new_assembler_x64_test_assembler_x64_arithmetic_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ArithmeticOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest),
    pub setup:
        unsafe fn(*mut AssemblerX64TestAssemblerX64ArithmeticOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ArithmeticOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ArithmeticOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpbOperationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64CmpbOperationTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64CmpbOperationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a function that compare argument byte returing 1 if equal else 0.
        // On Windows, it compares rcx with rdx which does not require REX prefix;
        // on Linux, it compares rdi with rsi which requires REX prefix.

        let mut done = Label::new();
        masm.movq(RAX, Immediate::new(1));
        masm.cmpb_register(ARG1, ARG2);
        masm.j(Condition::Equal, done.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(0));
        masm.bind(done.p());
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let mut result =
            GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 0x1002, 0x2002);
        check_eq!(1, result, c"1 == result");
        result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 0x1002, 0x2003);
        check_eq!(0, result, c"0 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_cmpb_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64CmpbOperation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 141), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64CmpbOperationTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64CmpbOperationTest>::new_assembler_x64_test_assembler_x64_cmpb_operation_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64CmpbOperationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpbOperationTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpbOperationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64CmpbOperationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64CmpbOperationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ImulOperationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ImulOperationTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ImulOperationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that multiplies arguments returning the high
        // word.
        masm.movq(RAX, ARG2);
        masm.imulq_register(ARG1);
        masm.movq(RAX, RDX);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let mut result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(0, result, c"0 == result");
        result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(
            f.p().raw(),
            0x100000000,
            0x100000000,
        );
        check_eq!(1, result, c"1 == result");
        result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(
            f.p().raw(),
            -0x100000000,
            0x100000000,
        );
        check_eq!(-1, result, c"-1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_imul_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ImulOperation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 168), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ImulOperationTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ImulOperationTest>::new_assembler_x64_test_assembler_x64_imul_operation_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ImulOperationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ImulOperationTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ImulOperationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ImulOperationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ImulOperationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64testbwqOperationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64testbwqOperationTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64testbwqOperationTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.pushq(RBX);
        masm.pushq(RDI);
        masm.pushq(RSI);
        masm.pushq(R12);
        masm.pushq(R13);
        masm.pushq(R14);
        masm.pushq(R15);
        // Assemble a simple function that tests testb and testw
        let mut bad = Label::new();
        let mut done = Label::new();
        // Test immediate testb and testw
        masm.movq(RAX, Immediate::new(2));
        masm.movq(RBX, Immediate::new(4));
        masm.movq(RCX, Immediate::new(8));
        masm.movq(RDX, Immediate::new(16));
        masm.movq(RSI, Immediate::new(32));
        masm.movq(RDI, Immediate::new(64));
        masm.movq(R10, Immediate::new(128));
        masm.movq(R11, Immediate::new(0));
        masm.movq(R12, Immediate::new(0));
        masm.movq(R13, Immediate::new(0));
        masm.testb_immediate(RAX, Immediate::new(2));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(RBX, Immediate::new(4));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(RCX, Immediate::new(8));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(RDX, Immediate::new(16));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(RSI, Immediate::new(32));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(RDI, Immediate::new(64));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_immediate(R10, Immediate::new(128));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RAX, Immediate::new(2));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RBX, Immediate::new(4));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RCX, Immediate::new(8));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RDX, Immediate::new(16));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RSI, Immediate::new(32));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(RDI, Immediate::new(64));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_immediate(R10, Immediate::new(128));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        // Test reg, reg testb and testw
        masm.movq(RAX, Immediate::new(2));
        masm.movq(RBX, Immediate::new(2));
        masm.testb_register(RAX, RBX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RBX, Immediate::new(4));
        masm.movq(RAX, Immediate::new(4));
        masm.testb_register(RBX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(8));
        masm.testb_register(RCX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(16));
        masm.testb_register(RDX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(32));
        masm.testb_register(RSI, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(64));
        masm.testb_register(RDI, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(128));
        masm.testb_register(R10, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(2));
        masm.movq(RBX, Immediate::new(2));
        masm.testw_register(RAX, RBX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RBX, Immediate::new(4));
        masm.movq(RAX, Immediate::new(4));
        masm.testw_register(RBX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(8));
        masm.testw_register(RCX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(16));
        masm.testw_register(RDX, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(32));
        masm.testw_register(RSI, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(64));
        masm.testw_register(RDI, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(128));
        masm.testw_register(R10, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        // Test diffrrent extended register coding combinations.
        masm.movq(RAX, Immediate::new(5));
        masm.movq(R11, Immediate::new(5));
        masm.testb_register(R11, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_register(RAX, R11);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_register(R11, RAX);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_register(RAX, R11);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.movq(R11, Immediate::new(3));
        masm.movq(R12, Immediate::new(3));
        masm.movq(RDI, Immediate::new(3));
        masm.testb_register(R12, RDI);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_register(RDI, R12);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_register(R12, R11);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testb_register(R11, R12);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_register(R12, R11);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        masm.testw_register(R11, R12);
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        // Test sign-extended imediate tests
        masm.movq(R11, Immediate::new(2));
        masm.shlq_register(R11, Immediate::new(32));
        masm.testq_register(R11, Immediate::new(-1));
        masm.j(Condition::ZERO, bad.p(), LabelDistance::Far);
        // All tests passed
        masm.movq(RAX, Immediate::new(1));
        masm.jmp(done.p(), LabelDistance::Far);
        masm.bind(bad.p());
        masm.movq(RAX, Immediate::new(0));
        masm.bind(done.p());
        masm.popq(R15);
        masm.popq(R14);
        masm.popq(R13);
        masm.popq(R12);
        masm.popq(RSI);
        masm.popq(RDI);
        masm.popq(RBX);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 0, 0);
        check_eq!(1, result, c"1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64testbwq_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64testbwqOperation".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 192), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64testbwqOperationTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64testbwqOperationTest>::new_assembler_x64_test_assembler_x64testbwq_operation_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64testbwqOperationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64testbwqOperationTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64testbwqOperationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64testbwqOperationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64testbwqOperationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XchglOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64XchglOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64XchglOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq::<_, Operand>(RAX, {
            rt::local!(v = Operand::construct(ARG1, 0));
            *v
        });
        masm.movq::<_, Operand>(R11, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        masm.xchgl_register(RAX, R11);
        masm.movq::<Operand, _>(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        masm.movq::<Operand, _>(
            {
                rt::local!(v = Operand::construct(ARG2, 0));
                *v
            },
            R11,
        );
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::from_buffer_usize_ptr_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::call_with_2_args_4(
            f.p().raw(),
            left.p().raw(),
            right.p().raw(),
        );
        check_eq_2!(0x0000_0000_4000_0000, left, c"0x0000'0000'4000'0000 == left");
        check_eq_2!(0x0000_0000_2000_0000, right, c"0x0000'0000'2000'0000 == right");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_xchgl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64XchglOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 356)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 356), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64XchglOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64XchglOperationsTest>::new_assembler_x64_test_assembler_x64_xchgl_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64XchglOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XchglOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64XchglOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64XchglOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64XchglOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64OrlOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64OrlOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64OrlOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq::<_, Operand>(RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        masm.orl_operand(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::from_buffer_usize_ptr_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::call_with_2_args_4(
            f.p().raw(),
            left.p().raw(),
            right.p().raw(),
        );
        let _cmp = cmp_eq_impl_usize_2(0x1000_0000_6000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'6000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_orl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64OrlOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 380)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 380), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 380), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64OrlOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64OrlOperationsTest>::new_assembler_x64_test_assembler_x64_orl_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64OrlOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64OrlOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64OrlOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64OrlOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64OrlOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64RollOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64RollOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64RollOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq(RAX, ARG1);
        masm.roll_register(RAX, Immediate::new(1));
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let src: usize = 0x1000_0000_C000_0000;
        let mut f = GeneratedCode::<unsafe fn(usize) -> usize>::from_buffer_usize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(usize) -> usize>::call_usize_usize(f.p().raw(), src);
        check_eq!(0x0000_0000_8000_0001, result, c"0x0000'0000'8000'0001 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_roll_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64RollOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 400)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 400), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 400), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64RollOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64RollOperationsTest>::new_assembler_x64_test_assembler_x64_roll_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64RollOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64RollOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64RollOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64RollOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64RollOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SublOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64SublOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64SublOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq::<_, Operand>(RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        masm.subl_operand(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::from_buffer_usize_ptr_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::call_with_2_args_4(
            f.p().raw(),
            left.p().raw(),
            right.p().raw(),
        );
        let _cmp = cmp_eq_impl_usize_2(0x1000_0000_E000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'E000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_subl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64SublOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 418), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64SublOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64SublOperationsTest>::new_assembler_x64_test_assembler_x64_subl_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64SublOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SublOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64SublOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64SublOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64SublOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestlOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64TestlOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64TestlOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        masm.movq(RAX, Immediate::new(1));
        masm.movq::<_, Operand>(R11, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        masm.testl_2::<Operand, _>(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            R11,
        );
        masm.j(Condition::ZERO, done.p(), LabelDistance::Near);
        masm.movq(RAX, Immediate::new(0));
        masm.bind(done.p());
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_0000_0000;
        let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::from_buffer_usize_ptr_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::call_with_2_args_4(
            f.p().raw(),
            left.p().raw(),
            right.p().raw(),
        );
        check_eq!(1, result, c"1u == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_testl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64TestlOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 438)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 438), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 438), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64TestlOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64TestlOperationsTest>::new_assembler_x64_test_assembler_x64_testl_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64TestlOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestlOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64TestlOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64TestlOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64TestlOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestwOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64TestwOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64TestwOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        masm.movq(RAX, Immediate::new(1));
        masm.testw_operand(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            Immediate::new(0xF0F0),
        );
        masm.j(Condition::NOT_ZERO, done.p(), LabelDistance::Near);
        masm.movq(RAX, Immediate::new(0));
        masm.bind(done.p());
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut operand: u16 = 0x8000;
        let mut f = GeneratedCode::<unsafe fn(*mut u16) -> u16>::from_buffer_u16_isolate(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(*mut u16) -> u16>::call_u16_2(f.p().raw(), operand.p().raw());
        check_eq!(1, result, c"1u == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_testw_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64TestwOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 463)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 463), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 463), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64TestwOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64TestwOperationsTest>::new_assembler_x64_test_assembler_x64_testw_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64TestwOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestwOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64TestwOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64TestwOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64TestwOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XorlOperationsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64XorlOperationsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64XorlOperationsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq::<_, Operand>(RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        masm.xorl_operand(
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_6000_0000;
        let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::from_buffer_usize_ptr_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        GeneratedCode::<unsafe fn(*mut usize, *mut usize) -> usize>::call_with_2_args_4(
            f.p().raw(),
            left.p().raw(),
            right.p().raw(),
        );
        let _cmp = cmp_eq_impl_usize_2(0x1000_0000_4000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'4000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_xorl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64XorlOperations".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 488)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 488), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 488), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64XorlOperationsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64XorlOperationsTest>::new_assembler_x64_test_assembler_x64_xorl_operations_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64XorlOperationsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XorlOperationsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64XorlOperationsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64XorlOperationsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64XorlOperationsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64MemoryOperandsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64MemoryOperandsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64MemoryOperandsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        masm.pushq(RBP);
        masm.movq(RBP, RSP);
        masm.pushq(ARG2); // Value at (rbp - 8)
        masm.pushq(ARG2); // Value at (rbp - 16)
        masm.pushq(ARG1); // Value at (rbp - 24)
        let stack_element_size: i32 = 8;
        masm.movq::<_, Operand>(RAX, {
            rt::local!(v = Operand::construct(RBP, -3 * stack_element_size));
            *v
        });
        masm.popq(ARG2);
        masm.popq(ARG2);
        masm.popq(ARG2);
        masm.popq(RBP);
        masm.nop();
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(3, result, c"3 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_memory_operands_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64MemoryOperands".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 508)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 508), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 508), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64MemoryOperandsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64MemoryOperandsTest>::new_assembler_x64_test_assembler_x64_memory_operands_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64MemoryOperandsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64MemoryOperandsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64MemoryOperandsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64MemoryOperandsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64MemoryOperandsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ControlFlowTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ControlFlowTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ControlFlowTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble a simple function that copies argument 1 and returns it.
        masm.pushq(RBP);
        masm.movq(RBP, RSP);
        masm.movq(RAX, ARG1);
        let mut target = Label::new();
        masm.jmp(target.p(), LabelDistance::Far);
        masm.movq(RAX, ARG2);
        masm.bind(target.p());
        masm.popq(RBP);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(isize, isize) -> i32>::from_buffer_isize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(isize, isize) -> i32>::call_with_2_args_i32_2(f.p().raw(), 3, 2);
        check_eq!(3, result, c"3 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_control_flow_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ControlFlow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 538)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 538), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 538), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ControlFlowTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ControlFlowTest>::new_assembler_x64_test_assembler_x64_control_flow_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ControlFlowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ControlFlowTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ControlFlowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ControlFlowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ControlFlowTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LoopImmediatesTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64LoopImmediatesTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64LoopImmediatesTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // Assemble two loops using rax as counter, and verify the ending counts.
        let mut fail = Label::new();
        masm.movq(RAX, Immediate::new(-3));
        let mut loop1_test = Label::new();
        let mut loop1_body = Label::new();
        masm.jmp(loop1_test.p(), LabelDistance::Far);
        masm.bind(loop1_body.p());
        masm.addq(RAX, Immediate::new(7));
        masm.bind(loop1_test.p());
        masm.cmpq(RAX, Immediate::new(20));
        masm.j(Condition::LessEqual, loop1_body.p(), LabelDistance::Far);
        // Did the loop terminate with the expected value?
        masm.cmpq(RAX, Immediate::new(25));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        let mut loop2_test = Label::new();
        let mut loop2_body = Label::new();
        masm.movq(RAX, Immediate::new(0x11FEED00));
        masm.jmp(loop2_test.p(), LabelDistance::Far);
        masm.bind(loop2_body.p());
        masm.addq(RAX, Immediate::new(-0x1100));
        masm.bind(loop2_test.p());
        masm.cmpq(RAX, Immediate::new(0x11FE8000));
        masm.j(Condition::Greater, loop2_body.p(), LabelDistance::Far);
        // Did the loop terminate with the expected value?
        masm.cmpq(RAX, Immediate::new(0x11FE7600));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(1));
        masm.ret(0);
        masm.bind(fail.p());
        masm.movq(RAX, Immediate::new(0));
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(1, result, c"1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_loop_immediates_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64LoopImmediates".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 563)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 563), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 563), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64LoopImmediatesTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64LoopImmediatesTest>::new_assembler_x64_test_assembler_x64_loop_immediates_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64LoopImmediatesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LoopImmediatesTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64LoopImmediatesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64LoopImmediatesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64LoopImmediatesTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestOperandRegisterDependencyTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestOperandRegisterDependencyTest, base: InternalTestWithIsolate);

impl AssemblerX64TestOperandRegisterDependencyTest {
    pub unsafe fn test_body(&self) {
        let mut offsets: [i32; 4] = [0, 1, 0xFED, 0xBEEFCAD];
        for i in 0..4i32 {
            let offset = *offsets.p().cast::<i32>().offset(i as isize);
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RAX, offset);
                    !t.address_uses_register(RAX)
                },
                v8_fatal,
                c"Operand(rax, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RAX, offset);
                    !!t.address_uses_register(R8)
                },
                v8_fatal,
                c"!Operand(rax, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RAX, offset);
                    !!t.address_uses_register(RCX)
                },
                v8_fatal,
                c"!Operand(rax, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RAX, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RAX)
                },
                v8_fatal,
                c"Operand(rax, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R8)
                },
                v8_fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RCX)
                },
                v8_fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RAX)
                },
                v8_fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RCX)
                },
                v8_fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R8)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R9)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r9)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RDX)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rdx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RAX, RCX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RSP)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RSP, offset);
                    !t.address_uses_register(RSP)
                },
                v8_fatal,
                c"Operand(rsp, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RSP, offset);
                    !!t.address_uses_register(RAX)
                },
                v8_fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RSP, offset);
                    !!t.address_uses_register(R15)
                },
                v8_fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RBP, offset);
                    !t.address_uses_register(RBP)
                },
                v8_fatal,
                c"Operand(rbp, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RBP, offset);
                    !!t.address_uses_register(RAX)
                },
                v8_fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct(RBP, offset);
                    !!t.address_uses_register(R13)
                },
                v8_fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RBP)
                },
                v8_fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RAX)
                },
                v8_fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RCX)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R13)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R8)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RBP, RAX, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RSP)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RSP, RBP, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RSP)
                },
                v8_fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RSP, RBP, ScaleFactor::Times1, offset);
                    !t.address_uses_register(RBP)
                },
                v8_fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RSP, RBP, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(RAX)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RSP, RBP, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R15)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    t.construct_with_index(RSP, RBP, ScaleFactor::Times1, offset);
                    !!t.address_uses_register(R13)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r13)"
            );
        }
    }
}

pub static ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_operand_register_dependency_test_test_info() {
    *ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"OperandRegisterDependency".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 610)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 610), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 610), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestOperandRegisterDependencyTest>(TestFactoryImpl::<AssemblerX64TestOperandRegisterDependencyTest>::new_assembler_x64_test_operand_register_dependency_test())).0).release().cast())
    };
}

impl AssemblerX64TestOperandRegisterDependencyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestOperandRegisterDependencyTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest),
    pub delete: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest),
    pub setup: unsafe fn(*mut AssemblerX64TestOperandRegisterDependencyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestOperandRegisterDependencyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestOperandRegisterDependencyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LabelChainingTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64LabelChainingTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64LabelChainingTest {
    pub unsafe fn test_body(&self) {
        // Test chaining of label usages within instructions (issue 1644).

        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                unique_ptr::new()
            )
        );
        let mut target = Label::new();
        masm.j(Condition::Equal, target.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, target.p(), LabelDistance::Far);
        masm.bind(target.p());
        masm.nop();
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_label_chaining_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64LabelChaining".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 652)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 652), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 652), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64LabelChainingTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64LabelChainingTest>::new_assembler_x64_test_assembler_x64_label_chaining_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64LabelChainingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LabelChainingTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64LabelChainingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64LabelChainingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64LabelChainingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerMultiByteNopTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerMultiByteNopTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerMultiByteNopTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [u8; 1024]);
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        masm.pushq(RBX);
        masm.pushq(RCX);
        masm.pushq(RDX);
        masm.pushq(RDI);
        masm.pushq(RSI);
        masm.movq(RAX, Immediate::new(1));
        masm.movq(RBX, Immediate::new(2));
        masm.movq(RCX, Immediate::new(3));
        masm.movq(RDX, Immediate::new(4));
        masm.movq(RDI, Immediate::new(5));
        masm.movq(RSI, Immediate::new(6));
        for i in 0..16i32 {
            let before = masm.pc_offset();
            masm.nop_with_n(i);
            check_eq!(masm.pc_offset().wrapping_sub(before), i, c"masm.pc_offset() - before == i");
        }
        let mut fail = Label::new();
        masm.cmpq(RAX, Immediate::new(1));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.cmpq(RBX, Immediate::new(2));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.cmpq(RCX, Immediate::new(3));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.cmpq(RDX, Immediate::new(4));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.cmpq(RDI, Immediate::new(5));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.cmpq(RSI, Immediate::new(6));
        masm.j(Condition::NotEqual, fail.p(), LabelDistance::Far);
        masm.movq(RAX, Immediate::new(42));
        masm.popq(RSI);
        masm.popq(RDI);
        masm.popq(RDX);
        masm.popq(RCX);
        masm.popq(RBX);
        masm.ret(0);
        masm.bind(fail.p());
        masm.movq(RAX, Immediate::new(13));
        masm.popq(RSI);
        masm.popq(RDI);
        masm.popq(RDX);
        masm.popq(RCX);
        masm.popq(RBX);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(isolate, code.deref());
        let res = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(42, res, c"42 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_multi_byte_nop_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerMultiByteNop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 664)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 664), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 664), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerMultiByteNopTest>(TestFactoryImpl::<AssemblerX64TestAssemblerMultiByteNopTest>::new_assembler_x64_test_assembler_multi_byte_nop_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerMultiByteNopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerMultiByteNopTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerMultiByteNopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerMultiByteNopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerMultiByteNopTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn do_sse2(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = isolate.get_current_context();
    rt::local!(buffer, [u8; 1024]);
    check!(info.index(0).is_array(), c"info[0]->IsArray()");
    let vec = Local::<Array>::cast(info.index(0));
    check_eq!(4, vec.length(), c"4u == vec->Length()");
    let i_isolate = isolate.cast::<Isolate>();
    rt::object!(
        masm = Assembler::construct(
            Ptr::to(&mut AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                is_wasm: false
            }),
            external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
        )
    );
    // Remove return address from the stack for fix stack frame alignment.
    masm.popq(RCX);
    // Store input vector on the stack.
    let mut i: u32 = 0;
    while i < 4 {
        masm.movl(
            RAX,
            Immediate::new(
                Ptr::to(&mut Ptr::to(&mut vec.get_u32(context, i)).to_local_checked().int32_value(context))
                    .from_just_move(),
            ),
        );
        masm.shlq_register(RAX, Immediate::new(0x20));
        i += 1;
        masm.orq_register(
            RAX,
            Immediate::new(
                Ptr::to(&mut Ptr::to(&mut vec.get_u32(context, i)).to_local_checked().int32_value(context))
                    .from_just_move(),
            ),
        );
        masm.pushq(RAX);
        i = i.wrapping_add(1);
    }
    // Read vector into a xmm register.
    masm.xorps(XMM0, XMM0);
    masm.movdqa_xmm_register(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    // Create mask and store it in the return register.
    masm.movmskps(RAX, XMM0);
    // Remove unused data from the stack.
    masm.addq(RSP, Immediate::new((4 * size_of::<i32>()) as i32));
    // Restore return address.
    masm.pushq(RCX);
    masm.ret(0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(i_isolate, desc.p());
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(i_isolate, desc.p(), CodeKind::FOR_TESTING));
        <DirectHandle<Code>>::from_handle(t.build())
    };
    let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(i_isolate, code.deref());
    let res = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
    Ptr::to(&mut info.get_return_value()).set_local(Integer::make(isolate, res));
}

pub unsafe fn do_sse2_plain(p0: *const FunctionCallbackInfo<Value>) { do_sse2(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestStackAlignmentForSSE2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestStackAlignmentForSSE2Test, base: InternalTestWithIsolate);

impl AssemblerX64TestStackAlignmentForSSE2Test {
    pub unsafe fn test_body(&self) {
        check_eq!(0, OS::activation_frame_alignment() % 16, c"0 == v8::base::OS::ActivationFrameAlignment() % 16");
        let isolate = WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let global_template = ObjectTemplate::make(isolate, Local::new());
        global_template.set_isolate(
            isolate,
            c"do_sse2".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(do_sse2_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        TestWithIsolate::try_run_js(self, c"function foo(vec) {  return do_sse2(vec);}".p());
        let global_object = context.global();
        let foo = Local::<Function>::cast(
            Ptr::to(&mut global_object.get(context, Local::from_local(TestWithIsolate::new_string(self, c"foo".p()))))
                .to_local_checked(),
        );
        let mut vec: [i32; 4] = [-1, 1, 1, 1];
        let v8_vec = Array::make(isolate, 4);
        for i in 0..4u32 {
            Ptr::to(&mut v8_vec.set_u32(
                context,
                i,
                Local::from_local_number(Number::make_i32(isolate, *vec.p().cast::<i32>().offset(i as isize))),
            ))
            .from_just_move();
        }
        let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_array(v8_vec)];
        let result = Ptr::to(&mut foo.call(context, Local::from_local_object(global_object), 1, args.p().cast()))
            .to_local_checked();
        // The mask should be 0b1000.
        check_eq!(
            8,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"8 == result->Int32Value(context).FromJust()"
        );
    }
}

pub static ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_stack_alignment_for_sse2_test_test_info() {
    *ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"StackAlignmentForSSE2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 783)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 783), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 783), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestStackAlignmentForSSE2Test>(TestFactoryImpl::<AssemblerX64TestStackAlignmentForSSE2Test>::new_assembler_x64_test_stack_alignment_for_sse2_test())).0).release().cast())
    };
}

impl AssemblerX64TestStackAlignmentForSSE2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestStackAlignmentForSSE2TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test),
    pub delete: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test),
    pub setup: unsafe fn(*mut AssemblerX64TestStackAlignmentForSSE2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestStackAlignmentForSSE2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestStackAlignmentForSSE2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ExtractpsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ExtractpsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ExtractpsTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return;
        }
        rt::local!(buffer, [u8; 256]);
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        masm.extractps_register(RAX, XMM0, 1);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f64) -> u32>::from_code(isolate, code.deref());
        let value1: usize = 0x1234_5678_8765_4321;
        check_eq!(
            0x12345678,
            GeneratedCode::<unsafe fn(f64) -> u32>::call_with_arg_u32(f.p().raw(), uint64_to_double(value1)),
            c"0x12345678u == f.Call(base::uint64_to_double(value1))"
        );
        let value2: usize = 0x8765_4321_1234_5678;
        check_eq!(
            0x87654321,
            GeneratedCode::<unsafe fn(f64) -> u32>::call_with_arg_u32(f.p().raw(), uint64_to_double(value2)),
            c"0x87654321u == f.Call(base::uint64_to_double(value2))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_extractps_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64Extractps".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 822)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 822), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 822), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ExtractpsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ExtractpsTest>::new_assembler_x64_test_assembler_x64_extractps_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ExtractpsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ExtractpsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ExtractpsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ExtractpsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ExtractpsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSETest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64SSETest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64SSETest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        Assembler::shufps(&*masm, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(&*masm, XMM1, XMM1, 0); // brocast second argument
        Assembler::movaps(&*masm, XMM2, XMM1);
        Assembler::addps(&*masm, XMM2, XMM0);
        masm.mulps(XMM2, XMM1);
        Assembler::subps(&*masm, XMM2, XMM0);
        masm.divps(XMM2, XMM1);
        Assembler::cvttss2si_xmm_register(&*masm, RAX, XMM2);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32) -> i32>::from_code(isolate, code.deref());
        check_eq!(
            2,
            GeneratedCode::<unsafe fn(f32, f32) -> i32>::call_with_2_args_i32(
                f.p().raw(),
                1.0f64 as f32,
                2.0f64 as f32
            ),
            c"2 == f.Call(1.0, 2.0)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64SSE".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 852)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 852), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 852), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64SSETest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64SSETest>::new_assembler_x64_test_assembler_x64_sse_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64SSETest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSETestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64SSETest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64SSETestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSETestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSE3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64SSE3Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64SSE3Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE3) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        Assembler::shufps(&*masm, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(&*masm, XMM1, XMM1, 0); // brocast second argument
        masm.haddps(XMM1, XMM0);
        Assembler::cvttss2si_xmm_register(&*masm, RAX, XMM1);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32) -> i32>::from_code(isolate, code.deref());
        check_eq!(
            4,
            GeneratedCode::<unsafe fn(f32, f32) -> i32>::call_with_2_args_i32(
                f.p().raw(),
                1.0f64 as f32,
                2.0f64 as f32
            ),
            c"4 == f.Call(1.0, 2.0)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse3_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64SSE3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 883)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 883), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 883), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64SSE3Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64SSE3Test>::new_assembler_x64_test_assembler_x64_sse3_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64SSE3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSE3TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64SSE3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64SSE3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSE3TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASdTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64FMASdTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64FMASdTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::FMA3) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        // argument in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        Assembler::mulsd(&*masm, XMM3, XMM1);
        Assembler::addsd(&*masm, XMM3, XMM2); // Expected result in xmm3
        masm.allocate_stack_space_i32(DOUBLE_SIZE); // For memory operand
        // vfmadd132sd
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfmadd132sd(XMM8, XMM2, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfmadd213sd(XMM8, XMM0, XMM2);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfmadd231sd(XMM8, XMM0, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmadd132sd_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfmadd213sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmadd231sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        Assembler::mulsd(&*masm, XMM3, XMM1);
        Assembler::subsd(&*masm, XMM3, XMM2); // Expected result in xmm3
        // vfmsub132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfmsub132sd(XMM8, XMM2, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfmsub213sd(XMM8, XMM0, XMM2);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfmsub231sd(XMM8, XMM0, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmsub132sd_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfmsub213sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmsub231sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        Assembler::mulsd(&*masm, XMM3, XMM1);
        masm.move_xmm_register_usize(XMM4, 1 << 63);
        Assembler::xorpd(&*masm, XMM3, XMM4);
        Assembler::addsd(&*masm, XMM3, XMM2); // Expected result in xmm3
        // vfnmadd132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfnmadd132sd(XMM8, XMM2, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfnmadd213sd(XMM8, XMM0, XMM2);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfnmadd231sd(XMM8, XMM0, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmadd132sd_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfnmadd213sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmadd231sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        Assembler::mulsd(&*masm, XMM3, XMM1);
        masm.move_xmm_register_usize(XMM4, 1 << 63);
        Assembler::xorpd(&*masm, XMM3, XMM4);
        Assembler::subsd(&*masm, XMM3, XMM2); // Expected result in xmm3
        // vfnmsub132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfnmsub132sd(XMM8, XMM2, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfnmsub213sd(XMM8, XMM0, XMM2);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfnmsub231sd(XMM8, XMM0, XMM1);
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub132sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmsub132sd_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub213sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfnmsub213sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub231sd
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movsd(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmsub231sd_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.addq::<Register, Immediate>(RSP, Immediate::new(DOUBLE_SIZE));
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f64, f64, f64) -> i32>::from_code(isolate, code.deref());
        check_eq!(
            0,
            GeneratedCode::<unsafe fn(f64, f64, f64) -> i32>::call_with_3_args_2(
                f.p().raw(),
                0.000092662107262076,
                -2.460774966188315,
                -1.0958787393627414
            ),
            c"0 == f.Call(0.000092662107262076, -2.460774966188315, -1.0958787393627414)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma_sd_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64FMA_sd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 914)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 914), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 914), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64FMASdTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64FMASdTest>::new_assembler_x64_test_assembler_x64_fma_sd_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64FMASdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASdTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64FMASdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMASdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64FMASsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64FMASsTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::FMA3) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        masm.mulss(XMM3, XMM1);
        Assembler::addss(&*masm, XMM3, XMM2); // Expected result in xmm3
        masm.allocate_stack_space_i32(DOUBLE_SIZE); // For memory operand
        // vfmadd132ss
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfmadd132ss(XMM8, XMM2, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfmadd213ss(XMM8, XMM0, XMM2);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfmadd231ss(XMM8, XMM0, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmadd132ss_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfmadd213ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmadd231ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        masm.mulss(XMM3, XMM1);
        masm.subss(XMM3, XMM2); // Expected result in xmm3
        // vfmsub132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfmsub132ss(XMM8, XMM2, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfmsub213ss(XMM8, XMM0, XMM2);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfmsub231ss(XMM8, XMM0, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmsub132ss_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfmsub213ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfmsub231ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        masm.mulss(XMM3, XMM1);
        masm.move_xmm_register_u32(XMM4, 1 << 31);
        Assembler::xorps(&*masm, XMM3, XMM4);
        Assembler::addss(&*masm, XMM3, XMM2); // Expected result in xmm3
        // vfnmadd132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfnmadd132ss(XMM8, XMM2, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmadd213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfnmadd213ss(XMM8, XMM0, XMM2);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfnmadd231ss(XMM8, XMM0, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmadd132ss_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfnmadd213ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmadd231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmadd231ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps(&*masm, XMM3, XMM0);
        masm.mulss(XMM3, XMM1);
        masm.move_xmm_register_u32(XMM4, 1 << 31);
        Assembler::xorps(&*masm, XMM3, XMM4);
        masm.subss(XMM3, XMM2); // Expected result in xmm3
        // vfnmsub132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        masm.vfnmsub132ss(XMM8, XMM2, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfmsub213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        masm.vfnmsub213ss(XMM8, XMM0, XMM2);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        masm.vfnmsub231ss(XMM8, XMM0, XMM1);
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub132ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM0);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmsub132ss_operand(XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub213ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM1);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        masm.vfnmsub213ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // vfnmsub231ss
        masm.incq::<Register>(RAX);
        Assembler::movaps(&*masm, XMM8, XMM2);
        Assembler::movss_operand_operand(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vfnmsub231ss_operand(XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(&*masm, XMM8, XMM3);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.addq::<Register, Immediate>(RSP, Immediate::new(DOUBLE_SIZE));
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::from_code(isolate, code.deref());
        check_eq!(
            0,
            GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::call_with_3_args(
                f.p().raw(),
                9.26621069e-05,
                -2.4607749,
                -1.09587872
            ),
            c"0 == f.Call(9.26621069e-05f, -2.4607749f, -1.09587872f)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64FMA_ss".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1136)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1136), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64FMASsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64FMASsTest>::new_assembler_x64_test_assembler_x64_fma_ss_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64FMASsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64FMASsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMASS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64FMASsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMASsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSESsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64SSESsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64SSESsTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        masm.movl(RAX, Immediate::new(0));
        masm.movaps(XMM3, XMM0);
        masm.maxss(XMM3, XMM1);
        masm.ucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(1));
        masm.movaps(XMM3, XMM1);
        masm.minss(XMM3, XMM2);
        masm.ucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(2));
        masm.movaps(XMM3, XMM2);
        masm.subss(XMM3, XMM1);
        masm.ucomiss(XMM3, XMM0);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(3));
        masm.movaps(XMM3, XMM0);
        masm.addss(XMM3, XMM1);
        masm.ucomiss(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(4));
        masm.movaps(XMM3, XMM0);
        masm.mulss(XMM3, XMM1);
        masm.ucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(5));
        masm.movaps(XMM3, XMM0);
        masm.divss(XMM3, XMM1);
        masm.mulss(XMM3, XMM2);
        masm.mulss(XMM3, XMM1);
        masm.ucomiss(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(6));
        // result in eax
        masm.bind(exit.p());
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::from_code(isolate, code.deref());
        let res = GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::call_with_3_args(f.p().raw(), 1.0, 2.0, 3.0);
        printf(c"f(1,2,3) = %d\n".p(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_SS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_SS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64SSE_ss".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1356)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1356), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1356), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64SSESsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64SSESsTest>::new_assembler_x64_test_assembler_x64_sse_ss_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64SSESsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSESsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64SSESsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSESS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64SSESsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSESsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64AVXSsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64AVXSsTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        masm.subq_ps(RSP, Immediate::new(DOUBLE_SIZE * 2)); // For memory operand
        masm.movl(RDX, Immediate::new(-1024049152)); // -123.125
        masm.vmovd(XMM4, RDX);
        masm.vmovss_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM4,
        );
        masm.vmovss(XMM5, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vmovaps(XMM6, XMM5);
        masm.vmovd_register(RCX, XMM6);
        masm.cmpl(RCX, RDX);
        masm.movl(RAX, Immediate::new(9));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(0));
        masm.vmaxss(XMM3, XMM0, XMM1);
        masm.vucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(1));
        masm.vminss(XMM3, XMM1, XMM2);
        masm.vucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(2));
        masm.vsubss(XMM3, XMM2, XMM1);
        masm.vucomiss(XMM3, XMM0);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(3));
        masm.vaddss(XMM3, XMM0, XMM1);
        masm.vucomiss(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(4));
        masm.vmulss(XMM3, XMM0, XMM1);
        masm.vucomiss(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(5));
        masm.vdivss(XMM3, XMM0, XMM1);
        masm.vmulss(XMM3, XMM3, XMM2);
        masm.vmulss(XMM3, XMM3, XMM1);
        masm.vucomiss(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(6));
        // result in eax
        masm.bind(exit.p());
        masm.addq(RSP, Immediate::new(DOUBLE_SIZE * 2));
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::from_code(isolate, code.deref());
        let res = GeneratedCode::<unsafe fn(f32, f32, f32) -> i32>::call_with_3_args(f.p().raw(), 1.0, 2.0, 3.0);
        printf(c"f(1,2,3) = %d\n".p(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64AVX_ss".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1431)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1431), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1431), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64AVXSsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64AVXSsTest>::new_assembler_x64_test_assembler_x64_avx_ss_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64AVXSsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXSS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXSS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64AVXSsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXSsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSdTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64AVXSdTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64AVXSdTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        masm.subq_ps(RSP, Immediate::new(DOUBLE_SIZE * 2)); // For memory operand
        masm.movl(RAX, Immediate::new(0));
        masm.vmaxsd(XMM4, XMM0, XMM1);
        masm.vmovsd_operand(
            {
                rt::local!(v = Operand::construct(RSP, DOUBLE_SIZE));
                *v
            },
            XMM4,
        );
        masm.vmovsd(XMM5, {
            rt::local!(v = Operand::construct(RSP, DOUBLE_SIZE));
            *v
        });
        masm.vmovsd_xmm_register(XMM6, XMM6, XMM5);
        masm.vmovapd(XMM3, XMM6);
        // Test vcvtss2sd & vcvtsd2ss
        masm.movl(RAX, Immediate::new(9));
        masm.movq_register_usize(RDX, 0x426D1A0000000000);
        masm.movq::<Operand, _>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        masm.vcvtsd2ss_operand(XMM6, XMM6, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vcvtss2sd(XMM7, XMM6, XMM6);
        masm.vcvtsd2ss(XMM8, XMM7, XMM7);
        masm.vmovss_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM8,
        );
        masm.vcvtss2sd_operand(XMM9, XMM8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vmovq_register(RCX, XMM9);
        masm.cmpq(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vcvttsd2si
        masm.movl(RAX, Immediate::new(10));
        masm.movl(RDX, Immediate::new(123));
        masm.vcvtlsi2sd(XMM6, XMM6, RDX);
        masm.vcvttsd2si(RCX, XMM6);
        masm.cmpl(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register(RCX, RCX);
        masm.vmovsd_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM6,
        );
        masm.vcvttsd2si_operand(RCX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.cmpl(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vcvttsd2siq
        masm.movl(RAX, Immediate::new(11));
        masm.movq_register_usize(RDX, 0x426D1A94A2000000); // 1.0e12
        masm.vmovq(XMM6, RDX);
        masm.vcvttsd2siq(RCX, XMM6);
        masm.movq_register_usize(RDX, 1000000000000);
        masm.cmpq(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorq_register(RCX, RCX);
        masm.vmovsd_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM6,
        );
        masm.vcvttsd2siq_operand(RCX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.cmpq(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vmovmskpd
        masm.movl(RAX, Immediate::new(12));
        masm.movq_register_usize(RDX, 0x426D1A94A2000000); // 1.0e12
        masm.vmovq(XMM6, RDX);
        masm.movq_register_usize(RDX, 0xC26D1A94A2000000); // -1.0e12
        masm.vmovq(XMM7, RDX);
        masm.shufps(XMM6, XMM7, 0x44);
        masm.vmovmskpd(RDX, XMM6);
        masm.cmpl(RDX, Immediate::new(2));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vpcmpeqd
        masm.movq_register_usize(RDX, 0x0123456789ABCDEF);
        masm.movq_register_usize(RCX, 0x0123456788888888);
        masm.vmovq(XMM6, RDX);
        masm.vmovq(XMM7, RCX);
        masm.vpcmpeqd(XMM8, XMM6, XMM7);
        masm.vmovq_register(RDX, XMM8);
        masm.movq_register_usize(RCX, 0xFFFFFFFF00000000);
        masm.cmpq(RCX, RDX);
        masm.movl(RAX, Immediate::new(13));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vpsllq, vpsrlq
        masm.movl(RAX, Immediate::new(13));
        masm.movq_register_usize(RDX, 0x0123456789ABCDEF);
        masm.vmovq(XMM6, RDX);
        masm.vpsrlq_u8(XMM7, XMM6, 4);
        masm.vmovq_register(RDX, XMM7);
        masm.movq_register_usize(RCX, 0x00123456789ABCDE);
        masm.cmpq(RDX, RCX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.vpsllq_u8(XMM7, XMM6, 12);
        masm.vmovq_register(RDX, XMM7);
        masm.movq_register_usize(RCX, 0x3456789ABCDEF000);
        masm.cmpq(RDX, RCX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vandpd, vorpd, vxorpd
        masm.movl(RAX, Immediate::new(14));
        masm.movl(RDX, Immediate::new(0x00FF00FF));
        masm.movl(RCX, Immediate::new(0x0F0F0F0F));
        masm.vmovd(XMM4, RDX);
        masm.vmovd(XMM5, RCX);
        masm.vandpd(XMM6, XMM4, XMM5);
        masm.vmovd_register(RDX, XMM6);
        masm.cmpl(RDX, Immediate::new(0x000F000F));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.vorpd(XMM6, XMM4, XMM5);
        masm.vmovd_register(RDX, XMM6);
        masm.cmpl(RDX, Immediate::new(0x0FFF0FFF));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.vxorpd(XMM6, XMM4, XMM5);
        masm.vmovd_register(RDX, XMM6);
        masm.cmpl(RDX, Immediate::new(0x0FF00FF0));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vsqrtsd
        masm.movl(RAX, Immediate::new(15));
        masm.movq_register_usize(RDX, 0x4004000000000000); // 2.5
        masm.vmovq(XMM4, RDX);
        masm.vmulsd(XMM5, XMM4, XMM4);
        masm.vmovsd_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM5,
        );
        masm.vsqrtsd(XMM6, XMM5, XMM5);
        masm.vmovq_register(RCX, XMM6);
        masm.cmpq(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.vsqrtsd_operand(XMM7, XMM7, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vmovq_register(RCX, XMM7);
        masm.cmpq(RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vroundsd
        masm.movl(RAX, Immediate::new(16));
        masm.movq_register_usize(RDX, 0x4002000000000000); // 2.25
        masm.vmovq(XMM4, RDX);
        masm.vroundsd(XMM5, XMM4, XMM4, RoundingMode::RoundUp);
        masm.movq_register_usize(RCX, 0x4008000000000000); // 3.0
        masm.vmovq(XMM6, RCX);
        masm.vucomisd(XMM5, XMM6);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vcvtlsi2sd
        masm.movl(RAX, Immediate::new(17));
        masm.movl(RDX, Immediate::new(6));
        masm.movq_register_usize(RCX, 0x4018000000000000); // 6.0
        masm.vmovq(XMM5, RCX);
        masm.vcvtlsi2sd(XMM6, XMM6, RDX);
        masm.vucomisd(XMM5, XMM6);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl::<Operand, _>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        masm.vcvtlsi2sd_operand(XMM7, XMM7, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vucomisd(XMM5, XMM6);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vcvtqsi2sd
        masm.movl(RAX, Immediate::new(18));
        masm.movq_register_usize(RDX, 0x2000000000000000); // 2 << 0x3C
        masm.movq_register_usize(RCX, 0x43C0000000000000);
        masm.vmovq(XMM5, RCX);
        masm.vcvtqsi2sd(XMM6, XMM6, RDX);
        masm.vucomisd(XMM5, XMM6);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Test vcvtsd2si
        masm.movl(RAX, Immediate::new(19));
        masm.movq_register_usize(RDX, 0x4018000000000000); // 6.0
        masm.vmovq(XMM5, RDX);
        masm.vcvtsd2si(RCX, XMM5);
        masm.cmpl(RCX, Immediate::new(6));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movq_register_usize(RDX, 0x3FF0000000000000); // 1.0
        masm.vmovq(XMM7, RDX);
        masm.vmulsd(XMM1, XMM1, XMM7);
        masm.movq::<Operand, _>(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        masm.vmovq_operand(XMM6, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.vmulsd(XMM1, XMM1, XMM6);
        masm.vucomisd(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(1));
        masm.vminsd(XMM3, XMM1, XMM2);
        masm.vucomisd(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(2));
        masm.vsubsd(XMM3, XMM2, XMM1);
        masm.vucomisd(XMM3, XMM0);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(3));
        masm.vaddsd(XMM3, XMM0, XMM1);
        masm.vucomisd(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(4));
        masm.vmulsd(XMM3, XMM0, XMM1);
        masm.vucomisd(XMM3, XMM1);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(5));
        masm.vdivsd(XMM3, XMM0, XMM1);
        masm.vmulsd(XMM3, XMM3, XMM2);
        masm.vmulsd(XMM3, XMM3, XMM1);
        masm.vucomisd(XMM3, XMM2);
        masm.j(Condition::ParityEven, exit.p(), LabelDistance::Far);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.movl(RAX, Immediate::new(6));
        // result in eax
        masm.bind(exit.p());
        masm.addq(RSP, Immediate::new(DOUBLE_SIZE * 2));
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f64, f64, f64) -> i32>::from_code(isolate, code.deref());
        let res = GeneratedCode::<unsafe fn(f64, f64, f64) -> i32>::call_with_3_args_2(f.p().raw(), 1.0, 2.0, 3.0);
        printf(c"f(1,2,3) = %d\n".p(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx_sd_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64AVX_sd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1515)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1515), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1515), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64AVXSdTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64AVXSdTest>::new_assembler_x64_test_assembler_x64_avx_sd_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64AVXSdTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSdTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXSdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64AVXSdTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXSdTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64BMI1Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64BMI1Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::BMI1) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(&*masm, RCX, 0x1122334455667788); // source operand
        masm.pushq(RCX); // For memory operand
        // andn
        Assembler::movq_register_usize(&*masm, RDX, 0x1000000020000000);
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        masm.andnq(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x0122334455667788); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.andnq_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x0122334455667788); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.andnl(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667788); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.andnl_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667788); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // bextr
        Assembler::movq_register_usize(&*masm, RDX, 0x0000000000002808);
        masm.incq::<Register>(RAX);
        masm.bextrq(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000003344556677); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bextrq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000003344556677); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bextrl(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000556677); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bextrl_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000556677); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // blsi
        masm.incq::<Register>(RAX);
        masm.blsiq(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsiq_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsil(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsil_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // blsmsk
        masm.incq::<Register>(RAX);
        masm.blsmskq(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsmskq_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsmskl(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsmskl_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // blsr
        masm.incq::<Register>(RAX);
        masm.blsrq(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x1122334455667780); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsrq_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x1122334455667780); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsrl(R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667780); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.blsrl_operand(R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667780); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // tzcnt
        masm.incq::<Register>(RAX);
        Assembler::tzcntq(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::tzcntq_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::tzcntl(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::tzcntl_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.popq(RCX);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(isolate, code.deref());
        check_eq!(0, GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw()), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bmi1_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64BMI1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1753)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1753), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1753), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64BMI1Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64BMI1Test>::new_assembler_x64_test_assembler_x64_bmi1_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64BMI1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI1TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64BMI1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64BMI1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LZCNTTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64LZCNTTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64LZCNTTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::LZCNT) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(&*masm, RCX, 0x1122334455667788); // source operand
        masm.pushq(RCX); // For memory operand
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        Assembler::lzcntq(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::lzcntq_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::lzcntl(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 1); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::lzcntl_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 1); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.popq(RCX);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(isolate, code.deref());
        check_eq!(0, GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw()), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_lzcnt_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64LZCNT".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1941)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1941), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1941), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64LZCNTTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64LZCNTTest>::new_assembler_x64_test_assembler_x64_lzcnt_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64LZCNTTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LZCNTTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64LZCNTTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64LZCNTTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64LZCNTTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64POPCNTTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64POPCNTTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64POPCNTTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(&*masm, RCX, 0x1111111111111100); // source operand
        masm.pushq(RCX); // For memory operand
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        Assembler::popcntq(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000E); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::popcntq_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000000E); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::popcntl(&*masm, R8, RCX);
        Assembler::movq_register_usize(&*masm, R9, 6); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::popcntl_operand(&*masm, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 6); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.popq(RCX);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(isolate, code.deref());
        check_eq!(0, GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw()), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_popcnt_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64POPCNT".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1999)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1999), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 1999), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64POPCNTTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64POPCNTTest>::new_assembler_x64_test_assembler_x64_popcnt_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64POPCNTTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64POPCNTTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64POPCNTTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64POPCNTTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64POPCNTTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64BMI2Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64BMI2Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::BMI2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 2048]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        let mut exit = Label::new();
        masm.pushq(RBX); // save rbx
        Assembler::movq_register_usize(&*masm, RCX, 0x1122334455667788); // source operand
        masm.pushq(RCX); // For memory operand
        // bzhi
        Assembler::movq_register_usize(&*masm, RDX, 9);
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number
        masm.bzhiq(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bzhiq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bzhil(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.bzhil_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // mulx
        Assembler::movq_register_usize(&*masm, RDX, 0x0000000000001000);
        masm.incq::<Register>(RAX);
        masm.mulxq(R8, R9, RCX);
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000000000112); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq_register_usize(&*masm, RBX, 0x2334455667788000); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R9, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.mulxq_operand(R8, R9, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000000000112); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq_register_usize(&*masm, RBX, 0x2334455667788000); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R9, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.mulxl(R8, R9, RCX);
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000000000556); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000067788000); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R9, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.mulxl_operand(R8, R9, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000000000556); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq_register_usize(&*masm, RBX, 0x0000000067788000); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R9, RBX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // pdep
        Assembler::movq_register_usize(&*masm, RDX, 0xFFFFFFFFFFFFFFF0);
        masm.incq::<Register>(RAX);
        masm.pdepq(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x1122334455667400); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pdepq_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x1122334455667400); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pdepl(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667400); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pdepl_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x0000000055667400); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // pext
        Assembler::movq_register_usize(&*masm, RDX, 0xFFFFFFFFFFFFFFF0);
        masm.incq::<Register>(RAX);
        masm.pextq(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pextq_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pextl(R8, RDX, RCX);
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000FFFE); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.pextl_operand(R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(&*masm, R9, 0x000000000000FFFE); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // sarx
        Assembler::movq_register_usize(&*masm, RDX, 4);
        masm.incq::<Register>(RAX);
        masm.sarxq(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.sarxq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.sarxl(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.sarxl_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // shlx
        Assembler::movq_register_usize(&*masm, RDX, 4);
        masm.incq::<Register>(RAX);
        masm.shlxq(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x1223344556677880); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shlxq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x1223344556677880); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shlxl(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000056677880); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shlxl_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000056677880); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // shrx
        Assembler::movq_register_usize(&*masm, RDX, 4);
        masm.incq::<Register>(RAX);
        masm.shrxq(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shrxq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shrxl(R8, RCX, RDX);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.shrxl_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // rorx
        masm.incq::<Register>(RAX);
        masm.rorxq(R8, RCX, 4);
        Assembler::movq_register_usize(&*masm, R9, 0x8112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.rorxq_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            4,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x8112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.rorxl(R8, RCX, 4);
        Assembler::movq_register_usize(&*masm, R9, 0x0000000085566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.rorxl_operand(
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            4,
        );
        Assembler::movq_register_usize(&*masm, R9, 0x0000000085566778); // expected result
        Assembler::cmpq::<Register, Register>(&*masm, R8, R9);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.xorl_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        masm.popq(RCX);
        masm.popq(RBX);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_code(isolate, code.deref());
        check_eq!(0, GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw()), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bmi2_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64BMI2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2057)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2057), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2057), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64BMI2Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64BMI2Test>::new_assembler_x64_test_assembler_x64_bmi2_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64BMI2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI2TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64BMI2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64BMI2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64BMI2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64JumpTables1Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64JumpTables1Test {
    pub unsafe fn test_body(&self) {
        // Test jump tables with forward jumps.

        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), unique_ptr::new()));
        let num_cases: i32 = 512;
        rt::local!(values, [i32; 512]);
        isolate.random_number_generator().next_bytes(values.cast(), rt::len(values) * size_of::<i32>());
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels.cast::<Label>(), rt::len(labels), |e_1| *e_1.m() = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        masm.leaq(ARG2, Operand::new(table.p(), 0));
        masm.jmp_operand(
            {
                rt::local!(v = Operand::construct_with_index(ARG2, ARG1, ScaleFactor::Times8, 0));
                *v
            },
            false,
        );
        masm.ud2();
        masm.bind(table.p());
        for i in 0..num_cases {
            masm.dq(labels.cast::<Label>().offset(i as isize));
        }
        for i in 0..num_cases {
            masm.bind(labels.cast::<Label>().offset(i as isize));
            Assembler::movq::<Register, Immediate>(
                &*masm,
                RAX,
                Immediate::new(*values.cast::<i32>().offset(i as isize)),
            );
            masm.jmp(done.p(), LabelDistance::Far);
        }
        masm.bind(done.p());
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(isize) -> i32>::from_code(isolate, code.deref());
        for i in 0..num_cases {
            let res = GeneratedCode::<unsafe fn(isize) -> i32>::call_with_arg_i32_2(f.p().raw(), i as isize);
            printf(c"f(%d) = %d\n".p(), rt::va!(i, res));
            check_eq!(*values.cast::<i32>().offset(i as isize), res, c"values[i] == res");
        }
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_jump_tables1_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64JumpTables1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2318)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2318), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2318), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64JumpTables1Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64JumpTables1Test>::new_assembler_x64_test_assembler_x64_jump_tables1_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64JumpTables1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables1TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64JumpTables1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64JumpTables1TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64JumpTables2Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64JumpTables2Test {
    pub unsafe fn test_body(&self) {
        // Test jump tables with backwards jumps.

        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), unique_ptr::new()));
        let num_cases: i32 = 512;
        rt::local!(values, [i32; 512]);
        isolate.random_number_generator().next_bytes(values.cast(), rt::len(values) * size_of::<i32>());
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels.cast::<Label>(), rt::len(labels), |e_1| *e_1.m() = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        masm.leaq(ARG2, Operand::new(table.p(), 0));
        masm.jmp_operand(
            {
                rt::local!(v = Operand::construct_with_index(ARG2, ARG1, ScaleFactor::Times8, 0));
                *v
            },
            false,
        );
        masm.ud2();
        for i in 0..num_cases {
            masm.bind(labels.cast::<Label>().offset(i as isize));
            Assembler::movq::<Register, Immediate>(
                &*masm,
                RAX,
                Immediate::new(*values.cast::<i32>().offset(i as isize)),
            );
            masm.jmp(done.p(), LabelDistance::Far);
        }
        masm.bind(done.p());
        Assembler::ret(&*masm, 0);
        masm.bind(table.p());
        for i in 0..num_cases {
            masm.dq(labels.cast::<Label>().offset(i as isize));
        }
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(isize) -> i32>::from_code(isolate, code.deref());
        for i in 0..num_cases {
            let res = GeneratedCode::<unsafe fn(isize) -> i32>::call_with_arg_i32_2(f.p().raw(), i as isize);
            printf(c"f(%d) = %d\n".p(), rt::va!(i, res));
            check_eq!(*values.cast::<i32>().offset(i as isize), res, c"values[i] == res");
        }
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_jump_tables2_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64JumpTables2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2364)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2364), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2364), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64JumpTables2Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64JumpTables2Test>::new_assembler_x64_test_assembler_x64_jump_tables2_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64JumpTables2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables2TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64JumpTables2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64JumpTables2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64JumpTables2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64PslldWithXmm15Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.movq_xmm_register(XMM15, ARG1);
        masm.pslld_u8(XMM15, 1);
        masm.movq_register_xmm_register(RAX, XMM15);
        masm.ret(0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(usize) -> usize>::from_buffer_usize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn(usize) -> usize>::call_usize_usize(f.p().raw(), 0x1122334455667788);
        check_eq!(0x22446688AACCEF10, result, c"uint64_t{0x22446688AACCEF10} == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_pslld_with_xmm15_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64PslldWithXmm15".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2411)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2411), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2411), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64PslldWithXmm15Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64PslldWithXmm15Test>::new_assembler_x64_test_assembler_x64_pslld_with_xmm15_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64PslldWithXmm15TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64PslldWithXmm15Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64PslldWithXmm15TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64PslldWithXmm15TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64vmovupsTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64vmovupsTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64vmovupsTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                CodeObjectRequired::new(true),
                external_assembler_buffer(buffer.cast(), rt::len(buffer) as i32)
            )
        );
        Assembler::shufps(&*masm, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(&*masm, XMM1, XMM1, 0); // brocast second argument
        // copy xmm1 to xmm0 through the stack to test the "vmovups reg, mem".
        masm.allocate_stack_space_i32(SIMD128_SIZE);
        masm.vmovups_operand_operand(
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        masm.vmovups_operand(XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f = GeneratedCode::<unsafe fn(f32, f32) -> f32>::from_code(isolate, code.deref());
        let _cmp = -1.5
            == GeneratedCode::<unsafe fn(f32, f32) -> f32>::call_with_2_args_f32(
                f.p().raw(),
                1.5f64 as f32,
                -1.5f64 as f32,
            ) as f64;
        rt::check!(_cmp, v8_fatal, c"-1.5 == f.Call(1.5, -1.5)");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64vmovups_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64vmovups".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2429)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2429), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2429), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64vmovupsTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64vmovupsTest>::new_assembler_x64_test_assembler_x64vmovups_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64vmovupsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64vmovupsTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64vmovupsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64vmovupsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64vmovupsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Regmove256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64Regmove256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64Regmove256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vmovdqa_2_ymm_registers(YMM0, YMM1);
        masm.vmovdqa_ymm_register(YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vmovdqu_2_ymm_registers(YMM10, YMM11);
        masm.vmovdqu_ymm_register(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            YMM0,
        );
        masm.vmovaps_ymm_register(YMM3, YMM1);
        masm.vmovups_operand_operand_ymm_register(
            {
                rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
                *v
            },
            YMM2,
        );
        masm.vmovapd_ymm_register(YMM0, YMM5);
        masm.vmovupd_ymm_register(YMM6, {
            rt::local!(v = Operand::construct_with_index(R8, R9, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vbroadcastss_ymm_register(YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vbroadcastsd(YMM6, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vmovddup_ymm_register(YMM3, YMM2);
        masm.vmovddup_ymm_register_operand(YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vmovshdup_ymm_register(YMM1, YMM2);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // VMOVDQA
        // vmovdqa ymm0,ymm1
        // vmovdqa ymm4,YMMWORD PTR [rbx+rcx*4+0x2710]
        // VMOVDQU
        // vmovdqu ymm10,ymm11
        // vmovdqu ymm9,YMMWORD PTR [rbx+rcx*4+0x2710]
        // vmovdqu YMMWORD PTR [rbx+rcx*4+0x2710],ymm0
        // vmovaps ymm3, ymm1
        // vmovups YMMWORD PTR [rcx+rdx*4+0x2710], ymm2
        // vmovapd ymm0, ymm5
        // vmovupd ymm6, YMMWORD PTR [r8+r9*4+0x2710]
        // vbroadcastss ymm7, DWORD PTR [rbx+rcx*4+0x2710]
        // vbroadcastsd ymm6, QWORD PTR [rbx+rcx*4+0x2710]
        // vmovddup ymm3, ymm2
        // vmovddup ymm4, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vmovshdup ymm1, ymm2
        let mut expected: [u8; 100] = [
            0xC5, 0xFD, 0x6F, 0xC1, 0xC5, 0xFD, 0x6F, 0xA4, 0x8B, 0x10, 0x27, 0, 0, 0xC4, 0x41, 0x7E, 0x7F, 0xDA, 0xC5,
            0x7E, 0x6F, 0x8C, 0x8B, 0x10, 0x27, 0, 0, 0xC5, 0xFE, 0x7F, 0x84, 0x8B, 0x10, 0x27, 0, 0, 0xC5, 0xFC, 0x28,
            0xD9, 0xC5, 0xFC, 0x11, 0x94, 0x91, 0x10, 0x27, 0, 0, 0xC5, 0xFD, 0x28, 0xC5, 0xC4, 0x81, 0x7D, 0x10, 0xB4,
            0x88, 0x10, 0x27, 0, 0, 0xc4, 0xe2, 0x7d, 0x18, 0xbc, 0x8b, 0x10, 0x27, 0, 0, 0xc4, 0xe2, 0x7d, 0x19, 0xb4,
            0x8b, 0x10, 0x27, 0, 0, 0xc5, 0xff, 0x12, 0xda, 0xc5, 0xff, 0x12, 0xa4, 0x8b, 0x10, 0x27, 0, 0, 0xc5, 0xfe,
            0x16, 0xca,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_regmove256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64Regmove256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2463)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2463), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2463), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64Regmove256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64Regmove256bitTest>::new_assembler_x64_test_assembler_x64_regmove256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64Regmove256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Regmove256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64Regmove256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64Regmove256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64Regmove256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64AVX2Op256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vpshufd_ymm_register(YMM1, YMM2, 85);
        masm.vpshufd_ymm_register_operand(
            YMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        masm.vpshuflw_ymm_register(YMM9, YMM10, 85);
        masm.vpshuflw_ymm_register_operand(
            YMM9,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        masm.vpshufhw_ymm_register(YMM1, YMM2, 85);
        masm.vpshufhw_ymm_register_operand(
            YMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        masm.vpblendw_ymm_register(YMM2, YMM3, YMM4, 23);
        masm.vpblendw_ymm_register_operand(
            YMM2,
            YMM3,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            23,
        );
        masm.vpblendvb_ymm_register(YMM1, YMM2, YMM3, YMM4);
        masm.vpalignr_ymm_register(YMM10, YMM11, YMM12, 4);
        masm.vpalignr_ymm_register_operand(
            YMM10,
            YMM11,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            4,
        );
        masm.vbroadcastss_ymm_register_xmm_register(YMM7, XMM0);
        masm.vbroadcastsd_xmm_register(YMM6, XMM5);
        masm.vpbroadcastb(YMM2, XMM1);
        masm.vpbroadcastb::<Operand>(YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpbroadcastw(YMM15, XMM4);
        masm.vpbroadcastw::<Operand>(YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmovsxbw_ymm_register_xmm_register(YMM6, XMM5);
        masm.vpmovsxwd_ymm_register(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmovsxdq_ymm_register_xmm_register(YMM14, XMM6);
        masm.vpmovzxbw_ymm_register(YMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmovzxbd_ymm_register_xmm_register(YMM14, XMM6);
        masm.vpmovzxwd_ymm_register(YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmovzxdq_ymm_register_xmm_register(YMM8, XMM6);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpshufd ymm1, ymm2, 85
        // vpshufd ymm1,YMMWORD PTR [rbx+rcx*4+0x2710], 85
        // vpshuflw ymm9, ymm10, 85,
        // vpshuflw ymm9,YMMWORD PTR [rbx+rcx*4+0x2710], 85
        // vpshufhw ymm1, ymm2, 85
        // vpshufhw ymm1,YMMWORD PTR [rbx+rcx*4+0x2710], 85
        // vpblendw ymm2, ymm3, ymm4, 23
        // vpblendw ymm2, ymm3, YMMWORD PTR [rbx+rcx*4+0x2710], 23
        // vpblendvb ymm1, ymm2, ymm3, ymm4
        // vpalignr ymm10, ymm11, ymm12, 4
        // vpalignr ymm10, ymm11, YMMWORD PTR [rbx+rcx*4+0x2710], 4
        // vbroadcastss ymm7, xmm0
        // vbroadcastsd ymm7, xmm0
        // vpbroadcastb ymm2, xmm1
        // vpbroadcastb ymm3, BYTE PTR [rbx+rcx*4+0x2710]
        // vpbroadcastw ymm15, xmm4
        // vpbroadcastw ymm5, WORD PTR [rbx+rcx*4+0x2710]
        // vpmovsxbw ymm6, xmm5
        // vpmovsxwd ymm1, XMMWORD PTR [rbx+rcx*4+0x2710]
        // vpmovsxdq ymm14, xmm6
        // vpmovzxbw ymm0, XMMWORD PTR [rbx+rcx*4+0x2710]
        // vpmovzxbd ymm14 xmm6
        // vpmovzxwd ymm7, XMMWORD PTR [rbx+rcx*4+0x2710]
        // vpmovzxdq ymm8, xmm6
        let mut expected: [u8; 176] = [
            0xC5, 0xFD, 0x70, 0xCA, 0x55, 0xC5, 0xFD, 0x70, 0x8C, 0x8B, 0x10, 0x27, 0, 0, 0x55, 0xC4, 0x41, 0x7F, 0x70,
            0xCA, 0x55, 0xC5, 0x7F, 0x70, 0x8C, 0x8B, 0x10, 0x27, 0, 0, 0x55, 0xC5, 0xFE, 0x70, 0xCA, 0x55, 0xC5, 0xFE,
            0x70, 0x8C, 0x8B, 0x10, 0x27, 0, 0, 0x55, 0xC4, 0xE3, 0x65, 0x0E, 0xD4, 0x17, 0xC4, 0xE3, 0x65, 0x0E, 0x94,
            0x8B, 0x10, 0x27, 0, 0, 0x17, 0xC4, 0xE3, 0x6D, 0x4C, 0xCB, 0x40, 0xC4, 0x43, 0x25, 0x0F, 0xD4, 4, 0xC4,
            0x63, 0x25, 0x0F, 0x94, 0x8B, 0x10, 0x27, 0, 0, 4, 0xc4, 0xe2, 0x7d, 0x18, 0xf8, 0xc4, 0xe2, 0x7d, 0x19,
            0xf5, 0xc4, 0xe2, 0x7d, 0x78, 0xd1, 0xc4, 0xe2, 0x7d, 0x78, 0x9c, 0x8b, 0x10, 0x27, 0, 0, 0xc4, 0x62, 0x7d,
            0x79, 0xfc, 0xc4, 0xe2, 0x7d, 0x79, 0xac, 0x8b, 0x10, 0x27, 0, 0, 0xc4, 0xe2, 0x7d, 0x20, 0xf5, 0xc4, 0xe2,
            0x7d, 0x23, 0x8c, 0x8b, 0x10, 0x27, 0, 0, 0xc4, 0x62, 0x7d, 0x25, 0xf6, 0xc4, 0xe2, 0x7d, 0x30, 0x84, 0x8b,
            0x10, 0x27, 0, 0, 0xc4, 0x62, 0x7d, 0x31, 0xf6, 0xc4, 0xe2, 0x7d, 0x33, 0xbc, 0x8b, 0x10, 0x27, 0, 0, 0xc4,
            0x62, 0x7d, 0x35, 0xc6,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx2_op256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64AVX2Op256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2534)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2534), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2534), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64AVX2Op256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64AVX2Op256bitTest>::new_assembler_x64_test_assembler_x64_avx2_op256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVX2Op256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64AVX2Op256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64AVX2Op256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVX2Op256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64FloatingPoint256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vandpd_ymm_register(YMM1, YMM3, YMM5);
        masm.vminpd_ymm_register_operand(YMM2, YMM3, {
            rt::local!(v = Operand::construct_with_index(R8, R9, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vsqrtps_ymm_register(YMM0, YMM1);
        masm.vunpcklps_ymm_register(YMM2, YMM3, YMM14);
        masm.vsubps_ymm_register(YMM10, YMM11, YMM12);
        masm.vroundps_ymm_register(YMM9, YMM2, RoundingMode::RoundUp);
        masm.vroundpd_ymm_register(YMM9, YMM2, RoundingMode::RoundToNearest);
        masm.vhaddps_ymm_register(YMM1, YMM2, YMM3);
        masm.vhaddps_ymm_register_operand(YMM0, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vblendvps_ymm_register(YMM0, YMM3, YMM5, YMM9);
        masm.vblendvpd_ymm_register(YMM7, YMM4, YMM3, YMM1);
        masm.vshufps_ymm_register(YMM3, YMM1, YMM2, 0x75);
        masm.vsqrtpd_ymm_register(YMM1, YMM2);
        masm.vsqrtpd_ymm_register_operand(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcvtpd2ps_ymm_register(XMM1, YMM2);
        masm.vcvtpd2ps_operand256(XMM2, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcvtps2dq_ymm_register(YMM3, YMM4);
        masm.vcvtps2dq_ymm_register_operand(YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcvttpd2dq_ymm_register(XMM6, YMM8);
        masm.vcvttpd2dq_operand256(XMM10, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcvtdq2pd_ymm_register(YMM1, XMM2);
        masm.vcvtdq2pd_ymm_register_operand(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcvttps2dq_ymm_register(YMM3, YMM2);
        {
            rt::local!(t, Operand256);
            masm.vcvttps2dq_ymm_register_operand(
                YMM3,
                ({
                    t.construct(RBX, RCX, ScaleFactor::Times4, 10000);
                    t
                })
                .base,
            );
        }
        masm.vperm2f128(YMM1, YMM2, YMM3, 2);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vandpd ymm1, ymm3, ymm5
        // vminpd ymm2, ymm3, YMMWORD PTR [r8+r9*4+0x2710]
        // VSQRTPS
        // VUNPCKLPS
        // VSUBPS
        // vroundps ymm9, ymm2, 0xA
        // vroundpd ymm9, ymm2, 0x8
        // VHADDPS ymm1, ymm2, ymm3
        // VHADDPS ymm0, ymm1, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vblendvps ymm0, ymm3, ymm5, ymm9
        // vblendvpd ymm7, ymm4, ymm3, ymm1
        // vshufps ymm3, ymm1, ymm2, 0x75
        // vsqrtpd ymm1, ymm2
        // vsqrtpd ymm1, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vcvtpd2ps xmm1, ymm2
        // vcvtpd2ps xmm2, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vcvtps2dq ymm3, ymm4
        // vcvtps2dq ymm5, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vcvttpd2dq xmm6, ymm8
        // vcvttpd2dq xmm10, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vcvtdq2pd ymm1, xmm2
        // vcvtdq2pd ymm1, XMMWORD PTR [rbx+rcx*4+0x2710]
        // vcvttps2dq ymm3, ymm2
        // vcvttps2dq ymm3, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vperm2f128 ymm1, ymm2, ymm3, 2
        let mut expected: [u8; 155] = [
            0xC5, 0xE5, 0x54, 0xCD, 0xC4, 0x81, 0x65, 0x5D, 0x94, 0x88, 0x10, 0x27, 0, 0, 0xC5, 0xFC, 0x51, 0xC1, 0xC4,
            0xC1, 0x64, 0x14, 0xD6, 0xC4, 0x41, 0x24, 0x5C, 0xD4, 0xC4, 0x63, 0x7D, 8, 0xCA, 0x0A, 0xC4, 0x63, 0x7D, 9,
            0xCA, 8, 0xC5, 0xEF, 0x7C, 0xCB, 0xc5, 0xf7, 0x7c, 0x84, 0x8b, 0x10, 0x27, 0, 0, 0xC4, 0xE3, 0x65, 0x4A,
            0xC5, 0x90, 0xC4, 0xE3, 0x5D, 0x4B, 0xFB, 0x10, 0xC5, 0xF4, 0xC6, 0xDA, 0x75, 0xC5, 0xFD, 0x51, 0xCA, 0xC5,
            0xFD, 0x51, 0x8C, 0x8B, 0x10, 0x27, 0, 0, 0xC5, 0xFD, 0x5A, 0xCA, 0xC5, 0xFD, 0x5A, 0x94, 0x8B, 0x10, 0x27,
            0, 0, 0xC5, 0xFD, 0x5B, 0xDC, 0xC5, 0xFD, 0x5B, 0xAC, 0x8B, 0x10, 0x27, 0, 0, 0xC4, 0xC1, 0x7D, 0xE6, 0xF0,
            0xC5, 0x7D, 0xE6, 0x94, 0x8B, 0x10, 0x27, 0, 0, 0xC5, 0xFE, 0xE6, 0xCA, 0xC5, 0xFE, 0xE6, 0x8C, 0x8B, 0x10,
            0x27, 0, 0, 0xC5, 0xFE, 0x5B, 0xDA, 0xC5, 0xFE, 0x5B, 0x9C, 0x8B, 0x10, 0x27, 0, 0, 0xc4, 0xe3, 0x6d, 6,
            0xcb, 2,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_floating_point256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64FloatingPoint256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2628)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2628), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2628), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64FloatingPoint256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64FloatingPoint256bitTest>::new_assembler_x64_test_assembler_x64_floating_point256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FloatingPoint256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest),
    pub setup:
        unsafe fn(*mut AssemblerX64TestAssemblerX64FloatingPoint256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64FloatingPoint256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64FloatingPoint256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Integer256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64Integer256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64Integer256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        // SSE2_AVX_INSTRUCTION
        masm.vpunpcklbw_ymm_register(YMM9, YMM2, YMM0);
        masm.vpacksswb_ymm_register(YMM8, YMM3, YMM1);
        masm.vpcmpgtw_ymm_register(YMM2, YMM7, YMM9);
        masm.vpand_ymm_register(YMM2, YMM3, YMM4);
        masm.vpmaxsw_ymm_register_operand(YMM10, YMM11, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpaddb_ymm_register(YMM1, YMM2, YMM3);
        masm.vpsraw_ymm_register(YMM7, YMM1, XMM4);
        masm.vpsllq_ymm_register(YMM3, YMM2, XMM1);
        // SSSE3_AVX_INSTRUCTION
        masm.vpshufb_ymm_register(YMM1, YMM2, YMM3);
        masm.vphaddw_ymm_register(YMM8, YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmaddubsw_ymm_register(YMM5, YMM7, YMM9);
        masm.vpsignd_ymm_register(YMM7, YMM0, YMM1);
        masm.vpmulhrsw_ymm_register(YMM4, YMM3, YMM1);
        masm.vpabsb_ymm_register(YMM1, YMM2);
        masm.vpabsb_ymm_register_operand(YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpabsw_ymm_register(YMM6, YMM5);
        masm.vpabsd_ymm_register(YMM7, YMM10);
        // SSE4_AVX_INSTRUCTION
        masm.vpmuldq_ymm_register(YMM1, YMM5, YMM6);
        masm.vpcmpeqq_ymm_register(YMM0, YMM2, YMM3);
        masm.vpackusdw_ymm_register(YMM4, YMM2, YMM0);
        masm.vpminud_ymm_register_operand(YMM8, YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vpmaxsb_ymm_register(YMM3, YMM4, YMM7);
        masm.vpmulld_ymm_register(YMM6, YMM5, YMM3);
        // SSE4_2_AVX_INSTRUCTION
        masm.vpcmpgtq_ymm_register(YMM3, YMM2, YMM0);
        masm.vpermq(
            YMM8,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            0x1E,
        );
        masm.vpermq_ymm_register(YMM5, YMM3, 0xD8);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // SSE2_AVX_INSTRUCTION
        // vpunpcklbw ymm9, ymm2, ymm0
        // vpacksswb ymm8, ymm3, ymm1
        // vpcmpgtw ymm2, ymm7, ymm9
        // vpand ymm2, ymm3, ymm4
        // vpmaxsw ymm10, ymm11, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vpaddb ymm1, ymm2, ymm3
        // vpsraw ymm7, ymm1, xmm4
        // vpsllq ymm3, ymm2, xmm1
        // SSSE3_AVX_INSTRUCTION
        // vpshufb ymm1, ymm2, ymm3
        // vphaddw ymm8, ymm9, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vpmaddubsw ymm5, ymm7, ymm9
        // vpsignd ymm7, ymm0, ymm1
        // vpmulhrsw ymm4, ymm3, ymm1
        // vpabsb ymm1, ymm2
        // vpabsb ymm3, YMMWORD PTR [rbx+rcx+0x2710]
        // vpabsw ymm6, ymm5
        // vpabsd ymm7, ymm10
        // SSE4_AVX_INSTRUCTION
        // vpmuldq ymm1, ymm5, ymm6
        // vpcmpeqq ymm0, ymm2, ymm3
        // vpackusdw ymm4, ymm2, ymm0
        // vpminud ymm8, ymm9, YMMWORD PTR [rbx+rcx*4+0x2710]
        // vpmaxsb ymm3, ymm4, ymm7
        // vpmulld ymm6, ymm5, ymm3
        // SSE4_2_AVX_INSTRUCTION
        // vpcmpgtq ymm3, ymm2, ymm0
        // vpermq ymm8, YMMWORD PTR [rbx+rcx*4+0x2710], 0x1e
        // vpermq ymm5, ymm3, 0xD8
        let mut expected: [u8; 150] = [
            0xC5, 0x6D, 0x60, 0xC8, 0xC5, 0x65, 0x63, 0xC1, 0xC4, 0xC1, 0x45, 0x65, 0xD1, 0xC5, 0xE5, 0xDB, 0xD4, 0xC5,
            0x25, 0xEE, 0x94, 0x8B, 0x10, 0x27, 0, 0, 0xC5, 0xED, 0xFC, 0xCB, 0xC5, 0xF5, 0xE1, 0xFC, 0xC5, 0xED, 0xF3,
            0xD9, 0xC4, 0xE2, 0x6D, 0, 0xCB, 0xC4, 0x62, 0x35, 1, 0x84, 0x8B, 0x10, 0x27, 0, 0, 0xC4, 0xC2, 0x45, 4,
            0xE9, 0xC4, 0xE2, 0x7D, 0x0A, 0xF9, 0xC4, 0xE2, 0x65, 0x0B, 0xE1, 0xC4, 0xE2, 0x7D, 0x1C, 0xCA, 0xC4, 0xE2,
            0x7D, 0x1C, 0x9C, 0x8b, 0x10, 0x27, 0, 0, 0xC4, 0xE2, 0x7D, 0x1D, 0xF5, 0xC4, 0xC2, 0x7D, 0x1E, 0xFA, 0xC4,
            0xE2, 0x55, 0x28, 0xCE, 0xC4, 0xE2, 0x6D, 0x29, 0xC3, 0xC4, 0xE2, 0x6D, 0x2B, 0xE0, 0xC4, 0x62, 0x35, 0x3B,
            0x84, 0x8B, 0x10, 0x27, 0, 0, 0xC4, 0xE2, 0x5D, 0x3C, 0xDF, 0xC4, 0xE2, 0x55, 0x40, 0xF3, 0xC4, 0xE2, 0x6D,
            0x37, 0xD8, 0xC4, 0x63, 0xFD, 0, 0x84, 0x8B, 0x10, 0x27, 0, 0, 0x1E, 0xC4, 0xE3, 0xFD, 0, 0xEB, 0xD8,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_integer256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64Integer256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2725)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2725), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2725), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64Integer256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64Integer256bitTest>::new_assembler_x64_test_assembler_x64_integer256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64Integer256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Integer256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64Integer256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64Integer256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64Integer256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64CmpOperations256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vcmpeqps_ymm_register(YMM1, YMM2, YMM4);
        masm.vcmpltpd_ymm_register_operand(YMM4, YMM7, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcmpleps_ymm_register_operand(YMM9, YMM8, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vcmpunordpd_ymm_register(YMM3, YMM7, YMM8);
        masm.vcmpneqps_ymm_register(YMM3, YMM5, YMM9);
        masm.vcmpnltpd_ymm_register(YMM10, YMM12, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vcmpnleps_ymm_register(YMM9, YMM11, {
            rt::local!(v = Operand::construct_with_index(R10, R9, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vcmpgepd(YMM13, YMM3, YMM12);
        masm.vptest_ymm_register(YMM7, YMM1);
        masm.vptest_ymm_register_operand(YMM10, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vcmpeqps ymm1, ymm2, ymm4
        // vcmpltpd ymm4, ymm7, YMMWORD PTR [rcx+rdx*4+0x2710]
        // vcmpleps ymm9, ymm8, YMMWORD PTR [r8+r11*8+0x2710]
        // vcmpunordpd ymm3, ymm7, ymm8
        // vcmpneqps ymm3, ymm5, ymm9
        // vcmpnltpd ymm10, ymm12, YMMWORD PTR [r12+r11*4+0x2710]
        // vcmpnleps ymm9, ymm11, YMMWORD PTR [r10+r9*8+0x2710]
        // vcmpgepd ymm13, ymm3, ymm12
        // vptest ymm7, ymm1
        // vptest ymm10, YMMWORD PTR [rbx+rcx*4+0x2710]
        let mut expected: [u8; 81] = [
            0xC5, 0xEC, 0xC2, 0xCC, 0, 0xC5, 0xC5, 0xC2, 0xA4, 0x91, 0x10, 0x27, 0, 0, 1, 0xC4, 1, 0x3C, 0xC2, 0x8C,
            0xD8, 0x10, 0x27, 0, 0, 2, 0xC4, 0xC1, 0x45, 0xC2, 0xD8, 3, 0xC4, 0xC1, 0x54, 0xC2, 0xD9, 4, 0xC4, 1, 0x1D,
            0xC2, 0x94, 0x9C, 0x10, 0x27, 0, 0, 5, 0xC4, 1, 0x24, 0xC2, 0x8C, 0xCA, 0x10, 0x27, 0, 0, 6, 0xC4, 0x41,
            0x65, 0xC2, 0xEC, 0x0D, 0xc4, 0xe2, 0x7d, 0x17, 0xf9, 0xc4, 0x62, 0x7d, 0x17, 0x94, 0x8b, 0x10, 0x27, 0, 0,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_cmp_operations256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64CmpOperations256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2841)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2841), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2841), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64CmpOperations256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64CmpOperations256bitTest>::new_assembler_x64_test_assembler_x64_cmp_operations256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpOperations256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest),
    pub setup:
        unsafe fn(*mut AssemblerX64TestAssemblerX64CmpOperations256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64CmpOperations256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64CmpOperations256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMA256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64FMA256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64FMA256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vfmadd132ps_ymm_register(YMM1, YMM2, YMM4);
        masm.vfmadd213ps_ymm_register(YMM3, YMM5, YMM9);
        masm.vfmadd231ps_ymm_register(YMM1, YMM3, YMM5);
        masm.vfnmadd132ps_ymm_register(YMM1, YMM2, YMM4);
        masm.vfnmadd213ps_ymm_register(YMM3, YMM5, YMM9);
        masm.vfnmadd231ps_ymm_register(YMM1, YMM3, YMM5);
        masm.vfmadd132ps_ymm_register_operand(YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfmadd213ps_ymm_register_operand(YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vfmadd231ps_ymm_register_operand(YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfnmadd132ps_ymm_register_operand(YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfnmadd213ps_ymm_register_operand(YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vfnmadd231ps_ymm_register_operand(YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfmadd132pd_ymm_register(YMM1, YMM2, YMM4);
        masm.vfmadd213pd_ymm_register(YMM3, YMM5, YMM9);
        masm.vfmadd231pd_ymm_register(YMM1, YMM3, YMM5);
        masm.vfnmadd132pd_ymm_register(YMM1, YMM2, YMM4);
        masm.vfnmadd213pd_ymm_register(YMM3, YMM5, YMM9);
        masm.vfnmadd231pd_ymm_register(YMM1, YMM3, YMM5);
        masm.vfmadd132pd_ymm_register_operand(YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfmadd213pd_ymm_register_operand(YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vfmadd231pd_ymm_register_operand(YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfnmadd132pd_ymm_register_operand(YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        masm.vfnmadd213pd_ymm_register_operand(YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::Times8, 10000));
            *v
        });
        masm.vfnmadd231pd_ymm_register_operand(YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::Times4, 10000));
            *v
        });
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vfmadd132ps ymm1, ymm2, ymm4
        // vfmadd213ps ymm3, ymm5, ymm9
        // vfmadd231ps ymm1, ymm3, ymm5
        // vfnmadd132ps ymm1, ymm2, ymm4
        // vfnmadd213ps ymm3, ymm5, ymm9
        // vfnmadd231ps ymm1, ymm3, ymm5
        // vfmadd132ps ymm1, ymm2, YMMWORD PTR [rcx+rdx*4+0x2710]
        // vfmadd213ps ymm3, ymm5, YMMWORD PTR [r8+r11*8+0x2710]
        // vfmadd231ps ymm1, ymm3, YMMWORD PTR [r12+r11*4+0x2710]
        // vfnmadd132ps ymm1, ymm2, YMMWORD PTR [rcx+rdx*4+0x2710]
        // vfnmadd213ps ymm3, ymm5, YMMWORD PTR [r8+r11*8+0x2710]
        // vfnmadd231ps ymm1, ymm3, YMMWORD PTR [r12+r11*4+0x2710]
        // vfmadd132pd ymm1, ymm2, ymm4
        // vfmadd213pd ymm3, ymm5, ymm9
        // vfmadd231pd ymm1, ymm3, ymm5
        // vfnmadd132pd ymm1, ymm2, ymm4
        // vfnmadd213pd ymm3, ymm5, ymm9
        // vfnmadd231pd ymm1, ymm3, ymm5
        // vfmadd132pd ymm1, ymm2, YMMWORD PTR [rcx+rdx*4+0x2710]
        // vfmadd213pd ymm3, ymm5, YMMWORD PTR [r8+r11*8+0x2710]
        // vfmadd231pd ymm1, ymm3, YMMWORD PTR [r12+r11*4+0x2710]
        // vfnmadd132pd ymm1, ymm2, YMMWORD PTR [rcx+rdx*4+0x2710]
        // vfnmadd213pd ymm3, ymm5, YMMWORD PTR [r8+r11*8+0x2710]
        // vfnmadd231pd ymm1, ymm3, YMMWORD PTR [r12+r11*4+0x2710]
        let mut expected: [u8; 180] = [
            0xC4, 0xE2, 0x6D, 0x98, 0xCC, 0xC4, 0xC2, 0x55, 0xA8, 0xD9, 0xC4, 0xE2, 0x65, 0xB8, 0xCD, 0xC4, 0xE2, 0x6D,
            0x9C, 0xCC, 0xC4, 0xC2, 0x55, 0xAC, 0xD9, 0xC4, 0xE2, 0x65, 0xBC, 0xCD, 0xC4, 0xE2, 0x6D, 0x98, 0x8C, 0x91,
            0x10, 0x27, 0, 0, 0xC4, 0x82, 0x55, 0xA8, 0x9C, 0xD8, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0x65, 0xB8, 0x8C, 0x9C,
            0x10, 0x27, 0, 0, 0xC4, 0xE2, 0x6D, 0x9C, 0x8C, 0x91, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0x55, 0xAC, 0x9C, 0xD8,
            0x10, 0x27, 0, 0, 0xC4, 0x82, 0x65, 0xBC, 0x8C, 0x9C, 0x10, 0x27, 0, 0, 0xC4, 0xE2, 0xED, 0x98, 0xCC, 0xC4,
            0xC2, 0xD5, 0xA8, 0xD9, 0xC4, 0xE2, 0xE5, 0xB8, 0xCD, 0xC4, 0xE2, 0xED, 0x9C, 0xCC, 0xC4, 0xC2, 0xD5, 0xAC,
            0xD9, 0xC4, 0xE2, 0xE5, 0xBC, 0xCD, 0xC4, 0xE2, 0xED, 0x98, 0x8C, 0x91, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0xD5,
            0xA8, 0x9C, 0xD8, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0xE5, 0xB8, 0x8C, 0x9C, 0x10, 0x27, 0, 0, 0xC4, 0xE2, 0xED,
            0x9C, 0x8C, 0x91, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0xD5, 0xAC, 0x9C, 0xD8, 0x10, 0x27, 0, 0, 0xC4, 0x82, 0xE5,
            0xBC, 0x8C, 0x9C, 0x10, 0x27, 0, 0,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64FMA256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2893)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2893), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2893), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64FMA256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64FMA256bitTest>::new_assembler_x64_test_assembler_x64_fma256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64FMA256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMA256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64FMA256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64FMA256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMA256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ShiftImm128bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vpsrlw_u8(XMM8, XMM2, 4);
        masm.vpsrld_u8(XMM11, XMM2, 4);
        masm.vpsrlq_u8(XMM1, XMM2, 4);
        masm.vpsraw_u8(XMM10, XMM8, 4);
        masm.vpsrad_u8(XMM6, XMM7, 4);
        masm.vpsllw_u8(XMM1, XMM4, 4);
        masm.vpslld_u8(XMM3, XMM2, 4);
        masm.vpsllq_u8(XMM6, XMM9, 4);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpsrlw xmm8,xmm2,0x4
        // vpsrld xmm11,xmm2,0x4
        // vpsrlq xmm1,xmm2,0x4
        // vpsraw xmm10,xmm8,0x4
        // vpsrad xmm6,xmm7,0x4
        // vpsllw xmm1,xmm4,0x4
        // vpslld xmm3,xmm2,0x4
        // vpsllq xmm6,xmm9,0x4
        let mut expected: [u8; 42] = [
            0xC5, 0xB9, 0x71, 0xD2, 4, 0xC5, 0xA1, 0x72, 0xD2, 4, 0xC5, 0xF1, 0x73, 0xD2, 4, 0xC4, 0xC1, 0x29, 0x71,
            0xE0, 4, 0xC5, 0xC9, 0x72, 0xE7, 4, 0xC5, 0xF1, 0x71, 0xF4, 4, 0xC5, 0xE1, 0x72, 0xF2, 4, 0xC4, 0xC1, 0x49,
            0x73, 0xF1, 4,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_shift_imm128bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ShiftImm128bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2990)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2990), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 2990), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ShiftImm128bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ShiftImm128bitTest>::new_assembler_x64_test_assembler_x64_shift_imm128bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm128bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm128bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ShiftImm128bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ShiftImm128bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64ShiftImm256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vpsrlw_ymm_register_u8(YMM0, YMM2, 4);
        masm.vpsrld_ymm_register_u8(YMM11, YMM2, 4);
        masm.vpsrlq_ymm_register_u8(YMM1, YMM2, 4);
        masm.vpsraw_ymm_register_u8(YMM10, YMM8, 4);
        masm.vpsrad_ymm_register_u8(YMM6, YMM7, 4);
        masm.vpsllw_ymm_register_u8(YMM1, YMM4, 4);
        masm.vpslld_ymm_register_u8(YMM3, YMM2, 4);
        masm.vpsllq_ymm_register_u8(YMM6, YMM9, 4);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpsrlw ymm0,ymm2,0x4
        // vpsrld ymm11,ymm2,0x4
        // vpsrlq ymm1,ymm2,0x4
        // vpsraw ymm10,ymm8,0x4
        // vpsrad ymm6,ymm7,0x4
        // vpsllw ymm1,ymm4,0x4
        // vpslld ymm3,ymm2,0x4
        // vpsllq ymm6,ymm9,0x4
        let mut expected: [u8; 42] = [
            0xC5, 0xFD, 0x71, 0xD2, 4, 0xC5, 0xA5, 0x72, 0xD2, 4, 0xC5, 0xF5, 0x73, 0xD2, 4, 0xC4, 0xC1, 0x2D, 0x71,
            0xE0, 4, 0xC5, 0xCD, 0x72, 0xE7, 4, 0xC5, 0xF5, 0x71, 0xF4, 4, 0xC5, 0xE5, 0x72, 0xF2, 4, 0xC4, 0xC1, 0x4D,
            0x73, 0xF1, 4,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_shift_imm256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64ShiftImm256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3035)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3035), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3035), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64ShiftImm256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64ShiftImm256bitTest>::new_assembler_x64_test_assembler_x64_shift_imm256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64ShiftImm256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64ShiftImm256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64ShiftImm256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BinOp256bitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64BinOp256bitTest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64BinOp256bitTest {
    pub unsafe fn test_body(&self) {
        {
            if !CpuFeatures::is_supported(CpuFeature::AVX) {
                return;
            }
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            let isolate = TestWithIsolate::i_isolate(self);
            rt::object!(
                masm = Assembler::construct(
                    Ptr::to(&mut AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                        is_wasm: false
                    }),
                    buffer.create_view()
                )
            );
            //  add
            masm.vaddps_ymm_register(YMM0, YMM1, YMM2);
            masm.vaddpd_ymm_register(YMM3, YMM4, YMM5);
            // sub
            masm.vsubps_ymm_register(YMM0, YMM1, YMM2);
            masm.vsubpd_ymm_register(YMM3, YMM4, YMM5);
            // mul
            masm.vmulps_ymm_register(YMM0, YMM1, YMM2);
            masm.vmulpd_ymm_register(YMM3, YMM4, YMM5);
            // div
            masm.vdivps_ymm_register(YMM0, YMM1, YMM2);
            masm.vdivpd_ymm_register(YMM3, YMM4, YMM5);
            let mut desc = CodeDesc::new();
            masm.get_code_isolate(isolate, desc.p());
            // vaddps ymm0,ymm1,ymm2
            // vaddpd ymm3,ymm4,ymm5
            // vsubps ymm0,ymm1,ymm2
            // vsubpd ymm3,ymm4,ymm5
            // vmulps ymm0,ymm1,ymm2
            // vmulpd ymm3,ymm4,ymm5
            // vdivps ymm0,ymm1,ymm2
            // vdivpd ymm3,ymm4,ymm5
            let mut expected: [u8; 32] = [
                0xc5, 0xf4, 0x58, 0xc2, 0xc5, 0xdd, 0x58, 0xdd, 0xc5, 0xf4, 0x5c, 0xc2, 0xc5, 0xdd, 0x5c, 0xdd, 0xc5,
                0xf4, 0x59, 0xc2, 0xc5, 0xdd, 0x59, 0xdd, 0xc5, 0xf4, 0x5e, 0xc2, 0xc5, 0xdd, 0x5e, 0xdd,
            ];
            check_eq!(
                0,
                rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
                c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
            );
        }
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        //  add
        masm.vpaddb_ymm_register(YMM6, YMM7, YMM8);
        masm.vpaddw_ymm_register(YMM9, YMM10, YMM11);
        masm.vpaddd_ymm_register(YMM12, YMM13, YMM14);
        masm.vpaddq_ymm_register(YMM15, YMM1, YMM2);
        // sub

        masm.vpsubb_ymm_register(YMM6, YMM7, YMM8);
        masm.vpsubw_ymm_register(YMM9, YMM10, YMM11);
        masm.vpsubd_ymm_register(YMM12, YMM13, YMM14);
        masm.vpsubq_ymm_register(YMM15, YMM1, YMM2);
        // mul, exclude I64x4

        masm.vpmullw_ymm_register(YMM6, YMM7, YMM8);
        masm.vpmulld_ymm_register(YMM15, YMM1, YMM2);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpaddb ymm6,ymm7,ymm8
        // vpaddw ymm9,ymm10,ymm11
        // vpaddd ymm12,ymm13,ymm14
        // vpaddq ymm15,ymm1,ymm2
        // vpsubb ymm6,ymm7,ymm8
        // vpsubw ymm9,ymm10,ymm11
        // vpsubd ymm12,ymm13,ymm14
        // vpsubq ymm15,ymm1,ymm2
        // vpmullw ymm6,ymm7,ymm8
        // vpmulld ymm15,ymm1,ymm2
        let mut expected: [u8; 48] = [
            0xc4, 0xc1, 0x45, 0xfc, 0xf0, 0xc4, 0x41, 0x2d, 0xfd, 0xcb, 0xc4, 0x41, 0x15, 0xfe, 0xe6, 0xc5, 0x75, 0xd4,
            0xfa, 0xc4, 0xc1, 0x45, 0xf8, 0xf0, 0xc4, 0x41, 0x2d, 0xf9, 0xcb, 0xc4, 0x41, 0x15, 0xfa, 0xe6, 0xc5, 0x75,
            0xfb, 0xfa, 0xc4, 0xc1, 0x45, 0xd5, 0xf0, 0xc4, 0x62, 0x75, 0x40, 0xfa,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bin_op256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64BinOp256bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3080)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3080), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3080), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64BinOp256bitTest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64BinOp256bitTest>::new_assembler_x64_test_assembler_x64_bin_op256bit_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64BinOp256bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BinOp256bitTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64BinOp256bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64BinOp256bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64BinOp256bitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestF16CTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestF16CTest, base: InternalTestWithIsolate);

impl AssemblerX64TestF16CTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vcvtph2ps_ymm_register(YMM0, XMM1);
        masm.vcvtph2ps(XMM2, XMM3);
        masm.vcvtps2ph(XMM4, YMM5, 0);
        masm.vcvtps2ph_xmm_register(XMM6, XMM7, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vcvtph2ps ymm0,xmm1,
        // vcvtph2ps xymm2,xmm3,
        // vcvtps2ph xmm4,ymm5,0x0
        // vcvtps2ph xmm6,xmm7,0x0
        let mut expected: [u8; 22] = [
            0xc4, 0xe2, 0x7d, 0x13, 0xc1, 0xc4, 0xe2, 0x79, 0x13, 0xd3, 0xc4, 0xe3, 0x7d, 0x1d, 0xec, 0, 0xc4, 0xe3,
            0x79, 0x1d, 0xfe, 0,
        ];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_F16_C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_f16_c_test_test_info() {
    *ASSEMBLER_X64_TEST_F16_C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"F16C".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    3191,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(),
                3191,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(),
                3191,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestF16CTest>(TestFactoryImpl::<
                    AssemblerX64TestF16CTest,
                >::new_assembler_x64_test_f16_c_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AssemblerX64TestF16CTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ASSEMBLER_X64_TEST_F16_C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestF16CTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestF16CTest),
    pub delete: unsafe fn(*mut AssemblerX64TestF16CTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestF16CTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestF16CTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestF16CTest),
    pub setup: unsafe fn(*mut AssemblerX64TestF16CTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_F16_C_TEST_VTABLE: rt::Const<(rt::VTable<AssemblerX64TestF16CTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AssemblerX64TestF16CTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNITest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64AVXVNNITest, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64AVXVNNITest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vpdpbusd(XMM1, XMM2, XMM3);
        masm.vpdpbusd_ymm_register(YMM8, YMM11, YMM9);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpdpbusd xmm1, xmm2, xmm3
        // vpdpbusd ymm8, ymm11, ymm9
        let mut expected: [u8; 10] = [0xc4, 0xe2, 0x69, 0x50, 0xcb, 0xc4, 0x42, 0x25, 0x50, 0xc1];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avxvnni_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64AVXVNNI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3218)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3218), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64AVXVNNITest>(TestFactoryImpl::<AssemblerX64TestAssemblerX64AVXVNNITest>::new_assembler_x64_test_assembler_x64_avxvnni_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64AVXVNNITest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNITestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64AVXVNNITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXVNNITestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestAssemblerX64AVXVNNIINT8Test, base: InternalTestWithIsolate);

impl AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            return;
        }
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        let isolate = TestWithIsolate::i_isolate(self);
        rt::object!(
            masm = Assembler::construct(
                Ptr::to(&mut AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_value(),
                    is_wasm: false
                }),
                buffer.create_view()
            )
        );
        masm.vpdpbssd(XMM12, XMM13, XMM14);
        masm.vpdpbssd_ymm_register(YMM12, YMM13, YMM14);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        // vpdpbssd xmm12, xmm13, xmm14
        // vpdpbssd ymm12, ymm13, ymm14
        let mut expected: [u8; 10] = [0xc4, 0x42, 0x13, 0x50, 0xe6, 0xc4, 0x42, 0x17, 0x50, 0xe6];
        check_eq!(
            0,
            rt::memcmp(expected.p().cast::<rt::c_void>(), desc.buffer.cast::<rt::c_void>(), rt::len(expected.p())),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avxvnniint8_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AssemblerX64AVXVNNIINT8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3245)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3245), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestAssemblerX64AVXVNNIINT8Test>(TestFactoryImpl::<AssemblerX64TestAssemblerX64AVXVNNIINT8Test>::new_assembler_x64_test_assembler_x64_avxvnniint8_test())).0).release().cast())
    };
}

impl AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNIINT8TestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test),
    pub delete: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test),
    pub set_up: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test),
    pub tear_down: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test),
    pub test_body: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test),
    pub setup: unsafe fn(*mut AssemblerX64TestAssemblerX64AVXVNNIINT8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestAssemblerX64AVXVNNIINT8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXVNNIINT8TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestCpuFeaturesProbeImplTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(AssemblerX64TestCpuFeaturesProbeImplTest, base: InternalTestWithIsolate);

impl AssemblerX64TestCpuFeaturesProbeImplTest {
    pub unsafe fn test_body(&self) {
        // Support for a newer extension implies support for the older extensions.
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::FMA3),
            CpuFeatures::is_supported(CpuFeature::AVX),
            c"CpuFeatures::IsSupported(FMA3) implies CpuFeatures::IsSupported(AVX)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8),
            CpuFeatures::is_supported(CpuFeature::AVX),
            c"CpuFeatures::IsSupported(AVX_VNNI_INT8) implies CpuFeatures::IsSupported(AVX)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::AVX_VNNI),
            CpuFeatures::is_supported(CpuFeature::AVX),
            c"CpuFeatures::IsSupported(AVX_VNNI) implies CpuFeatures::IsSupported(AVX)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::AVX2),
            CpuFeatures::is_supported(CpuFeature::AVX),
            c"CpuFeatures::IsSupported(AVX2) implies CpuFeatures::IsSupported(AVX)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::AVX),
            CpuFeatures::is_supported(CpuFeature::SSE4_2),
            c"CpuFeatures::IsSupported(AVX) implies CpuFeatures::IsSupported(SSE4_2)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::SSE4_2),
            CpuFeatures::is_supported(CpuFeature::SSE4_1),
            c"CpuFeatures::IsSupported(SSE4_2) implies CpuFeatures::IsSupported(SSE4_1)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::SSE4_1),
            CpuFeatures::is_supported(CpuFeature::SSSE3),
            c"CpuFeatures::IsSupported(SSE4_1) implies CpuFeatures::IsSupported(SSSE3)"
        );
        check_implies!(
            CpuFeatures::is_supported(CpuFeature::SSSE3),
            CpuFeatures::is_supported(CpuFeature::SSE3),
            c"CpuFeatures::IsSupported(SSSE3) implies CpuFeatures::IsSupported(SSE3)"
        );
        // Check the reverse, if an older extension is not supported, a newer
        // extension cannot be supported.
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::SSE3),
            !CpuFeatures::is_supported(CpuFeature::SSSE3),
            c"!CpuFeatures::IsSupported(SSE3) implies !CpuFeatures::IsSupported(SSSE3)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::SSSE3),
            !CpuFeatures::is_supported(CpuFeature::SSE4_1),
            c"!CpuFeatures::IsSupported(SSSE3) implies !CpuFeatures::IsSupported(SSE4_1)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::SSE4_1),
            !CpuFeatures::is_supported(CpuFeature::SSE4_2),
            c"!CpuFeatures::IsSupported(SSE4_1) implies !CpuFeatures::IsSupported(SSE4_2)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::SSE4_2),
            !CpuFeatures::is_supported(CpuFeature::AVX),
            c"!CpuFeatures::IsSupported(SSE4_2) implies !CpuFeatures::IsSupported(AVX)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::AVX),
            !CpuFeatures::is_supported(CpuFeature::AVX2),
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX2)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::AVX),
            !CpuFeatures::is_supported(CpuFeature::AVX_VNNI),
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX_VNNI)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::AVX),
            !CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8),
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX_VNNI_INT8)"
        );
        check_implies!(
            !CpuFeatures::is_supported(CpuFeature::AVX),
            !CpuFeatures::is_supported(CpuFeature::FMA3),
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(FMA3)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_cpu_features_probe_impl_test_test_info() {
    *ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"CpuFeatures_ProbeImpl".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3929)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3929), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/assembler-x64-unittest.cc".p(), 3929), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAssemblerX64TestCpuFeaturesProbeImplTest>(TestFactoryImpl::<AssemblerX64TestCpuFeaturesProbeImplTest>::new_assembler_x64_test_cpu_features_probe_impl_test())).0).release().cast())
    };
}

impl AssemblerX64TestCpuFeaturesProbeImplTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestCpuFeaturesProbeImplTestVtable {
    pub destroy: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest),
    pub delete: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest),
    pub set_up: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest),
    pub tear_down: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest),
    pub test_body: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest),
    pub setup: unsafe fn(*mut AssemblerX64TestCpuFeaturesProbeImplTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64TestCpuFeaturesProbeImplTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AssemblerX64TestCpuFeaturesProbeImplTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
