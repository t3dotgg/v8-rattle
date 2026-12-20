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

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_primitive::{Integer, Number};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrAssemblerBuffer, UniquePtrAssemblerX64TestAssemblerMultiByteNopTest,
    UniquePtrAssemblerX64TestAssemblerX64AVX2Op256bitTest, UniquePtrAssemblerX64TestAssemblerX64AVXSdTest,
    UniquePtrAssemblerX64TestAssemblerX64AVXSsTest, UniquePtrAssemblerX64TestAssemblerX64AVXVNNIINT8Test,
    UniquePtrAssemblerX64TestAssemblerX64AVXVNNITest, UniquePtrAssemblerX64TestAssemblerX64ArithmeticOperationsTest,
    UniquePtrAssemblerX64TestAssemblerX64BMI1Test, UniquePtrAssemblerX64TestAssemblerX64BMI2Test,
    UniquePtrAssemblerX64TestAssemblerX64BinOp256bitTest, UniquePtrAssemblerX64TestAssemblerX64CmpOperations256bitTest,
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
    UniquePtrAssemblerX64TestStackAlignmentForSSE2Test, UniquePtrTestingAssemblerBuffer, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_3, check_implies, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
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
    XMM12, XMM13, XMM14, XMM15, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMMRegister, YMM0, YMM1, YMM10, YMM11,
    YMM12, YMM13, YMM14, YMM15, YMM2, YMM3, YMM4, YMM5, YMM6, YMM7, YMM8, YMM9,
};
use crate::src::common::globals::{DOUBLE_SIZE, SIMD128_SIZE};
use crate::src::execution::isolate;
use crate::src::execution::simulator::{
    GeneratedCodeF32F32, GeneratedCodeF32I32, GeneratedCodeF32I32F32, GeneratedCodeF64I32, GeneratedCodeIsizeIsizeI32,
    GeneratedCodeUsize, GeneratedCodeUsizePtrUsize, GeneratedCode_3, GeneratedCode_4,
};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::utils::allocation::JitPermission;
use crate::src::utils::utils::print_f;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::unittests::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_u16_u32, cmp_eq_impl_usize};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub const ARG1: Register = RDI;

pub const ARG2: Register = RSI;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ReturnOperationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ReturnOperationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        Assembler::movq::<Register, Register>(masm, RAX, ARG2);
        Assembler::nop(masm);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(2, result, c"2 == result");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ReturnOperationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ReturnOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                77,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ReturnOperationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ReturnOperationTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ReturnOperationTest>::new_assembler_x64_test_assembler_x64_return_operation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ReturnOperationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_RETURN_OPERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ReturnOperationTestVtable {
        destroy: AssemblerX64TestAssemblerX64ReturnOperationTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ReturnOperationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ReturnOperationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64StackOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64StackOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        // We compile without stack frame pointers, so the gdb debugger shows
        // incorrect stack frames when debugging this function (which has them).
        Assembler::pushq(masm, RBP);
        Assembler::movq::<Register, Register>(masm, RBP, RSP);
        Assembler::pushq(masm, ARG2); // Value at (rbp - 8)
        Assembler::pushq(masm, ARG2); // Value at (rbp - 16)
        Assembler::pushq(masm, ARG1); // Value at (rbp - 24)
        Assembler::popq(masm, RAX);
        Assembler::popq(masm, RAX);
        Assembler::popq(masm, RAX);
        Assembler::popq(masm, RBP);
        Assembler::nop(masm);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(2, result, c"2 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_stack_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64StackOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64StackOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                95,
            ),
            UniquePtrAssemblerX64TestAssemblerX64StackOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64StackOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64StackOperationsTest>::new_assembler_x64_test_assembler_x64_stack_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64StackOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_STACK_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64StackOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64StackOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64StackOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64StackOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that adds arguments returning the sum.
        Assembler::movq::<Register, Register>(masm, RAX, ARG2);
        Assembler::addq::<Register, Register>(masm, RAX, ARG1);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(5, result, c"5 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_arithmetic_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ArithmeticOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ArithmeticOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    123,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                123,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ArithmeticOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ArithmeticOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ArithmeticOperationsTest>::new_assembler_x64_test_assembler_x64_arithmetic_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ArithmeticOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_ARITHMETIC_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ArithmeticOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64ArithmeticOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ArithmeticOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ArithmeticOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpbOperationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64CmpbOperationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a function that compare argument byte returing 1 if equal else 0.
        // On Windows, it compares rcx with rdx which does not require REX prefix;
        // on Linux, it compares rdi with rsi which requires REX prefix.

        let mut done = Label::new();
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::cmpb_register(masm, ARG1, ARG2);
        Assembler::j(masm, Condition::equal, &raw mut done, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let mut result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 0x1002, 0x2002);
        check_eq!(1, result, c"1 == result");
        result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 0x1002, 0x2003);
        check_eq!(0, result, c"0 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_cmpb_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64CmpbOperationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64CmpbOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrAssemblerX64TestAssemblerX64CmpbOperationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64CmpbOperationTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64CmpbOperationTest>::new_assembler_x64_test_assembler_x64_cmpb_operation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64CmpbOperationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMPB_OPERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64CmpbOperationTestVtable {
        destroy: AssemblerX64TestAssemblerX64CmpbOperationTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64CmpbOperationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64CmpbOperationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ImulOperationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ImulOperationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that multiplies arguments returning the high
        // word.
        Assembler::movq::<Register, Register>(masm, RAX, ARG2);
        Assembler::imulq_register(masm, ARG1);
        Assembler::movq::<Register, Register>(masm, RAX, RDX);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let mut result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(0, result, c"0 == result");
        result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 0x100000000, 0x100000000);
        check_eq!(1, result, c"1 == result");
        result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, -0x100000000, 0x100000000);
        check_eq!(-1, result, c"-1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_imul_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ImulOperationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ImulOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ImulOperationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ImulOperationTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ImulOperationTest>::new_assembler_x64_test_assembler_x64_imul_operation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ImulOperationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_IMUL_OPERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ImulOperationTestVtable {
        destroy: AssemblerX64TestAssemblerX64ImulOperationTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ImulOperationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ImulOperationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64testbwqOperationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64testbwqOperationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::pushq(masm, RBX);
        Assembler::pushq(masm, RDI);
        Assembler::pushq(masm, RSI);
        Assembler::pushq(masm, R12);
        Assembler::pushq(masm, R13);
        Assembler::pushq(masm, R14);
        Assembler::pushq(masm, R15);
        // Assemble a simple function that tests testb and testw
        let mut bad = Label::new();
        let mut done = Label::new();
        // Test immediate testb and testw
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(4));
        Assembler::movq::<Register, Immediate>(masm, RCX, Immediate::new(8));
        Assembler::movq::<Register, Immediate>(masm, RDX, Immediate::new(16));
        Assembler::movq::<Register, Immediate>(masm, RSI, Immediate::new(32));
        Assembler::movq::<Register, Immediate>(masm, RDI, Immediate::new(64));
        Assembler::movq::<Register, Immediate>(masm, R10, Immediate::new(128));
        Assembler::movq::<Register, Immediate>(masm, R11, Immediate::new(0));
        Assembler::movq::<Register, Immediate>(masm, R12, Immediate::new(0));
        Assembler::movq::<Register, Immediate>(masm, R13, Immediate::new(0));
        Assembler::testb_immediate(masm, RAX, Immediate::new(2));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, RBX, Immediate::new(4));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, RCX, Immediate::new(8));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, RDX, Immediate::new(16));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, RSI, Immediate::new(32));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, RDI, Immediate::new(64));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_immediate(masm, R10, Immediate::new(128));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RAX, Immediate::new(2));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RBX, Immediate::new(4));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RCX, Immediate::new(8));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RDX, Immediate::new(16));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RSI, Immediate::new(32));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, RDI, Immediate::new(64));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_immediate(masm, R10, Immediate::new(128));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        // Test reg, reg testb and testw
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(2));
        Assembler::testb_register(masm, RAX, RBX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(4));
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(4));
        Assembler::testb_register(masm, RBX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(8));
        Assembler::testb_register(masm, RCX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(16));
        Assembler::testb_register(masm, RDX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(32));
        Assembler::testb_register(masm, RSI, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(64));
        Assembler::testb_register(masm, RDI, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(128));
        Assembler::testb_register(masm, R10, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(2));
        Assembler::testw_register(masm, RAX, RBX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(4));
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(4));
        Assembler::testw_register(masm, RBX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(8));
        Assembler::testw_register(masm, RCX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(16));
        Assembler::testw_register(masm, RDX, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(32));
        Assembler::testw_register(masm, RSI, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(64));
        Assembler::testw_register(masm, RDI, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(128));
        Assembler::testw_register(masm, R10, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        // Test diffrrent extended register coding combinations.
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(5));
        Assembler::movq::<Register, Immediate>(masm, R11, Immediate::new(5));
        Assembler::testb_register(masm, R11, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_register(masm, RAX, R11);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_register(masm, R11, RAX);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_register(masm, RAX, R11);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, R11, Immediate::new(3));
        Assembler::movq::<Register, Immediate>(masm, R12, Immediate::new(3));
        Assembler::movq::<Register, Immediate>(masm, RDI, Immediate::new(3));
        Assembler::testb_register(masm, R12, RDI);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_register(masm, RDI, R12);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_register(masm, R12, R11);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testb_register(masm, R11, R12);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_register(masm, R12, R11);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        Assembler::testw_register(masm, R11, R12);
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        // Test sign-extended imediate tests
        Assembler::movq::<Register, Immediate>(masm, R11, Immediate::new(2));
        Assembler::shlq_register(masm, R11, Immediate::new(32));
        Assembler::testq_register::<Immediate>(masm, R11, Immediate::new(-1));
        Assembler::j(masm, Condition::zero, &raw mut bad, LabelDistance::Far);
        // All tests passed
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::jmp(masm, &raw mut done, LabelDistance::Far);
        Assembler::bind(masm, &raw mut bad);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::popq(masm, R15);
        Assembler::popq(masm, R14);
        Assembler::popq(masm, R13);
        Assembler::popq(masm, R12);
        Assembler::popq(masm, RSI);
        Assembler::popq(masm, RDI);
        Assembler::popq(masm, RBX);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 0, 0);
        check_eq!(1, result, c"1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64testbwq_operation_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64testbwqOperationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64testbwqOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrAssemblerX64TestAssemblerX64testbwqOperationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64testbwqOperationTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64testbwqOperationTest>::new_assembler_x64_test_assembler_x64testbwq_operation_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64testbwqOperationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64TESTBWQ_OPERATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64testbwqOperationTestVtable {
        destroy: AssemblerX64TestAssemblerX64testbwqOperationTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64testbwqOperationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64testbwqOperationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XchglOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64XchglOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq::<Register, Operand>(masm, RAX, {
            rt::local!(v = Operand::construct(ARG1, 0));
            *v
        });
        Assembler::movq::<Register, Operand>(masm, R11, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        Assembler::xchgl_register(masm, RAX, R11);
        Assembler::movq::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        Assembler::movq::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(ARG2, 0));
                *v
            },
            R11,
        );
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCodeUsizePtrUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        GeneratedCodeUsizePtrUsize::call(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = cmp_eq_impl_i32_usize(0x0000_0000_4000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x0000'0000'4000'0000 == left");
        let _cmp = cmp_eq_impl_i32_usize(0x0000_0000_2000_0000, right);
        rt::check!(_cmp, v8_fatal, c"0x0000'0000'2000'0000 == right");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_xchgl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64XchglOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64XchglOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrAssemblerX64TestAssemblerX64XchglOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64XchglOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64XchglOperationsTest>::new_assembler_x64_test_assembler_x64_xchgl_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64XchglOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_XCHGL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64XchglOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64XchglOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64XchglOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64XchglOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64OrlOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64OrlOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq::<Register, Operand>(masm, RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        Assembler::orl_operand(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCodeUsizePtrUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        GeneratedCodeUsizePtrUsize::call(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = cmp_eq_impl_usize(0x1000_0000_6000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'6000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_orl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64OrlOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64OrlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    380,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                380,
            ),
            UniquePtrAssemblerX64TestAssemblerX64OrlOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64OrlOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64OrlOperationsTest>::new_assembler_x64_test_assembler_x64_orl_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64OrlOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_ORL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64OrlOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64OrlOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64OrlOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64OrlOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64RollOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64RollOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq::<Register, Register>(masm, RAX, ARG1);
        Assembler::roll_register(masm, RAX, Immediate::new(1));
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let src: usize = 0x1000_0000_C000_0000;
        let mut f = GeneratedCodeUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeUsize::call(&raw mut f, src);
        let _cmp = logging::cmp_eq_impl_usize(0x0000_0000_8000_0001, result);
        rt::check!(_cmp, v8_fatal, c"0x0000'0000'8000'0001 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_roll_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64RollOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64RollOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrAssemblerX64TestAssemblerX64RollOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64RollOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64RollOperationsTest>::new_assembler_x64_test_assembler_x64_roll_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64RollOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_ROLL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64RollOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64RollOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64RollOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64RollOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SublOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64SublOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq::<Register, Operand>(masm, RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        Assembler::subl_operand(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCodeUsizePtrUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        GeneratedCodeUsizePtrUsize::call(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = cmp_eq_impl_usize(0x1000_0000_E000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'E000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_subl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64SublOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64SublOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                418,
            ),
            UniquePtrAssemblerX64TestAssemblerX64SublOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64SublOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64SublOperationsTest>::new_assembler_x64_test_assembler_x64_subl_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64SublOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SUBL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64SublOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64SublOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64SublOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64SublOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestlOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64TestlOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::movq::<Register, Operand>(masm, R11, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        Assembler::testl_2::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            R11,
        );
        Assembler::j(masm, Condition::zero, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_0000_0000;
        let mut f = GeneratedCodeUsizePtrUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeUsizePtrUsize::call(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = logging::cmp_eq_impl_usize(1, result);
        rt::check!(_cmp, v8_fatal, c"1u == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_testl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64TestlOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64TestlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    438,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                438,
            ),
            UniquePtrAssemblerX64TestAssemblerX64TestlOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64TestlOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64TestlOperationsTest>::new_assembler_x64_test_assembler_x64_testl_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64TestlOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64TestlOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64TestlOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64TestlOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64TestlOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64TestwOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64TestwOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::testw_operand(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            Immediate::new(0xF0F0),
        );
        Assembler::j(masm, Condition::not_zero, &raw mut done, LabelDistance::Near);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut operand: u16 = 0x8000;
        let mut f = <GeneratedCode_4<u16, *mut u16>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_4<u16, *mut u16>>::call(&raw mut f, &raw mut operand);
        let _cmp = cmp_eq_impl_u16_u32(1, result);
        rt::check!(_cmp, v8_fatal, c"1u == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_testw_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64TestwOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64TestwOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    463,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                463,
            ),
            UniquePtrAssemblerX64TestAssemblerX64TestwOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64TestwOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64TestwOperationsTest>::new_assembler_x64_test_assembler_x64_testw_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64TestwOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_TESTW_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64TestwOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64TestwOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64TestwOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64TestwOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64XorlOperationsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64XorlOperationsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq::<Register, Operand>(masm, RAX, {
            rt::local!(v = Operand::construct(ARG2, 0));
            *v
        });
        Assembler::xorl_operand(
            masm,
            {
                rt::local!(v = Operand::construct(ARG1, 0));
                *v
            },
            RAX,
        );
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_6000_0000;
        let mut f = GeneratedCodeUsizePtrUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        GeneratedCodeUsizePtrUsize::call(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = cmp_eq_impl_usize(0x1000_0000_4000_0000, left);
        rt::check!(_cmp, v8_fatal, c"0x1000'0000'4000'0000 == left");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_xorl_operations_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64XorlOperationsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64XorlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrAssemblerX64TestAssemblerX64XorlOperationsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64XorlOperationsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64XorlOperationsTest>::new_assembler_x64_test_assembler_x64_xorl_operations_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64XorlOperationsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_XORL_OPERATIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64XorlOperationsTestVtable {
        destroy: AssemblerX64TestAssemblerX64XorlOperationsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64XorlOperationsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64XorlOperationsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64MemoryOperandsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64MemoryOperandsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that copies argument 2 and returns it.
        Assembler::pushq(masm, RBP);
        Assembler::movq::<Register, Register>(masm, RBP, RSP);
        Assembler::pushq(masm, ARG2); // Value at (rbp - 8)
        Assembler::pushq(masm, ARG2); // Value at (rbp - 16)
        Assembler::pushq(masm, ARG1); // Value at (rbp - 24)
        let stack_element_size: i32 = 8;
        Assembler::movq::<Register, Operand>(masm, RAX, {
            rt::local!(v = Operand::construct(RBP, -3 * stack_element_size));
            *v
        });
        Assembler::popq(masm, ARG2);
        Assembler::popq(masm, ARG2);
        Assembler::popq(masm, ARG2);
        Assembler::popq(masm, RBP);
        Assembler::nop(masm);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(3, result, c"3 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_memory_operands_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64MemoryOperandsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64MemoryOperands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    508,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                508,
            ),
            UniquePtrAssemblerX64TestAssemblerX64MemoryOperandsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64MemoryOperandsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64MemoryOperandsTest>::new_assembler_x64_test_assembler_x64_memory_operands_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64MemoryOperandsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_MEMORY_OPERANDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64MemoryOperandsTestVtable {
        destroy: AssemblerX64TestAssemblerX64MemoryOperandsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64MemoryOperandsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64MemoryOperandsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ControlFlowTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ControlFlowTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble a simple function that copies argument 1 and returns it.
        Assembler::pushq(masm, RBP);
        Assembler::movq::<Register, Register>(masm, RBP, RSP);
        Assembler::movq::<Register, Register>(masm, RAX, ARG1);
        let mut target = Label::new();
        Assembler::jmp(masm, &raw mut target, LabelDistance::Far);
        Assembler::movq::<Register, Register>(masm, RAX, ARG2);
        Assembler::bind(masm, &raw mut target);
        Assembler::popq(masm, RBP);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeIsizeIsizeI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeIsizeIsizeI32::call(&raw mut f, 3, 2);
        check_eq!(3, result, c"3 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_control_flow_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ControlFlowTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ControlFlow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    538,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                538,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ControlFlowTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ControlFlowTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ControlFlowTest>::new_assembler_x64_test_assembler_x64_control_flow_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ControlFlowTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_CONTROL_FLOW_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ControlFlowTestVtable {
        destroy: AssemblerX64TestAssemblerX64ControlFlowTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ControlFlowTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ControlFlowTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LoopImmediatesTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64LoopImmediatesTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // Assemble two loops using rax as counter, and verify the ending counts.
        let mut fail = Label::new();
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(-3));
        let mut loop1_test = Label::new();
        let mut loop1_body = Label::new();
        Assembler::jmp(masm, &raw mut loop1_test, LabelDistance::Far);
        Assembler::bind(masm, &raw mut loop1_body);
        Assembler::addq::<Register, Immediate>(masm, RAX, Immediate::new(7));
        Assembler::bind(masm, &raw mut loop1_test);
        Assembler::cmpq::<Register, Immediate>(masm, RAX, Immediate::new(20));
        Assembler::j(masm, Condition::less_equal, &raw mut loop1_body, LabelDistance::Far);
        // Did the loop terminate with the expected value?
        Assembler::cmpq::<Register, Immediate>(masm, RAX, Immediate::new(25));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        let mut loop2_test = Label::new();
        let mut loop2_body = Label::new();
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0x11FEED00));
        Assembler::jmp(masm, &raw mut loop2_test, LabelDistance::Far);
        Assembler::bind(masm, &raw mut loop2_body);
        Assembler::addq::<Register, Immediate>(masm, RAX, Immediate::new(-0x1100));
        Assembler::bind(masm, &raw mut loop2_test);
        Assembler::cmpq::<Register, Immediate>(masm, RAX, Immediate::new(0x11FE8000));
        Assembler::j(masm, Condition::greater, &raw mut loop2_body, LabelDistance::Far);
        // Did the loop terminate with the expected value?
        Assembler::cmpq::<Register, Immediate>(masm, RAX, Immediate::new(0x11FE7600));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::ret(masm, 0);
        Assembler::bind(masm, &raw mut fail);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(1, result, c"1 == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_loop_immediates_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64LoopImmediatesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64LoopImmediates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    563,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                563,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                563,
            ),
            UniquePtrAssemblerX64TestAssemblerX64LoopImmediatesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64LoopImmediatesTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64LoopImmediatesTest>::new_assembler_x64_test_assembler_x64_loop_immediates_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64LoopImmediatesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_LOOP_IMMEDIATES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64LoopImmediatesTestVtable {
        destroy: AssemblerX64TestAssemblerX64LoopImmediatesTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64LoopImmediatesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64LoopImmediatesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestOperandRegisterDependencyTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestOperandRegisterDependencyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut offsets: [i32; 4] = [0, 1, 0xFED, 0xBEEFCAD];
        for i in 0..4i32 {
            let offset = *(&raw mut offsets as *mut i32).offset(i as isize);
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RAX, offset);
                    !Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"Operand(rax, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RAX, offset);
                    !!Operand::address_uses_register(t, R8)
                },
                v8_fatal,
                c"!Operand(rax, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RAX, offset);
                    !!Operand::address_uses_register(t, RCX)
                },
                v8_fatal,
                c"!Operand(rax, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RAX, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"Operand(rax, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R8)
                },
                v8_fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RCX)
                },
                v8_fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RCX)
                },
                v8_fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R8)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R9)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r9)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RDX)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rdx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RAX, RCX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RSP)
                },
                v8_fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RSP, offset);
                    !Operand::address_uses_register(t, RSP)
                },
                v8_fatal,
                c"Operand(rsp, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RSP, offset);
                    !!Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RSP, offset);
                    !!Operand::address_uses_register(t, R15)
                },
                v8_fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RBP, offset);
                    !Operand::address_uses_register(t, RBP)
                },
                v8_fatal,
                c"Operand(rbp, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RBP, offset);
                    !!Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct(t, RBP, offset);
                    !!Operand::address_uses_register(t, R13)
                },
                v8_fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RBP)
                },
                v8_fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RCX)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R13)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R8)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RBP, RAX, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RSP)
                },
                v8_fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RSP, RBP, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RSP)
                },
                v8_fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RSP, RBP, ScaleFactor::times_1, offset);
                    !Operand::address_uses_register(t, RBP)
                },
                v8_fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RSP, RBP, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, RAX)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RSP, RBP, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R15)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t, Operand);
                    Operand::construct_with_index(t, RSP, RBP, ScaleFactor::times_1, offset);
                    !!Operand::address_uses_register(t, R13)
                },
                v8_fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r13)"
            );
        }
    }
}

pub static ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_operand_register_dependency_test_test_info() {
    *ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestOperandRegisterDependencyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OperandRegisterDependency".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    610,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                610,
            ),
            UniquePtrAssemblerX64TestOperandRegisterDependencyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestOperandRegisterDependencyTest>>(TestFactoryImplVtable::<AssemblerX64TestOperandRegisterDependencyTest>::new_assembler_x64_test_operand_register_dependency_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestOperandRegisterDependencyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_OPERAND_REGISTER_DEPENDENCY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestOperandRegisterDependencyTestVtable {
        destroy: AssemblerX64TestOperandRegisterDependencyTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestOperandRegisterDependencyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestOperandRegisterDependencyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LabelChainingTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64LabelChainingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Test chaining of label usages within instructions (issue 1644).

        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                UniquePtrAssemblerBuffer::new()
            )
        );
        let mut target = Label::new();
        Assembler::j(masm, Condition::equal, &raw mut target, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut target, LabelDistance::Far);
        Assembler::bind(masm, &raw mut target);
        Assembler::nop(masm);
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_label_chaining_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64LabelChainingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64LabelChaining".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    652,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                652,
            ),
            UniquePtrAssemblerX64TestAssemblerX64LabelChainingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64LabelChainingTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64LabelChainingTest>::new_assembler_x64_test_assembler_x64_label_chaining_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64LabelChainingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_LABEL_CHAINING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64LabelChainingTestVtable {
        destroy: AssemblerX64TestAssemblerX64LabelChainingTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64LabelChainingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64LabelChainingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerMultiByteNopTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerMultiByteNopTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(buffer, [u8; 1024]);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        Assembler::pushq(masm, RBX);
        Assembler::pushq(masm, RCX);
        Assembler::pushq(masm, RDX);
        Assembler::pushq(masm, RDI);
        Assembler::pushq(masm, RSI);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::movq::<Register, Immediate>(masm, RBX, Immediate::new(2));
        Assembler::movq::<Register, Immediate>(masm, RCX, Immediate::new(3));
        Assembler::movq::<Register, Immediate>(masm, RDX, Immediate::new(4));
        Assembler::movq::<Register, Immediate>(masm, RDI, Immediate::new(5));
        Assembler::movq::<Register, Immediate>(masm, RSI, Immediate::new(6));
        for i in 0..16i32 {
            let before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
            Assembler::nop_with_n(masm, i);
            check_eq!(
                AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(before),
                i,
                c"masm.pc_offset() - before == i"
            );
        }
        let mut fail = Label::new();
        Assembler::cmpq::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::cmpq::<Register, Immediate>(masm, RBX, Immediate::new(2));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::cmpq::<Register, Immediate>(masm, RCX, Immediate::new(3));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::cmpq::<Register, Immediate>(masm, RDX, Immediate::new(4));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::cmpq::<Register, Immediate>(masm, RDI, Immediate::new(5));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::cmpq::<Register, Immediate>(masm, RSI, Immediate::new(6));
        Assembler::j(masm, Condition::not_equal, &raw mut fail, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(42));
        Assembler::popq(masm, RSI);
        Assembler::popq(masm, RDI);
        Assembler::popq(masm, RDX);
        Assembler::popq(masm, RCX);
        Assembler::popq(masm, RBX);
        Assembler::ret(masm, 0);
        Assembler::bind(masm, &raw mut fail);
        Assembler::movq::<Register, Immediate>(masm, RAX, Immediate::new(13));
        Assembler::popq(masm, RSI);
        Assembler::popq(masm, RDI);
        Assembler::popq(masm, RDX);
        Assembler::popq(masm, RCX);
        Assembler::popq(masm, RBX);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_3<i32>>::from_code(isolate, code.deref());
        let res = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(42, res, c"42 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_multi_byte_nop_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerMultiByteNopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerMultiByteNop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    664,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                664,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                664,
            ),
            UniquePtrAssemblerX64TestAssemblerMultiByteNopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerMultiByteNopTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerMultiByteNopTest>::new_assembler_x64_test_assembler_multi_byte_nop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerMultiByteNopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_MULTI_BYTE_NOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerMultiByteNopTestVtable {
        destroy: AssemblerX64TestAssemblerMultiByteNopTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerMultiByteNopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerMultiByteNopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn do_sse2(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::get_current_context(isolate);
    rt::local!(buffer, [u8; 1024]);
    check!(
        Value::is_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))),
        c"info[0]->IsArray()"
    );
    let vec = Local::<Array>::cast(FunctionCallbackInfo::<Value>::index(info, 0));
    check_eq_2!(4, Array::length(Local::<Array>::arrow(&raw const vec)), c"4u == vec->Length()");
    let i_isolate = isolate as *mut isolate::Isolate;
    rt::object!(
        masm = Assembler::construct(
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                is_wasm: false
            },
            external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
        )
    );
    // Remove return address from the stack for fix stack frame alignment.
    Assembler::popq(masm, RCX);
    // Store input vector on the stack.
    let mut i: u32 = 0;
    while i < 4 {
        Assembler::movl::<Register, Immediate>(
            masm,
            RAX,
            Immediate::new(Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Array>::arrow(&raw const vec) as *mut Object,
                    context,
                    i,
                ))),
                context,
            ))),
        );
        Assembler::shlq_register(masm, RAX, Immediate::new(0x20));
        i += 1;
        Assembler::orq_register::<Immediate>(
            masm,
            RAX,
            Immediate::new(Maybe::<i32>::from_just_mut(&mut Value::int32_value(
                Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get_u32(
                    Local::<Array>::arrow(&raw const vec) as *mut Object,
                    context,
                    i,
                ))),
                context,
            ))),
        );
        Assembler::pushq(masm, RAX);
        i = i.wrapping_add(1);
    }
    // Read vector into a xmm register.
    Assembler::xorps(masm, XMM0, XMM0);
    Assembler::movdqa_xmm_register(masm, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    // Create mask and store it in the return register.
    Assembler::movmskps(masm, RAX, XMM0);
    // Remove unused data from the stack.
    Assembler::addq::<Register, Immediate>(masm, RSP, Immediate::new((4 * size_of::<i32>()) as i32));
    // Restore return address.
    Assembler::pushq(masm, RCX);
    Assembler::ret(masm, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm, i_isolate, &raw mut desc);
    let code: DirectHandle<Code> = {
        rt::local!(t = CodeBuilder::construct(i_isolate, &raw const desc, CodeKind::FOR_TESTING));
        DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
    };
    let mut f = <GeneratedCode_3<i32>>::from_code(i_isolate, code.deref());
    let res = <GeneratedCode_3<i32>>::call(&raw mut f);
    ReturnValue::<Value>::set_local::<Integer>(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        Integer::make(isolate, res),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestStackAlignmentForSSE2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestStackAlignmentForSSE2Test {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(0, OS::activation_frame_alignment() % 16, c"0 == v8::base::OS::ActivationFrameAlignment() % 16");
        let isolate = WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
            this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        );
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let global_template = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template,
            isolate,
            c"do_sse2".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(do_sse2),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function foo(vec) {  return do_sse2(vec);}".as_ptr(),
        );
        let global_object = Context::global(Local::<Context>::arrow(&raw const context));
        let foo = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&raw const global_object),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"foo".as_ptr(),
            )),
        )));
        let mut vec: [i32; 4] = [-1, 1, 1, 1];
        let v8_vec = Array::make(isolate, 4);
        for i in 0..4u32 {
            Maybe::<bool>::from_just_mut(&mut Object::set_u32(
                Local::<Array>::arrow(&raw const v8_vec) as *mut Object,
                context,
                i,
                Local::<Value>::from_local_number(Number::make_i32(
                    isolate,
                    *(&raw mut vec as *mut i32).offset(i as isize),
                )),
            ));
        }
        let mut args: [Local<Value>; 1] = [Local::<Value>::from_local_array(v8_vec)];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const foo),
            context,
            Local::<Value>::from_local_object(global_object),
            1,
            &raw mut args as *mut Local<Value>,
        ));
        // The mask should be 0b1000.
        check_eq!(
            8,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"8 == result->Int32Value(context).FromJust()"
        );
    }
}

pub static ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_stack_alignment_for_sse2_test_test_info() {
    *ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestStackAlignmentForSSE2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StackAlignmentForSSE2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    783,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                783,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                783,
            ),
            UniquePtrAssemblerX64TestStackAlignmentForSSE2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestStackAlignmentForSSE2Test>>(TestFactoryImplVtable::<AssemblerX64TestStackAlignmentForSSE2Test>::new_assembler_x64_test_stack_alignment_for_sse2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestStackAlignmentForSSE2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_STACK_ALIGNMENT_FOR_SSE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestStackAlignmentForSSE2TestVtable {
        destroy: AssemblerX64TestStackAlignmentForSSE2Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestStackAlignmentForSSE2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestStackAlignmentForSSE2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ExtractpsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ExtractpsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return;
        }
        rt::local!(buffer, [u8; 256]);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        Assembler::extractps_register(masm, RAX, XMM0, 1);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_4<u32, f64>>::from_code(isolate, code.deref());
        let value1: usize = 0x1234_5678_8765_4321;
        check_eq_2!(
            0x12345678,
            <GeneratedCode_4<u32, f64>>::call(&raw mut f, uint64_to_double(value1)),
            c"0x12345678u == f.Call(base::uint64_to_double(value1))"
        );
        let value2: usize = 0x8765_4321_1234_5678;
        check_eq_2!(
            0x87654321,
            <GeneratedCode_4<u32, f64>>::call(&raw mut f, uint64_to_double(value2)),
            c"0x87654321u == f.Call(base::uint64_to_double(value2))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_extractps_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ExtractpsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64Extractps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    822,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                822,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                822,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ExtractpsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ExtractpsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ExtractpsTest>::new_assembler_x64_test_assembler_x64_extractps_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ExtractpsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_EXTRACTPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ExtractpsTestVtable {
        destroy: AssemblerX64TestAssemblerX64ExtractpsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ExtractpsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ExtractpsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSETest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64SSETest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        Assembler::shufps(masm as *mut Assembler, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, XMM1, XMM1, 0); // brocast second argument
        Assembler::movaps(masm as *mut Assembler, XMM2, XMM1);
        Assembler::addps(masm as *mut Assembler, XMM2, XMM0);
        Assembler::mulps(masm as *mut Assembler, XMM2, XMM1);
        Assembler::subps(masm as *mut Assembler, XMM2, XMM0);
        Assembler::divps(masm as *mut Assembler, XMM2, XMM1);
        Assembler::cvttss2si_xmm_register(masm as *mut Assembler, RAX, XMM2);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32I32::from_code(isolate, code.deref());
        check_eq!(2, GeneratedCodeF32I32::call(&raw mut f, 1.0f64 as f32, 2.0f64 as f32), c"2 == f.Call(1.0, 2.0)");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64SSETest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64SSE".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    852,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                852,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                852,
            ),
            UniquePtrAssemblerX64TestAssemblerX64SSETest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64SSETest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64SSETest>::new_assembler_x64_test_assembler_x64_sse_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64SSETest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSETestVtable {
        destroy: AssemblerX64TestAssemblerX64SSETest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64SSETest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64SSETest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSE3Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64SSE3Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE3) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        Assembler::shufps(masm as *mut Assembler, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, XMM1, XMM1, 0); // brocast second argument
        Assembler::haddps(masm as *mut Assembler, XMM1, XMM0);
        Assembler::cvttss2si_xmm_register(masm as *mut Assembler, RAX, XMM1);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32I32::from_code(isolate, code.deref());
        check_eq!(4, GeneratedCodeF32I32::call(&raw mut f, 1.0f64 as f32, 2.0f64 as f32), c"4 == f.Call(1.0, 2.0)");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse3_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64SSE3Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64SSE3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    883,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                883,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                883,
            ),
            UniquePtrAssemblerX64TestAssemblerX64SSE3Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64SSE3Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64SSE3Test>::new_assembler_x64_test_assembler_x64_sse3_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64SSE3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE3_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSE3TestVtable {
        destroy: AssemblerX64TestAssemblerX64SSE3Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64SSE3Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64SSE3Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASdTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64FMASdTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::FMA3) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        // argument in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulsd(masm as *mut Assembler, XMM3, XMM1);
        Assembler::addsd(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        MacroAssembler::allocate_stack_space_i32(masm, DOUBLE_SIZE); // For memory operand
        // vfmadd132sd
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfmadd132sd(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfmadd213sd(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfmadd231sd(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmadd132sd_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfmadd213sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmadd231sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulsd(masm as *mut Assembler, XMM3, XMM1);
        Assembler::subsd(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfmsub132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfmsub132sd(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfmsub213sd(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfmsub231sd(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmsub132sd_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfmsub213sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmsub231sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulsd(masm as *mut Assembler, XMM3, XMM1);
        MacroAssembler::move_xmm_register_usize(masm, XMM4, 1 << 63);
        Assembler::xorpd(masm as *mut Assembler, XMM3, XMM4);
        Assembler::addsd(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfnmadd132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfnmadd132sd(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfnmadd213sd(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfnmadd231sd(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmadd132sd_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfnmadd213sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmadd231sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulsd(masm as *mut Assembler, XMM3, XMM1);
        MacroAssembler::move_xmm_register_usize(masm, XMM4, 1 << 63);
        Assembler::xorpd(masm as *mut Assembler, XMM3, XMM4);
        Assembler::subsd(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfnmsub132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfnmsub132sd(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfnmsub213sd(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfnmsub231sd(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub132sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmsub132sd_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub213sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfnmsub213sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub231sd
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmsub231sd_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomisd(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(DOUBLE_SIZE));
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF64I32::from_code(isolate, code.deref());
        check_eq!(
            0,
            GeneratedCodeF64I32::call(&raw mut f, 0.000092662107262076, -2.460774966188315, -1.0958787393627414),
            c"0 == f.Call(0.000092662107262076, -2.460774966188315, -1.0958787393627414)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma_sd_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64FMASdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64FMA_sd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    914,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                914,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                914,
            ),
            UniquePtrAssemblerX64TestAssemblerX64FMASdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64FMASdTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64FMASdTest>::new_assembler_x64_test_assembler_x64_fma_sd_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64FMASdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMASdTestVtable {
        destroy: AssemblerX64TestAssemblerX64FMASdTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64FMASdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64FMASdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMASsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64FMASsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::FMA3) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulss(masm as *mut Assembler, XMM3, XMM1);
        Assembler::addss(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        MacroAssembler::allocate_stack_space_i32(masm, DOUBLE_SIZE); // For memory operand
        // vfmadd132ss
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfmadd132ss(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfmadd213ss(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfmadd231ss(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmadd132ss_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfmadd213ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmadd231ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulss(masm as *mut Assembler, XMM3, XMM1);
        Assembler::subss(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfmsub132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfmsub132ss(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfmsub213ss(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfmsub231ss(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmsub132ss_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfmsub213ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfmsub231ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulss(masm as *mut Assembler, XMM3, XMM1);
        MacroAssembler::move_xmm_register_u32(masm, XMM4, 1 << 31);
        Assembler::xorps(masm as *mut Assembler, XMM3, XMM4);
        Assembler::addss(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfnmadd132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfnmadd132ss(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmadd213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfnmadd213ss(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfnmadd231ss(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmadd132ss_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfnmadd213ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmadd231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmadd231ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps(masm as *mut Assembler, XMM3, XMM0);
        Assembler::mulss(masm as *mut Assembler, XMM3, XMM1);
        MacroAssembler::move_xmm_register_u32(masm, XMM4, 1 << 31);
        Assembler::xorps(masm as *mut Assembler, XMM3, XMM4);
        Assembler::subss(masm as *mut Assembler, XMM3, XMM2); // Expected result in xmm3
        // vfnmsub132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::vfnmsub132ss(masm as *mut Assembler, XMM8, XMM2, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfmsub213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::vfnmsub213ss(masm as *mut Assembler, XMM8, XMM0, XMM2);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::vfnmsub231ss(masm as *mut Assembler, XMM8, XMM0, XMM1);
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub132ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM0);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmsub132ss_operand(masm as *mut Assembler, XMM8, XMM2, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub213ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM1);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM2,
        );
        Assembler::vfnmsub213ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // vfnmsub231ss
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movaps(masm as *mut Assembler, XMM8, XMM2);
        Assembler::movss_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vfnmsub231ss_operand(masm as *mut Assembler, XMM8, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::ucomiss(masm as *mut Assembler, XMM8, XMM3);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(DOUBLE_SIZE));
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32I32F32::from_code(isolate, code.deref());
        check_eq!(
            0,
            GeneratedCodeF32I32F32::call(&raw mut f, 9.26621069e-05, -2.4607749, -1.09587872),
            c"0 == f.Call(9.26621069e-05f, -2.4607749f, -1.09587872f)"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA_SS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64FMASsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64FMA_ss".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1136,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1136,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1136,
            ),
            UniquePtrAssemblerX64TestAssemblerX64FMASsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64FMASsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64FMASsTest>::new_assembler_x64_test_assembler_x64_fma_ss_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64FMASsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMASS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMASsTestVtable {
        destroy: AssemblerX64TestAssemblerX64FMASsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64FMASsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64FMASsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64SSESsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64SSESsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::movaps(masm, XMM3, XMM0);
        Assembler::maxss(masm, XMM3, XMM1);
        Assembler::ucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::movaps(masm, XMM3, XMM1);
        Assembler::minss(masm, XMM3, XMM2);
        Assembler::ucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::movaps(masm, XMM3, XMM2);
        Assembler::subss(masm, XMM3, XMM1);
        Assembler::ucomiss(masm, XMM3, XMM0);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(3));
        Assembler::movaps(masm, XMM3, XMM0);
        Assembler::addss(masm, XMM3, XMM1);
        Assembler::ucomiss(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(4));
        Assembler::movaps(masm, XMM3, XMM0);
        Assembler::mulss(masm, XMM3, XMM1);
        Assembler::ucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(5));
        Assembler::movaps(masm, XMM3, XMM0);
        Assembler::divss(masm, XMM3, XMM1);
        Assembler::mulss(masm, XMM3, XMM2);
        Assembler::mulss(masm, XMM3, XMM1);
        Assembler::ucomiss(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32I32F32::from_code(isolate, code.deref());
        let res = GeneratedCodeF32I32F32::call(&raw mut f, 1.0, 2.0, 3.0);
        print_f(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_SS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_sse_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSE_SS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64SSESsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64SSE_ss".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1356,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1356,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1356,
            ),
            UniquePtrAssemblerX64TestAssemblerX64SSESsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64SSESsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64SSESsTest>::new_assembler_x64_test_assembler_x64_sse_ss_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64SSESsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SSESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64SSESsTestVtable {
        destroy: AssemblerX64TestAssemblerX64SSESsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64SSESsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64SSESsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64AVXSsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::subq_ps::<Register, Immediate>(masm, RSP, Immediate::new(DOUBLE_SIZE * 2)); // For memory operand
        Assembler::movl::<Register, Immediate>(masm, RDX, Immediate::new(-1024049152)); // -123.125
        Assembler::vmovd(masm, XMM4, RDX);
        Assembler::vmovss_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM4,
        );
        Assembler::vmovss(masm, XMM5, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vmovaps(masm, XMM6, XMM5);
        Assembler::vmovd_register(masm, RCX, XMM6);
        Assembler::cmpl::<Register, Register>(masm, RCX, RDX);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(9));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::vmaxss(masm, XMM3, XMM0, XMM1);
        Assembler::vucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::vminss(masm, XMM3, XMM1, XMM2);
        Assembler::vucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::vsubss(masm, XMM3, XMM2, XMM1);
        Assembler::vucomiss(masm, XMM3, XMM0);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(3));
        Assembler::vaddss(masm, XMM3, XMM0, XMM1);
        Assembler::vucomiss(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(4));
        Assembler::vmulss(masm, XMM3, XMM0, XMM1);
        Assembler::vucomiss(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(5));
        Assembler::vdivss(masm, XMM3, XMM0, XMM1);
        Assembler::vmulss(masm, XMM3, XMM3, XMM2);
        Assembler::vmulss(masm, XMM3, XMM3, XMM1);
        Assembler::vucomiss(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::addq::<Register, Immediate>(masm, RSP, Immediate::new(DOUBLE_SIZE * 2));
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32I32F32::from_code(isolate, code.deref());
        let res = GeneratedCodeF32I32F32::call(&raw mut f, 1.0, 2.0, 3.0);
        print_f(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx_ss_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64AVXSsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64AVX_ss".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1431,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1431,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1431,
            ),
            UniquePtrAssemblerX64TestAssemblerX64AVXSsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64AVXSsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64AVXSsTest>::new_assembler_x64_test_assembler_x64_avx_ss_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64AVXSsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXSS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXSsTestVtable {
        destroy: AssemblerX64TestAssemblerX64AVXSsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64AVXSsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64AVXSsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXSdTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64AVXSdTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::subq_ps::<Register, Immediate>(masm, RSP, Immediate::new(DOUBLE_SIZE * 2)); // For memory operand
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(0));
        Assembler::vmaxsd(masm, XMM4, XMM0, XMM1);
        Assembler::vmovsd_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, DOUBLE_SIZE));
                *v
            },
            XMM4,
        );
        Assembler::vmovsd(masm, XMM5, {
            rt::local!(v = Operand::construct(RSP, DOUBLE_SIZE));
            *v
        });
        Assembler::vmovsd_xmm_register(masm, XMM6, XMM6, XMM5);
        Assembler::vmovapd(masm, XMM3, XMM6);
        // Test vcvtss2sd & vcvtsd2ss
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(9));
        Assembler::movq_register_usize(masm, RDX, 0x426D1A0000000000);
        Assembler::movq::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::vcvtsd2ss_operand(masm, XMM6, XMM6, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vcvtss2sd(masm, XMM7, XMM6, XMM6);
        Assembler::vcvtsd2ss(masm, XMM8, XMM7, XMM7);
        Assembler::vmovss_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM8,
        );
        Assembler::vcvtss2sd_operand(masm, XMM9, XMM8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vmovq_register(masm, RCX, XMM9);
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vcvttsd2si
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(10));
        Assembler::movl::<Register, Immediate>(masm, RDX, Immediate::new(123));
        Assembler::vcvtlsi2sd(masm, XMM6, XMM6, RDX);
        Assembler::vcvttsd2si(masm, RCX, XMM6);
        Assembler::cmpl::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm, RCX, RCX);
        Assembler::vmovsd_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM6,
        );
        Assembler::vcvttsd2si_operand(masm, RCX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::cmpl::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vcvttsd2siq
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(11));
        Assembler::movq_register_usize(masm, RDX, 0x426D1A94A2000000); // 1.0e12
        Assembler::vmovq(masm, XMM6, RDX);
        Assembler::vcvttsd2siq(masm, RCX, XMM6);
        Assembler::movq_register_usize(masm, RDX, 1000000000000);
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorq_register::<Register>(masm, RCX, RCX);
        Assembler::vmovsd_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM6,
        );
        Assembler::vcvttsd2siq_operand(masm, RCX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vmovmskpd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(12));
        Assembler::movq_register_usize(masm, RDX, 0x426D1A94A2000000); // 1.0e12
        Assembler::vmovq(masm, XMM6, RDX);
        Assembler::movq_register_usize(masm, RDX, 0xC26D1A94A2000000); // -1.0e12
        Assembler::vmovq(masm, XMM7, RDX);
        Assembler::shufps(masm, XMM6, XMM7, 0x44);
        Assembler::vmovmskpd(masm, RDX, XMM6);
        Assembler::cmpl::<Register, Immediate>(masm, RDX, Immediate::new(2));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vpcmpeqd
        Assembler::movq_register_usize(masm, RDX, 0x0123456789ABCDEF);
        Assembler::movq_register_usize(masm, RCX, 0x0123456788888888);
        Assembler::vmovq(masm, XMM6, RDX);
        Assembler::vmovq(masm, XMM7, RCX);
        Assembler::vpcmpeqd(masm, XMM8, XMM6, XMM7);
        Assembler::vmovq_register(masm, RDX, XMM8);
        Assembler::movq_register_usize(masm, RCX, 0xFFFFFFFF00000000);
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(13));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vpsllq, vpsrlq
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(13));
        Assembler::movq_register_usize(masm, RDX, 0x0123456789ABCDEF);
        Assembler::vmovq(masm, XMM6, RDX);
        Assembler::vpsrlq_u8(masm, XMM7, XMM6, 4);
        Assembler::vmovq_register(masm, RDX, XMM7);
        Assembler::movq_register_usize(masm, RCX, 0x00123456789ABCDE);
        Assembler::cmpq::<Register, Register>(masm, RDX, RCX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::vpsllq_u8(masm, XMM7, XMM6, 12);
        Assembler::vmovq_register(masm, RDX, XMM7);
        Assembler::movq_register_usize(masm, RCX, 0x3456789ABCDEF000);
        Assembler::cmpq::<Register, Register>(masm, RDX, RCX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vandpd, vorpd, vxorpd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(14));
        Assembler::movl::<Register, Immediate>(masm, RDX, Immediate::new(0x00FF00FF));
        Assembler::movl::<Register, Immediate>(masm, RCX, Immediate::new(0x0F0F0F0F));
        Assembler::vmovd(masm, XMM4, RDX);
        Assembler::vmovd(masm, XMM5, RCX);
        Assembler::vandpd(masm, XMM6, XMM4, XMM5);
        Assembler::vmovd_register(masm, RDX, XMM6);
        Assembler::cmpl::<Register, Immediate>(masm, RDX, Immediate::new(0x000F000F));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::vorpd(masm, XMM6, XMM4, XMM5);
        Assembler::vmovd_register(masm, RDX, XMM6);
        Assembler::cmpl::<Register, Immediate>(masm, RDX, Immediate::new(0x0FFF0FFF));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::vxorpd(masm, XMM6, XMM4, XMM5);
        Assembler::vmovd_register(masm, RDX, XMM6);
        Assembler::cmpl::<Register, Immediate>(masm, RDX, Immediate::new(0x0FF00FF0));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vsqrtsd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(15));
        Assembler::movq_register_usize(masm, RDX, 0x4004000000000000); // 2.5
        Assembler::vmovq(masm, XMM4, RDX);
        Assembler::vmulsd(masm, XMM5, XMM4, XMM4);
        Assembler::vmovsd_operand(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM5,
        );
        Assembler::vsqrtsd(masm, XMM6, XMM5, XMM5);
        Assembler::vmovq_register(masm, RCX, XMM6);
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::vsqrtsd_operand(masm, XMM7, XMM7, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vmovq_register(masm, RCX, XMM7);
        Assembler::cmpq::<Register, Register>(masm, RCX, RDX);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vroundsd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(16));
        Assembler::movq_register_usize(masm, RDX, 0x4002000000000000); // 2.25
        Assembler::vmovq(masm, XMM4, RDX);
        Assembler::vroundsd(masm, XMM5, XMM4, XMM4, RoundingMode::RoundUp);
        Assembler::movq_register_usize(masm, RCX, 0x4008000000000000); // 3.0
        Assembler::vmovq(masm, XMM6, RCX);
        Assembler::vucomisd(masm, XMM5, XMM6);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vcvtlsi2sd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(17));
        Assembler::movl::<Register, Immediate>(masm, RDX, Immediate::new(6));
        Assembler::movq_register_usize(masm, RCX, 0x4018000000000000); // 6.0
        Assembler::vmovq(masm, XMM5, RCX);
        Assembler::vcvtlsi2sd(masm, XMM6, XMM6, RDX);
        Assembler::vucomisd(masm, XMM5, XMM6);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::vcvtlsi2sd_operand(masm, XMM7, XMM7, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vucomisd(masm, XMM5, XMM6);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vcvtqsi2sd
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(18));
        Assembler::movq_register_usize(masm, RDX, 0x2000000000000000); // 2 << 0x3C
        Assembler::movq_register_usize(masm, RCX, 0x43C0000000000000);
        Assembler::vmovq(masm, XMM5, RCX);
        Assembler::vcvtqsi2sd(masm, XMM6, XMM6, RDX);
        Assembler::vucomisd(masm, XMM5, XMM6);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Test vcvtsd2si
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(19));
        Assembler::movq_register_usize(masm, RDX, 0x4018000000000000); // 6.0
        Assembler::vmovq(masm, XMM5, RDX);
        Assembler::vcvtsd2si(masm, RCX, XMM5);
        Assembler::cmpl::<Register, Immediate>(masm, RCX, Immediate::new(6));
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq_register_usize(masm, RDX, 0x3FF0000000000000); // 1.0
        Assembler::vmovq(masm, XMM7, RDX);
        Assembler::vmulsd(masm, XMM1, XMM1, XMM7);
        Assembler::movq::<Operand, Register>(
            masm,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::vmovq_operand(masm, XMM6, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::vmulsd(masm, XMM1, XMM1, XMM6);
        Assembler::vucomisd(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(1));
        Assembler::vminsd(masm, XMM3, XMM1, XMM2);
        Assembler::vucomisd(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(2));
        Assembler::vsubsd(masm, XMM3, XMM2, XMM1);
        Assembler::vucomisd(masm, XMM3, XMM0);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(3));
        Assembler::vaddsd(masm, XMM3, XMM0, XMM1);
        Assembler::vucomisd(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(4));
        Assembler::vmulsd(masm, XMM3, XMM0, XMM1);
        Assembler::vucomisd(masm, XMM3, XMM1);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(5));
        Assembler::vdivsd(masm, XMM3, XMM0, XMM1);
        Assembler::vmulsd(masm, XMM3, XMM3, XMM2);
        Assembler::vmulsd(masm, XMM3, XMM3, XMM1);
        Assembler::vucomisd(masm, XMM3, XMM2);
        Assembler::j(masm, Condition::parity_even, &raw mut exit, LabelDistance::Far);
        Assembler::j(masm, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movl::<Register, Immediate>(masm, RAX, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::addq::<Register, Immediate>(masm, RSP, Immediate::new(DOUBLE_SIZE * 2));
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF64I32::from_code(isolate, code.deref());
        let res = GeneratedCodeF64I32::call(&raw mut f, 1.0, 2.0, 3.0);
        print_f(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        check_eq!(6, res, c"6 == res");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx_sd_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64AVXSdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64AVX_sd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1515,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1515,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1515,
            ),
            UniquePtrAssemblerX64TestAssemblerX64AVXSdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64AVXSdTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64AVXSdTest>::new_assembler_x64_test_assembler_x64_avx_sd_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64AVXSdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX_SD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXSdTestVtable {
        destroy: AssemblerX64TestAssemblerX64AVXSdTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64AVXSdTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64AVXSdTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64BMI1Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::BMI1) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(masm as *mut Assembler, RCX, 0x1122334455667788); // source operand
        Assembler::pushq(masm as *mut Assembler, RCX); // For memory operand
        // andn
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 0x1000000020000000);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::andnq(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0122334455667788); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::andnq_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0122334455667788); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::andnl(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667788); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::andnl_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667788); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // bextr
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 0x0000000000002808);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bextrq(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000003344556677); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bextrq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000003344556677); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bextrl(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000556677); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bextrl_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000556677); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // blsi
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsiq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsiq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsil(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsil_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 8); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // blsmsk
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsmskq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsmskq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsmskl(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsmskl_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000F); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // blsr
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsrq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1122334455667780); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsrq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1122334455667780); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsrl(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667780); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::blsrl_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667780); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // tzcnt
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::tzcntq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::tzcntq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::tzcntl(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::tzcntl_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq(masm as *mut Assembler, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_3<i32>>::from_code(isolate, code.deref());
        check_eq!(0, <GeneratedCode_3<i32>>::call(&raw mut f), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bmi1_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64BMI1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64BMI1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1753,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1753,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1753,
            ),
            UniquePtrAssemblerX64TestAssemblerX64BMI1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64BMI1Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64BMI1Test>::new_assembler_x64_test_assembler_x64_bmi1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64BMI1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64BMI1TestVtable {
        destroy: AssemblerX64TestAssemblerX64BMI1Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64BMI1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64BMI1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64LZCNTTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64LZCNTTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::LZCNT) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(masm as *mut Assembler, RCX, 0x1122334455667788); // source operand
        Assembler::pushq(masm as *mut Assembler, RCX); // For memory operand
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::lzcntq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::lzcntq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 3); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::lzcntl(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 1); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::lzcntl_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 1); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq(masm as *mut Assembler, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_3<i32>>::from_code(isolate, code.deref());
        check_eq!(0, <GeneratedCode_3<i32>>::call(&raw mut f), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_lzcnt_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64LZCNTTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64LZCNT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1941,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1941,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1941,
            ),
            UniquePtrAssemblerX64TestAssemblerX64LZCNTTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64LZCNTTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64LZCNTTest>::new_assembler_x64_test_assembler_x64_lzcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64LZCNTTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_LZCNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64LZCNTTestVtable {
        destroy: AssemblerX64TestAssemblerX64LZCNTTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64LZCNTTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64LZCNTTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64POPCNTTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64POPCNTTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::POPCNT) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::movq_register_usize(masm as *mut Assembler, RCX, 0x1111111111111100); // source operand
        Assembler::pushq(masm as *mut Assembler, RCX); // For memory operand
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::popcntq(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000E); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::popcntq_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000000E); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::popcntl(masm as *mut Assembler, R8, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 6); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::popcntl_operand(masm as *mut Assembler, R8, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 6); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq(masm as *mut Assembler, RCX);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_3<i32>>::from_code(isolate, code.deref());
        check_eq!(0, <GeneratedCode_3<i32>>::call(&raw mut f), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_popcnt_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64POPCNTTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64POPCNT".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1999,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1999,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                1999,
            ),
            UniquePtrAssemblerX64TestAssemblerX64POPCNTTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64POPCNTTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64POPCNTTest>::new_assembler_x64_test_assembler_x64_popcnt_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64POPCNTTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_POPCNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64POPCNTTestVtable {
        destroy: AssemblerX64TestAssemblerX64POPCNTTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64POPCNTTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64POPCNTTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BMI2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64BMI2Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::BMI2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 2048]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 2048]>() as i32)
            )
        );
        let mut exit = Label::new();
        Assembler::pushq(masm as *mut Assembler, RBX); // save rbx
        Assembler::movq_register_usize(masm as *mut Assembler, RCX, 0x1122334455667788); // source operand
        Assembler::pushq(masm as *mut Assembler, RCX); // For memory operand
        // bzhi
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 9);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number
        Assembler::bzhiq(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bzhiq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bzhil(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::bzhil_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000000000188); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // mulx
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 0x0000000000001000);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::mulxq(masm as *mut Assembler, R8, R9, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000000000112); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x2334455667788000); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R9, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::mulxq_operand(masm as *mut Assembler, R8, R9, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000000000112); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x2334455667788000); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R9, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::mulxl(masm as *mut Assembler, R8, R9, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000000000556); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000067788000); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R9, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::mulxl_operand(masm as *mut Assembler, R8, R9, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000000000556); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq_register_usize(masm as *mut Assembler, RBX, 0x0000000067788000); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R9, RBX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // pdep
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 0xFFFFFFFFFFFFFFF0);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pdepq(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1122334455667400); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pdepq_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1122334455667400); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pdepl(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667400); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pdepl_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000055667400); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // pext
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 0xFFFFFFFFFFFFFFF0);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pextq(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pextq_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pextl(masm as *mut Assembler, R8, RDX, RCX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000FFFE); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::pextl_operand(masm as *mut Assembler, R8, RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x000000000000FFFE); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // sarx
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 4);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::sarxq(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::sarxq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::sarxl(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::sarxl_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // shlx
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 4);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shlxq(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1223344556677880); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shlxq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x1223344556677880); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shlxl(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000056677880); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shlxl_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000056677880); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // shrx
        Assembler::movq_register_usize(masm as *mut Assembler, RDX, 4);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shrxq(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shrxq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shrxl(masm as *mut Assembler, R8, RCX, RDX);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::shrxl_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            RDX,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000005566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // rorx
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::rorxq(masm as *mut Assembler, R8, RCX, 4);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x8112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::rorxq_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            4,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x8112233445566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::rorxl(masm as *mut Assembler, R8, RCX, 4);
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000085566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::rorxl_operand(
            masm as *mut Assembler,
            R8,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            4,
        );
        Assembler::movq_register_usize(masm as *mut Assembler, R9, 0x0000000085566778); // expected result
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, R8, R9);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::xorl_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq(masm as *mut Assembler, RCX);
        Assembler::popq(masm as *mut Assembler, RBX);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_3<i32>>::from_code(isolate, code.deref());
        check_eq!(0, <GeneratedCode_3<i32>>::call(&raw mut f), c"0 == f.Call()");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bmi2_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64BMI2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64BMI2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2057,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2057,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2057,
            ),
            UniquePtrAssemblerX64TestAssemblerX64BMI2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64BMI2Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64BMI2Test>::new_assembler_x64_test_assembler_x64_bmi2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64BMI2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_BMI2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64BMI2TestVtable {
        destroy: AssemblerX64TestAssemblerX64BMI2Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64BMI2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64BMI2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables1Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64JumpTables1Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test jump tables with forward jumps.

        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                UniquePtrAssemblerBuffer::new()
            )
        );
        let num_cases: i32 = 512;
        rt::local!(values, [i32; 512]);
        RandomNumberGenerator::next_bytes(
            isolate::Isolate::random_number_generator(isolate),
            values as *mut rt::c_void,
            size_of::<[i32; 512]>(),
        );
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels as *mut Label, rt::len(labels), |e_1| *e_1 = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        Assembler::leaq(masm as *mut Assembler, ARG2, Operand::new(&raw mut table, 0));
        Assembler::jmp_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(ARG2, ARG1, ScaleFactor::times_8, 0));
                *v
            },
            false,
        );
        Assembler::ud2(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut table);
        for i in 0..num_cases {
            Assembler::dq_label(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
        }
        for i in 0..num_cases {
            Assembler::bind(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
            Assembler::movq::<Register, Immediate>(
                masm as *mut Assembler,
                RAX,
                Immediate::new(*(values as *mut i32).offset(i as isize)),
            );
            Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_4<i32, isize>>::from_code(isolate, code.deref());
        for i in 0..num_cases {
            let res = <GeneratedCode_4<i32, isize>>::call(&raw mut f, i as isize);
            print_f(c"f(%d) = %d\n".as_ptr(), rt::va!(i, res));
            check_eq!(*(values as *mut i32).offset(i as isize), res, c"values[i] == res");
        }
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_jump_tables1_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64JumpTables1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64JumpTables1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2318,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2318,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2318,
            ),
            UniquePtrAssemblerX64TestAssemblerX64JumpTables1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64JumpTables1Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64JumpTables1Test>::new_assembler_x64_test_assembler_x64_jump_tables1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64JumpTables1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64JumpTables1TestVtable {
        destroy: AssemblerX64TestAssemblerX64JumpTables1Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64JumpTables1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64JumpTables1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64JumpTables2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64JumpTables2Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Test jump tables with backwards jumps.

        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                UniquePtrAssemblerBuffer::new()
            )
        );
        let num_cases: i32 = 512;
        rt::local!(values, [i32; 512]);
        RandomNumberGenerator::next_bytes(
            isolate::Isolate::random_number_generator(isolate),
            values as *mut rt::c_void,
            size_of::<[i32; 512]>(),
        );
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels as *mut Label, rt::len(labels), |e_1| *e_1 = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        Assembler::leaq(masm as *mut Assembler, ARG2, Operand::new(&raw mut table, 0));
        Assembler::jmp_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct_with_index(ARG2, ARG1, ScaleFactor::times_8, 0));
                *v
            },
            false,
        );
        Assembler::ud2(masm as *mut Assembler);
        for i in 0..num_cases {
            Assembler::bind(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
            Assembler::movq::<Register, Immediate>(
                masm as *mut Assembler,
                RAX,
                Immediate::new(*(values as *mut i32).offset(i as isize)),
            );
            Assembler::jmp(masm as *mut Assembler, &raw mut done, LabelDistance::Far);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::ret(masm as *mut Assembler, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut table);
        for i in 0..num_cases {
            Assembler::dq_label(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
        }
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = <GeneratedCode_4<i32, isize>>::from_code(isolate, code.deref());
        for i in 0..num_cases {
            let res = <GeneratedCode_4<i32, isize>>::call(&raw mut f, i as isize);
            print_f(c"f(%d) = %d\n".as_ptr(), rt::va!(i, res));
            check_eq!(*(values as *mut i32).offset(i as isize), res, c"values[i] == res");
        }
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_jump_tables2_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64JumpTables2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64JumpTables2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2364,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2364,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2364,
            ),
            UniquePtrAssemblerX64TestAssemblerX64JumpTables2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64JumpTables2Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64JumpTables2Test>::new_assembler_x64_test_assembler_x64_jump_tables2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64JumpTables2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_JUMP_TABLES2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64JumpTables2TestVtable {
        destroy: AssemblerX64TestAssemblerX64JumpTables2Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64JumpTables2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64JumpTables2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movq_xmm_register(masm, XMM15, ARG1);
        Assembler::pslld_u8(masm, XMM15, 1);
        Assembler::movq_register_xmm_register(masm, RAX, XMM15);
        Assembler::ret(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeUsize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = GeneratedCodeUsize::call(&raw mut f, 0x1122334455667788);
        check_eq_3!(0x22446688AACCEF10, result, c"uint64_t{0x22446688AACCEF10} == result");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_pslld_with_xmm15_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64PslldWithXmm15Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64PslldWithXmm15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2411,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2411,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2411,
            ),
            UniquePtrAssemblerX64TestAssemblerX64PslldWithXmm15Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64PslldWithXmm15Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64PslldWithXmm15Test>::new_assembler_x64_test_assembler_x64_pslld_with_xmm15_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64PslldWithXmm15Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_PSLLD_WITH_XMM15_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64PslldWithXmm15TestVtable {
        destroy: AssemblerX64TestAssemblerX64PslldWithXmm15Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64PslldWithXmm15Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64PslldWithXmm15Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64vmovupsTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64vmovupsTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _scope = rt::scoped(handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                external_assembler_buffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32)
            )
        );
        Assembler::shufps(masm as *mut Assembler, XMM0, XMM0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, XMM1, XMM1, 0); // brocast second argument
        // copy xmm1 to xmm0 through the stack to test the "vmovups reg, mem".
        MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
        Assembler::vmovups_operand_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct(RSP, 0));
                *v
            },
            XMM1,
        );
        Assembler::vmovups_operand(masm as *mut Assembler, XMM0, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f = GeneratedCodeF32F32::from_code(isolate, code.deref());
        let _cmp = cmp_eq_impl_f32(-1.5, GeneratedCodeF32F32::call(&raw mut f, 1.5f64 as f32, -1.5f64 as f32));
        rt::check!(_cmp, v8_fatal, c"-1.5 == f.Call(1.5, -1.5)");
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64vmovups_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64vmovupsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64vmovups".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2429,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2429,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2429,
            ),
            UniquePtrAssemblerX64TestAssemblerX64vmovupsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64vmovupsTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64vmovupsTest>::new_assembler_x64_test_assembler_x64vmovups_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64vmovupsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64VMOVUPS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64vmovupsTestVtable {
        destroy: AssemblerX64TestAssemblerX64vmovupsTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64vmovupsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64vmovupsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Regmove256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64Regmove256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vmovdqa_ymm_register_ymm_register(masm, YMM0, YMM1);
        Assembler::vmovdqa_ymm_register(masm, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vmovdqu_ymm_register_ymm_register(masm, YMM10, YMM11);
        Assembler::vmovdqu_ymm_register(masm, YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vmovdqu_operand_ymm_register(
            masm,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            YMM0,
        );
        Assembler::vmovaps_ymm_register(masm, YMM3, YMM1);
        Assembler::vmovups_operand_operand_ymm_register(
            masm,
            {
                rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
                *v
            },
            YMM2,
        );
        Assembler::vmovapd_ymm_register(masm, YMM0, YMM5);
        Assembler::vmovupd_ymm_register(masm, YMM6, {
            rt::local!(v = Operand::construct_with_index(R8, R9, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vbroadcastss_ymm_register(masm, YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vbroadcastsd(masm, YMM6, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vmovddup_ymm_register(masm, YMM3, YMM2);
        Assembler::vmovddup_ymm_register_operand(masm, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vmovshdup_ymm_register(masm, YMM1, YMM2);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 100]>()
            ),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_regmove256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64Regmove256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64Regmove256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2463,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2463,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2463,
            ),
            UniquePtrAssemblerX64TestAssemblerX64Regmove256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64Regmove256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64Regmove256bitTest>::new_assembler_x64_test_assembler_x64_regmove256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64Regmove256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_REGMOVE256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64Regmove256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64Regmove256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64Regmove256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64Regmove256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vpshufd_ymm_register(masm, YMM1, YMM2, 85);
        Assembler::vpshufd_ymm_register_operand(
            masm,
            YMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            85,
        );
        Assembler::vpshuflw_ymm_register(masm, YMM9, YMM10, 85);
        Assembler::vpshuflw_ymm_register_operand(
            masm,
            YMM9,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            85,
        );
        Assembler::vpshufhw_ymm_register(masm, YMM1, YMM2, 85);
        Assembler::vpshufhw_ymm_register_operand(
            masm,
            YMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            85,
        );
        Assembler::vpblendw_ymm_register(masm, YMM2, YMM3, YMM4, 23);
        Assembler::vpblendw_ymm_register_operand(
            masm,
            YMM2,
            YMM3,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            23,
        );
        Assembler::vpblendvb_ymm_register(masm, YMM1, YMM2, YMM3, YMM4);
        Assembler::vpalignr_ymm_register(masm, YMM10, YMM11, YMM12, 4);
        Assembler::vpalignr_ymm_register_operand(
            masm,
            YMM10,
            YMM11,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            4,
        );
        Assembler::vbroadcastss_ymm_register_xmm_register(masm, YMM7, XMM0);
        Assembler::vbroadcastsd_xmm_register(masm, YMM6, XMM5);
        Assembler::vpbroadcastb::<XMMRegister>(masm, YMM2, XMM1);
        Assembler::vpbroadcastb::<Operand>(masm, YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpbroadcastw::<XMMRegister>(masm, YMM15, XMM4);
        Assembler::vpbroadcastw::<Operand>(masm, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmovsxbw_ymm_register_xmm_register(masm, YMM6, XMM5);
        Assembler::vpmovsxwd_ymm_register(masm, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmovsxdq_ymm_register_xmm_register(masm, YMM14, XMM6);
        Assembler::vpmovzxbw_ymm_register(masm, YMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmovzxbd_ymm_register_xmm_register(masm, YMM14, XMM6);
        Assembler::vpmovzxwd_ymm_register(masm, YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmovzxdq_ymm_register_xmm_register(masm, YMM8, XMM6);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 176]>()
            ),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avx2_op256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64AVX2Op256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64AVX2Op256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2534,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2534,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2534,
            ),
            UniquePtrAssemblerX64TestAssemblerX64AVX2Op256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64AVX2Op256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64AVX2Op256bitTest>::new_assembler_x64_test_assembler_x64_avx2_op256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64AVX2Op256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVX2_OP256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVX2Op256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64AVX2Op256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64AVX2Op256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64AVX2Op256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vandpd_ymm_register(masm, YMM1, YMM3, YMM5);
        Assembler::vminpd_ymm_register_operand(masm, YMM2, YMM3, {
            rt::local!(v = Operand::construct_with_index(R8, R9, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vsqrtps_ymm_register(masm, YMM0, YMM1);
        Assembler::vunpcklps_ymm_register(masm, YMM2, YMM3, YMM14);
        Assembler::vsubps_ymm_register(masm, YMM10, YMM11, YMM12);
        Assembler::vroundps_ymm_register(masm, YMM9, YMM2, RoundingMode::RoundUp);
        Assembler::vroundpd_ymm_register(masm, YMM9, YMM2, RoundingMode::RoundToNearest);
        Assembler::vhaddps_ymm_register(masm, YMM1, YMM2, YMM3);
        Assembler::vhaddps_ymm_register_operand(masm, YMM0, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vblendvps_ymm_register(masm, YMM0, YMM3, YMM5, YMM9);
        Assembler::vblendvpd_ymm_register(masm, YMM7, YMM4, YMM3, YMM1);
        Assembler::vshufps_ymm_register(masm, YMM3, YMM1, YMM2, 0x75);
        Assembler::vsqrtpd_ymm_register(masm, YMM1, YMM2);
        Assembler::vsqrtpd_ymm_register_operand(masm, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcvtpd2ps_ymm_register(masm, XMM1, YMM2);
        Assembler::vcvtpd2ps_operand256(masm, XMM2, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcvtps2dq_ymm_register(masm, YMM3, YMM4);
        Assembler::vcvtps2dq_ymm_register_operand(masm, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcvttpd2dq_ymm_register(masm, XMM6, YMM8);
        Assembler::vcvttpd2dq_operand256(masm, XMM10, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcvtdq2pd_ymm_register(masm, YMM1, XMM2);
        Assembler::vcvtdq2pd_ymm_register_operand(masm, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcvttps2dq_ymm_register(masm, YMM3, YMM2);
        {
            rt::local!(t = Operand256::construct(RBX, RCX, ScaleFactor::times_4, 10000));
            Assembler::vcvttps2dq_ymm_register_operand(masm, YMM3, (*t).base);
        }
        Assembler::vperm2f128(masm, YMM1, YMM2, YMM3, 2);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 155]>()
            ),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_floating_point256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64FloatingPoint256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64FloatingPoint256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2628,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2628,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2628,
            ),
            UniquePtrAssemblerX64TestAssemblerX64FloatingPoint256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64FloatingPoint256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64FloatingPoint256bitTest>::new_assembler_x64_test_assembler_x64_floating_point256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64FloatingPoint256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_FLOATING_POINT256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64FloatingPoint256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64FloatingPoint256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64FloatingPoint256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64FloatingPoint256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64Integer256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64Integer256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        // SSE2_AVX_INSTRUCTION
        Assembler::vpunpcklbw_ymm_register(masm, YMM9, YMM2, YMM0);
        Assembler::vpacksswb_ymm_register(masm, YMM8, YMM3, YMM1);
        Assembler::vpcmpgtw_ymm_register(masm, YMM2, YMM7, YMM9);
        Assembler::vpand_ymm_register(masm, YMM2, YMM3, YMM4);
        Assembler::vpmaxsw_ymm_register_operand(masm, YMM10, YMM11, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpaddb_ymm_register(masm, YMM1, YMM2, YMM3);
        Assembler::vpsraw_ymm_register(masm, YMM7, YMM1, XMM4);
        Assembler::vpsllq_ymm_register(masm, YMM3, YMM2, XMM1);
        // SSSE3_AVX_INSTRUCTION
        Assembler::vpshufb_ymm_register(masm, YMM1, YMM2, YMM3);
        Assembler::vphaddw_ymm_register(masm, YMM8, YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmaddubsw_ymm_register(masm, YMM5, YMM7, YMM9);
        Assembler::vpsignd_ymm_register(masm, YMM7, YMM0, YMM1);
        Assembler::vpmulhrsw_ymm_register(masm, YMM4, YMM3, YMM1);
        Assembler::vpabsb_ymm_register(masm, YMM1, YMM2);
        Assembler::vpabsb_ymm_register_operand(masm, YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpabsw_ymm_register(masm, YMM6, YMM5);
        Assembler::vpabsd_ymm_register(masm, YMM7, YMM10);
        // SSE4_AVX_INSTRUCTION
        Assembler::vpmuldq_ymm_register(masm, YMM1, YMM5, YMM6);
        Assembler::vpcmpeqq_ymm_register(masm, YMM0, YMM2, YMM3);
        Assembler::vpackusdw_ymm_register(masm, YMM4, YMM2, YMM0);
        Assembler::vpminud_ymm_register_operand(masm, YMM8, YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vpmaxsb_ymm_register(masm, YMM3, YMM4, YMM7);
        Assembler::vpmulld_ymm_register(masm, YMM6, YMM5, YMM3);
        // SSE4_2_AVX_INSTRUCTION
        Assembler::vpcmpgtq_ymm_register(masm, YMM3, YMM2, YMM0);
        Assembler::vpermq(
            masm,
            YMM8,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
                *v
            },
            0x1E,
        );
        Assembler::vpermq_ymm_register(masm, YMM5, YMM3, 0xD8);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 150]>()
            ),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_integer256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64Integer256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64Integer256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2725,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2725,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2725,
            ),
            UniquePtrAssemblerX64TestAssemblerX64Integer256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64Integer256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64Integer256bitTest>::new_assembler_x64_test_assembler_x64_integer256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64Integer256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_INTEGER256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64Integer256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64Integer256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64Integer256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64Integer256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vcmpeqps_ymm_register(masm, YMM1, YMM2, YMM4);
        Assembler::vcmpltpd_ymm_register_operand(masm, YMM4, YMM7, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcmpleps_ymm_register_operand(masm, YMM9, YMM8, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vcmpunordpd_ymm_register(masm, YMM3, YMM7, YMM8);
        Assembler::vcmpneqps_ymm_register(masm, YMM3, YMM5, YMM9);
        Assembler::vcmpnltpd_ymm_register(masm, YMM10, YMM12, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vcmpnleps_ymm_register(masm, YMM9, YMM11, {
            rt::local!(v = Operand::construct_with_index(R10, R9, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vcmpgepd(masm, YMM13, YMM3, YMM12);
        Assembler::vptest_ymm_register(masm, YMM7, YMM1);
        Assembler::vptest_ymm_register_operand(masm, YMM10, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::times_4, 10000));
            *v
        });
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 81]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_cmp_operations256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64CmpOperations256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64CmpOperations256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2841,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2841,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2841,
            ),
            UniquePtrAssemblerX64TestAssemblerX64CmpOperations256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64CmpOperations256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64CmpOperations256bitTest>::new_assembler_x64_test_assembler_x64_cmp_operations256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64CmpOperations256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_CMP_OPERATIONS256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64CmpOperations256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64CmpOperations256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64CmpOperations256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64CmpOperations256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64FMA256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64FMA256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vfmadd132ps_ymm_register(masm, YMM1, YMM2, YMM4);
        Assembler::vfmadd213ps_ymm_register(masm, YMM3, YMM5, YMM9);
        Assembler::vfmadd231ps_ymm_register(masm, YMM1, YMM3, YMM5);
        Assembler::vfnmadd132ps_ymm_register(masm, YMM1, YMM2, YMM4);
        Assembler::vfnmadd213ps_ymm_register(masm, YMM3, YMM5, YMM9);
        Assembler::vfnmadd231ps_ymm_register(masm, YMM1, YMM3, YMM5);
        Assembler::vfmadd132ps_ymm_register_operand(masm, YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfmadd213ps_ymm_register_operand(masm, YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vfmadd231ps_ymm_register_operand(masm, YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfnmadd132ps_ymm_register_operand(masm, YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfnmadd213ps_ymm_register_operand(masm, YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vfnmadd231ps_ymm_register_operand(masm, YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfmadd132pd_ymm_register(masm, YMM1, YMM2, YMM4);
        Assembler::vfmadd213pd_ymm_register(masm, YMM3, YMM5, YMM9);
        Assembler::vfmadd231pd_ymm_register(masm, YMM1, YMM3, YMM5);
        Assembler::vfnmadd132pd_ymm_register(masm, YMM1, YMM2, YMM4);
        Assembler::vfnmadd213pd_ymm_register(masm, YMM3, YMM5, YMM9);
        Assembler::vfnmadd231pd_ymm_register(masm, YMM1, YMM3, YMM5);
        Assembler::vfmadd132pd_ymm_register_operand(masm, YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfmadd213pd_ymm_register_operand(masm, YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vfmadd231pd_ymm_register_operand(masm, YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfnmadd132pd_ymm_register_operand(masm, YMM1, YMM2, {
            rt::local!(v = Operand::construct_with_index(RCX, RDX, ScaleFactor::times_4, 10000));
            *v
        });
        Assembler::vfnmadd213pd_ymm_register_operand(masm, YMM3, YMM5, {
            rt::local!(v = Operand::construct_with_index(R8, R11, ScaleFactor::times_8, 10000));
            *v
        });
        Assembler::vfnmadd231pd_ymm_register_operand(masm, YMM1, YMM3, {
            rt::local!(v = Operand::construct_with_index(R12, R11, ScaleFactor::times_4, 10000));
            *v
        });
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 180]>()
            ),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_fma256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64FMA256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64FMA256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2893,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2893,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2893,
            ),
            UniquePtrAssemblerX64TestAssemblerX64FMA256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64FMA256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64FMA256bitTest>::new_assembler_x64_test_assembler_x64_fma256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64FMA256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_FMA256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64FMA256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64FMA256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64FMA256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64FMA256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vpsrlw_u8(masm, XMM8, XMM2, 4);
        Assembler::vpsrld_u8(masm, XMM11, XMM2, 4);
        Assembler::vpsrlq_u8(masm, XMM1, XMM2, 4);
        Assembler::vpsraw_u8(masm, XMM10, XMM8, 4);
        Assembler::vpsrad_u8(masm, XMM6, XMM7, 4);
        Assembler::vpsllw_u8(masm, XMM1, XMM4, 4);
        Assembler::vpslld_u8(masm, XMM3, XMM2, 4);
        Assembler::vpsllq_u8(masm, XMM6, XMM9, 4);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 42]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_shift_imm128bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ShiftImm128bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ShiftImm128bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2990,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2990,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2990,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ShiftImm128bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ShiftImm128bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ShiftImm128bitTest>::new_assembler_x64_test_assembler_x64_shift_imm128bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ShiftImm128bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM128BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ShiftImm128bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64ShiftImm128bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ShiftImm128bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ShiftImm128bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vpsrlw_ymm_register_u8(masm, YMM0, YMM2, 4);
        Assembler::vpsrld_ymm_register_u8(masm, YMM11, YMM2, 4);
        Assembler::vpsrlq_ymm_register_u8(masm, YMM1, YMM2, 4);
        Assembler::vpsraw_ymm_register_u8(masm, YMM10, YMM8, 4);
        Assembler::vpsrad_ymm_register_u8(masm, YMM6, YMM7, 4);
        Assembler::vpsllw_ymm_register_u8(masm, YMM1, YMM4, 4);
        Assembler::vpslld_ymm_register_u8(masm, YMM3, YMM2, 4);
        Assembler::vpsllq_ymm_register_u8(masm, YMM6, YMM9, 4);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 42]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_shift_imm256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64ShiftImm256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64ShiftImm256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3035,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3035,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3035,
            ),
            UniquePtrAssemblerX64TestAssemblerX64ShiftImm256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64ShiftImm256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64ShiftImm256bitTest>::new_assembler_x64_test_assembler_x64_shift_imm256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64ShiftImm256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_SHIFT_IMM256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64ShiftImm256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64ShiftImm256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64ShiftImm256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64ShiftImm256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64BinOp256bitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64BinOp256bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            if !CpuFeatures::is_supported(CpuFeature::AVX) {
                return;
            }
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            let isolate = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
            rt::object!(
                masm = Assembler::construct(
                    &AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                        is_wasm: false
                    },
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            //  add
            Assembler::vaddps_ymm_register(masm, YMM0, YMM1, YMM2);
            Assembler::vaddpd_ymm_register(masm, YMM3, YMM4, YMM5);
            // sub
            Assembler::vsubps_ymm_register(masm, YMM0, YMM1, YMM2);
            Assembler::vsubpd_ymm_register(masm, YMM3, YMM4, YMM5);
            // mul
            Assembler::vmulps_ymm_register(masm, YMM0, YMM1, YMM2);
            Assembler::vmulpd_ymm_register(masm, YMM3, YMM4, YMM5);
            // div
            Assembler::vdivps_ymm_register(masm, YMM0, YMM1, YMM2);
            Assembler::vdivpd_ymm_register(masm, YMM3, YMM4, YMM5);
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
                rt::memcmp(
                    &raw mut expected as *const rt::c_void,
                    desc.buffer as *const rt::c_void,
                    size_of::<[u8; 32]>()
                ),
                c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
            );
        }
        {
            if !CpuFeatures::is_supported(CpuFeature::AVX2) {
                return;
            }
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            let isolate = WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            );
            rt::object!(
                masm = Assembler::construct(
                    &AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                        is_wasm: false
                    },
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            //  add
            Assembler::vpaddb_ymm_register(masm, YMM6, YMM7, YMM8);
            Assembler::vpaddw_ymm_register(masm, YMM9, YMM10, YMM11);
            Assembler::vpaddd_ymm_register(masm, YMM12, YMM13, YMM14);
            Assembler::vpaddq_ymm_register(masm, YMM15, YMM1, YMM2);
            // sub

            Assembler::vpsubb_ymm_register(masm, YMM6, YMM7, YMM8);
            Assembler::vpsubw_ymm_register(masm, YMM9, YMM10, YMM11);
            Assembler::vpsubd_ymm_register(masm, YMM12, YMM13, YMM14);
            Assembler::vpsubq_ymm_register(masm, YMM15, YMM1, YMM2);
            // mul, exclude I64x4

            Assembler::vpmullw_ymm_register(masm, YMM6, YMM7, YMM8);
            Assembler::vpmulld_ymm_register(masm, YMM15, YMM1, YMM2);
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
                0xc4, 0xc1, 0x45, 0xfc, 0xf0, 0xc4, 0x41, 0x2d, 0xfd, 0xcb, 0xc4, 0x41, 0x15, 0xfe, 0xe6, 0xc5, 0x75,
                0xd4, 0xfa, 0xc4, 0xc1, 0x45, 0xf8, 0xf0, 0xc4, 0x41, 0x2d, 0xf9, 0xcb, 0xc4, 0x41, 0x15, 0xfa, 0xe6,
                0xc5, 0x75, 0xfb, 0xfa, 0xc4, 0xc1, 0x45, 0xd5, 0xf0, 0xc4, 0x62, 0x75, 0x40, 0xfa,
            ];
            check_eq!(
                0,
                rt::memcmp(
                    &raw mut expected as *const rt::c_void,
                    desc.buffer as *const rt::c_void,
                    size_of::<[u8; 48]>()
                ),
                c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
            );
        }
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_bin_op256bit_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64BinOp256bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64BinOp256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3080,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3080,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3080,
            ),
            UniquePtrAssemblerX64TestAssemblerX64BinOp256bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64BinOp256bitTest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64BinOp256bitTest>::new_assembler_x64_test_assembler_x64_bin_op256bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64BinOp256bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_BIN_OP256BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64BinOp256bitTestVtable {
        destroy: AssemblerX64TestAssemblerX64BinOp256bitTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64BinOp256bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64BinOp256bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestF16CTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestF16CTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vcvtph2ps_ymm_register(masm, YMM0, XMM1);
        Assembler::vcvtph2ps(masm, XMM2, XMM3);
        Assembler::vcvtps2ph(masm, XMM4, YMM5, 0);
        Assembler::vcvtps2ph_xmm_register(masm, XMM6, XMM7, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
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
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 22]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_F16_C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_f16_c_test_test_info() {
    *ASSEMBLER_X64_TEST_F16_C_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrAssemblerX64TestF16CTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"F16C".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        3191,
                    );
                    t_2.live()
                },
                get_type_id_test_with_isolate_with_internal_isolate_mixin(),
                SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    3191,
                ),
                SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    3191,
                ),
                UniquePtrAssemblerX64TestF16CTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestF16CTest>>(
                        TestFactoryImplVtable::<AssemblerX64TestF16CTest>::new_assembler_x64_test_f16_c_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64TestF16CTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_F16_C_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
        type_info: std::ptr::null(),
        slots: AssemblerX64TestF16CTestVtable {
            destroy: AssemblerX64TestF16CTest::destroy,
            delete: |p0| unsafe {
                AssemblerX64TestF16CTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AssemblerX64TestF16CTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNITest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64AVXVNNITest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vpdpbusd(masm, XMM1, XMM2, XMM3);
        Assembler::vpdpbusd_ymm_register(masm, YMM8, YMM11, YMM9);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        // vpdpbusd xmm1, xmm2, xmm3
        // vpdpbusd ymm8, ymm11, ymm9
        let mut expected: [u8; 10] = [0xc4, 0xe2, 0x69, 0x50, 0xcb, 0xc4, 0x42, 0x25, 0x50, 0xc1];
        check_eq!(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 10]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avxvnni_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64AVXVNNITest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64AVXVNNI".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3218,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3218,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3218,
            ),
            UniquePtrAssemblerX64TestAssemblerX64AVXVNNITest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64AVXVNNITest>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64AVXVNNITest>::new_assembler_x64_test_assembler_x64_avxvnni_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64AVXVNNITest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXVNNITestVtable {
        destroy: AssemblerX64TestAssemblerX64AVXVNNITest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64AVXVNNITest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64AVXVNNITest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI_INT8) {
            return;
        }
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        rt::object!(
            masm = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::vpdpbssd(masm, XMM12, XMM13, XMM14);
        Assembler::vpdpbssd_ymm_register(masm, YMM12, YMM13, YMM14);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm, isolate, &raw mut desc);
        // vpdpbssd xmm12, xmm13, xmm14
        // vpdpbssd ymm12, ymm13, ymm14
        let mut expected: [u8; 10] = [0xc4, 0x42, 0x13, 0x50, 0xe6, 0xc4, 0x42, 0x17, 0x50, 0xe6];
        check_eq!(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 10]>()),
            c"0 == memcmp(expected, desc.buffer, sizeof(expected))"
        );
    }
}

pub static ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_assembler_x64_avxvnniint8_test_test_info() {
    *ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestAssemblerX64AVXVNNIINT8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssemblerX64AVXVNNIINT8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3245,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3245,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3245,
            ),
            UniquePtrAssemblerX64TestAssemblerX64AVXVNNIINT8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestAssemblerX64AVXVNNIINT8Test>>(TestFactoryImplVtable::<AssemblerX64TestAssemblerX64AVXVNNIINT8Test>::new_assembler_x64_test_assembler_x64_avxvnniint8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestAssemblerX64AVXVNNIINT8Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_ASSEMBLER_X64_AVXVNNIINT8_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestAssemblerX64AVXVNNIINT8TestVtable {
        destroy: AssemblerX64TestAssemblerX64AVXVNNIINT8Test::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestAssemblerX64AVXVNNIINT8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestAssemblerX64AVXVNNIINT8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64TestCpuFeaturesProbeImplTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl AssemblerX64TestCpuFeaturesProbeImplTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_assembler_x64_test_cpu_features_probe_impl_test_test_info() {
    *ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAssemblerX64TestCpuFeaturesProbeImplTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CpuFeatures_ProbeImpl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3929,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3929,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3929,
            ),
            UniquePtrAssemblerX64TestCpuFeaturesProbeImplTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AssemblerX64TestCpuFeaturesProbeImplTest>>(TestFactoryImplVtable::<AssemblerX64TestCpuFeaturesProbeImplTest>::new_assembler_x64_test_cpu_features_probe_impl_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64TestCpuFeaturesProbeImplTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const ASSEMBLER_X64_TEST_CPU_FEATURES_PROBE_IMPL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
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
    type_info: std::ptr::null(),
    slots: AssemblerX64TestCpuFeaturesProbeImplTestVtable {
        destroy: AssemblerX64TestCpuFeaturesProbeImplTest::destroy,
        delete: |p0| unsafe {
            AssemblerX64TestCpuFeaturesProbeImplTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AssemblerX64TestCpuFeaturesProbeImplTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
