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
// From test/unittests/assembler/macro-assembler-x64-unittest.cc

use std::ptr;
use crate::include::v8_internal::SMI_TAG_MASK;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::{
    UniquePtrMacroAssemblerX64TestAreAliasedTest, UniquePtrMacroAssemblerX64TestCvtpd2phTest,
    UniquePtrMacroAssemblerX64TestDeoptExitSizeIsFixedTest, UniquePtrMacroAssemblerX64TestEmbeddedObjTest,
    UniquePtrMacroAssemblerX64TestF32x8MaxTest, UniquePtrMacroAssemblerX64TestF32x8MinTest,
    UniquePtrMacroAssemblerX64TestF32x8SplatTest, UniquePtrMacroAssemblerX64TestF64x4MaxTest,
    UniquePtrMacroAssemblerX64TestF64x4MinTest, UniquePtrMacroAssemblerX64TestF64x4SplatTest,
    UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest,
    UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest, UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16STest,
    UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16UTest, UniquePtrMacroAssemblerX64TestI16x16SplatTest,
    UniquePtrMacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test,
    UniquePtrMacroAssemblerX64TestI16x8SConvertF16x8Test, UniquePtrMacroAssemblerX64TestI16x8TruncF16x8UTest,
    UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest,
    UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest, UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8STest,
    UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8UTest, UniquePtrMacroAssemblerX64TestI32x8SConvertF32x8Test,
    UniquePtrMacroAssemblerX64TestI32x8SplatTest, UniquePtrMacroAssemblerX64TestI64x2MulTest,
    UniquePtrMacroAssemblerX64TestI64x2ShrSSignReplication63Test, UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4STest,
    UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4UTest, UniquePtrMacroAssemblerX64TestI64x4MulTest,
    UniquePtrMacroAssemblerX64TestI64x4SplatTest, UniquePtrMacroAssemblerX64TestI8x16ShrSSignReplication7Test,
    UniquePtrMacroAssemblerX64TestI8x32SplatTest, UniquePtrMacroAssemblerX64TestOperandOffsetTest,
    UniquePtrMacroAssemblerX64TestPshufdOptimizationTest, UniquePtrMacroAssemblerX64TestS256SelectTest,
    UniquePtrMacroAssemblerX64TestSIMDMacrosTest, UniquePtrMacroAssemblerX64TestSmiCheckTest,
    UniquePtrMacroAssemblerX64TestSmiCompareTest, UniquePtrMacroAssemblerX64TestSmiIndexTest,
    UniquePtrMacroAssemblerX64TestSmiMoveTest, UniquePtrMacroAssemblerX64TestSmiTagTest,
    UniquePtrMacroAssemblerX64TestSmiTest, UniquePtrMacroAssemblerX64TestTestCheckTest,
    UniquePtrMacroAssemblerX64TestTestHardAbortTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::{
    VectorF32_16, VectorF32_8, VectorF64Array, VectorI16, VectorI8Array32, VectorU16Array, VectorU8Array32,
    VectorUsizeArray12, VectorUsizeArray4, VectorUsizeArray8, vector,
};
use crate::src::base::logging::{check, check_eq, check_lt, unreachable, v8_fatal};
use crate::src::base::macros::{arraysize, bit_cast};
use crate::src::base::strong_alias::CodeObjectRequired;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::SharedMacroAssembler;
use crate::src::codegen::x64::assembler_x64::{Assembler, Condition, Immediate, Operand, ScaleFactor, negate_condition};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    C_ARG_REGS, PTR_COMPR_CAGE_BASE_REGISTER, R10, R13, R14, R8, R9, RAX, RBP, RBX, RCX, RDX, ROOT_REGISTER, RSP,
    Register, SCRATCH_REGISTER, SCRATCH_SIMD256_REG, XMM0, XMM1, XMM10, XMM11, XMM12, XMM13, XMM14, XMM15, XMM2, XMM3,
    XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMMRegister, YMM0, YMM1, YMM2, YMM3, YMM4,
};
use crate::src::common::globals::{
    AllocationHint, AllocationType, DEOPTIMIZE_KIND_COUNT, DOUBLE_SIZE, DeoptimizeKind, FLOAT16_SIZE, FLOAT_SIZE,
    INT_SIZE, MAX_INT, MAX_INT16, MAX_UINT16, MIN_INT, MIN_INT16, SIMD128_SIZE, SIMD256_SIZE, SYSTEM_POINTER_SIZE,
};
use crate::src::copies::base::logging::cmp_ne_impl_register;
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::x64::deoptimizer_x64::{EAGER_DEOPT_EXIT_SIZE, LAZY_DEOPT_EXIT_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCode, GeneratedCodeI16, GeneratedCodeI32Ptr, GeneratedCodeI8, GeneratedCodeIsizePtr, GeneratedCodeUsizePtr,
};
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, HandleScope, Handle_2};
use crate::src::heap::factory::CodeBuilder;
use crate::src::numbers::conversions::double_to_float16;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::utils::allocation::JitPermission;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_heap_object_heap_object;
use crate::test_::unittests::copies::src::utils::utils::{
    multiply_long_i16, multiply_long_i32, multiply_long_isize, multiply_long_u16, multiply_long_u32,
    multiply_long_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolate};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::codegen::register::are_aliased, src::codegen::x64::register_x64::NO_REG};

pub unsafe fn print_code(isolate: Ptr<Isolate>, desc: CodeDesc) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestTestHardAbortTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestTestHardAbortTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestTestHardAbortTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.isolate(),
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
                CodeObjectRequired::new(false),
                buffer.create_view()
            )
        );
        masm.set_root_array_available(false);
        masm.set_abort_hard(true);
        masm.abort(AbortReason::NoReason);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(self.isolate(), desc.p());
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn()>::from_buffer_isolate_void(self.isolate().raw(), buffer.start().raw());
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(if FlagValues::DEBUG_CODE.to_value() {
                            c"abort: no reason".p()
                        } else {
                            Ptr::new(rt::EMPTY.as_ptr())
                        })
                    );
                    !DeathTest::create(
                        c"{ f.Call(); }".p(),
                        t,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                        86,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                GeneratedCode::<unsafe fn()>::call_void(f.p().raw());
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            86,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"TestHardAbort".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 71), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestTestHardAbortTest>(TestFactoryImpl::<MacroAssemblerX64TestTestHardAbortTest>::new_macro_assembler_x64_test_test_hard_abort_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestTestHardAbortTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_TEST_HARD_ABORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestTestHardAbortTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestTestHardAbortTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_TEST_HARD_ABORT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestTestHardAbortTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestTestHardAbortTestVtable {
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
pub struct MacroAssemblerX64TestTestCheckTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestTestCheckTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestTestCheckTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                self.isolate(),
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
                CodeObjectRequired::new(false),
                buffer.create_view()
            )
        );
        masm.set_root_array_available(false);
        masm.set_abort_hard(true);
        // Fail if the first parameter is 17.
        masm.movl::<Register, Immediate>(RAX, Immediate::new(17));
        masm.cmpl::<Register, Register>(RAX, C_ARG_REGS.p()[0]);
        masm.check(Condition::NotEqual, AbortReason::NoReason);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(self.isolate(), desc.p());
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(i32)>::from_buffer_i32_void(self.isolate().raw(), buffer.start().raw());
        GeneratedCode::<unsafe fn(i32)>::call_with_arg_void(f.p().raw(), 0);
        GeneratedCode::<unsafe fn(i32)>::call_with_arg_void(f.p().raw(), 18);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(if FlagValues::DEBUG_CODE.to_value() {
                            c"abort: no reason".p()
                        } else {
                            Ptr::new(rt::EMPTY.as_ptr())
                        })
                    );
                    !DeathTest::create(
                        c"{ f.Call(17); }".p(),
                        t,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                        110,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                GeneratedCode::<unsafe fn(i32)>::call_with_arg_void(f.p().raw(), 17);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            110,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_test_check_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"TestCheck".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    89,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                89,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                89,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestTestCheckTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestTestCheckTest>::new_macro_assembler_x64_test_test_check_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestTestCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestTestCheckTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestTestCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestTestCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestTestCheckTestVtable {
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

pub unsafe fn entry_code(masm: Ptr<MacroAssembler>) {
    // Smi constant register is callee save.
    masm.pushq(ROOT_REGISTER);
    masm.pushq(PTR_COMPR_CAGE_BASE_REGISTER);
    masm.initialize_root_register();
}

pub unsafe fn exit_code(masm: Ptr<MacroAssembler>) {
    masm.popq(PTR_COMPR_CAGE_BASE_REGISTER);
    masm.popq(ROOT_REGISTER);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiTest {
    pub unsafe fn test_body(&self) {
        // clang-format off
        // Check that C++ Smi operations work as expected.
        let mut test_numbers: [isize; 15] = [
            0,
            1,
            -1,
            127,
            128,
            -128,
            -129,
            255,
            256,
            -256,
            -257,
            Smi::MAX_VALUE as isize,
            Smi::MAX_VALUE as isize + 1,
            Smi::MIN_VALUE as isize,
            Smi::MIN_VALUE as isize - 1,
        ];
        // clang-format on
        let test_number_count: i32 = 15;
        for i in 0..test_number_count {
            let number = *test_numbers.p().cast::<isize>().offset(i as isize);
            let is_valid = Smi::is_valid(number);
            let is_in_range = number >= Smi::MIN_VALUE as isize && number <= Smi::MAX_VALUE as isize;
            check_eq!(is_in_range, is_valid, c"is_in_range == is_valid");
            if is_valid {
                let smi_from_intptr = Smi::from_intptr(number);
                if number as i32 as isize == number {
                    // Is a 32-bit int.
                    let smi_from_int = Smi::from_int(number as i32);
                    let _cmp = cmp_eq_impl_smi_smi(smi_from_int, smi_from_intptr);
                    rt::check!(_cmp, v8_fatal, c"smi_from_int == smi_from_intptr");
                }
                let smi_value = smi_from_intptr.value() as isize;
                check_eq!(number, smi_value, c"number == smi_value");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"Smi".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    163,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                163,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                163,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestSmiTest>::new_macro_assembler_x64_test_smi_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestSmiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TEST_VTABLE: rt::Const<(rt::VTable<MacroAssemblerX64TestSmiTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MacroAssemblerX64TestSmiTestVtable {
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

pub unsafe fn test_move_smi(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, id: i32, value: TaggedSmi) {
    masm.movl::<Register, Immediate>(RAX, Immediate::new(id));
    masm.move_smi(RCX, value);
    masm.move_(RDX, value.ptr() as isize);
    Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
}

/// Test that we can move a Smi value literally into a register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiMoveTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiMoveTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiMoveTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler; // Create a pointer for the __ macro.
        entry_code(masm);
        let mut exit = Label::new();
        test_move_smi(masm, exit.p(), 1, Smi::zero());
        test_move_smi(masm, exit.p(), 2, Smi::from_int(127));
        test_move_smi(masm, exit.p(), 3, Smi::from_int(128));
        test_move_smi(masm, exit.p(), 4, Smi::from_int(255));
        test_move_smi(masm, exit.p(), 5, Smi::from_int(256));
        test_move_smi(masm, exit.p(), 6, Smi::from_int(0xFFFF - 1));
        test_move_smi(masm, exit.p(), 7, Smi::from_int(0xFFFF));
        test_move_smi(masm, exit.p(), 8, Smi::from_int(0xFFFF + 1));
        test_move_smi(masm, exit.p(), 9, Smi::from_int(Smi::MAX_VALUE));
        test_move_smi(masm, exit.p(), 10, Smi::from_int(-1));
        test_move_smi(masm, exit.p(), 11, Smi::from_int(-128));
        test_move_smi(masm, exit.p(), 12, Smi::from_int(-129));
        test_move_smi(masm, exit.p(), 13, Smi::from_int(-256));
        test_move_smi(masm, exit.p(), 14, Smi::from_int(-257));
        test_move_smi(masm, exit.p(), 15, Smi::from_int(-0xFFFF + 1));
        test_move_smi(masm, exit.p(), 16, Smi::from_int(-0xFFFF));
        test_move_smi(masm, exit.p(), 17, Smi::from_int(-0xFFFF - 1));
        test_move_smi(masm, exit.p(), 18, Smi::from_int(Smi::MIN_VALUE));
        masm.xorq_register::<Register>(RAX, RAX); // Success.
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_move_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmiMove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    200,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                200,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                200,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiMoveTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestSmiMoveTest>::new_macro_assembler_x64_test_smi_move_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestSmiMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_VTABLE));
        // Test that we can move a Smi value literally into a register.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiMoveTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSmiMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSmiMoveTestVtable {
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

pub unsafe fn test_smi_compare(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, id: i32, x: i32, y: i32) {
    masm.move_smi(RCX, Smi::from_int(x));
    Assembler::movq::<Register, Register>(&*masm, R8, RCX);
    masm.move_smi(RDX, Smi::from_int(y));
    Assembler::movq::<Register, Register>(&*masm, R9, RDX);
    masm.smi_compare(RCX, RDX);
    if x < y {
        masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(1)));
        masm.j(Condition::GreaterEqual, exit, LabelDistance::Far);
    } else if x > y {
        masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(2)));
        masm.j(Condition::LessEqual, exit, LabelDistance::Far);
    } else {
        check_eq!(x, y, c"x == y");
        masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(3)));
        masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    }
    // In this build config we clobber SMIs to stress test consumers, thus
    // smi_compare can actually change unused bits.

    masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(4)));
    Assembler::cmpq::<Register, Register>(&*masm, RCX, R8);
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::cmpq::<Register, Register>(&*masm, RDX, R9);
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    if x != y {
        masm.smi_compare(RDX, RCX);
        if y < x {
            masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(9)));
            masm.j(Condition::GreaterEqual, exit, LabelDistance::Far);
        } else {
            check!(y > x, c"y > x");
            masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(10)));
            masm.j(Condition::LessEqual, exit, LabelDistance::Far);
        }
    } else {
        Assembler::cmpq::<Register, Register>(&*masm, RCX, RCX);
        masm.movl::<Register, Immediate>(RAX, Immediate::new(id.wrapping_add(11)));
        masm.j(Condition::NotEqual, exit, LabelDistance::Far);
        masm.incq::<Register>(RAX);
        Assembler::cmpq::<Register, Register>(&*masm, RCX, R8);
        masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    }
}

/// Test that we can compare smis for equality (and more).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiCompareTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiCompareTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiCompareTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer((2 * AssemblerBase::DEFAULT_BUFFER_SIZE) as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        test_smi_compare(masm, exit.p(), 0x10, 0, 0);
        test_smi_compare(masm, exit.p(), 0x20, 0, 1);
        test_smi_compare(masm, exit.p(), 0x30, 1, 0);
        test_smi_compare(masm, exit.p(), 0x40, 1, 1);
        test_smi_compare(masm, exit.p(), 0x50, 0, -1);
        test_smi_compare(masm, exit.p(), 0x60, -1, 0);
        test_smi_compare(masm, exit.p(), 0x70, -1, -1);
        test_smi_compare(masm, exit.p(), 0x80, 0, Smi::MIN_VALUE);
        test_smi_compare(masm, exit.p(), 0x90, Smi::MIN_VALUE, 0);
        test_smi_compare(masm, exit.p(), 0xA0, 0, Smi::MAX_VALUE);
        test_smi_compare(masm, exit.p(), 0xB0, Smi::MAX_VALUE, 0);
        test_smi_compare(masm, exit.p(), 0xC0, -1, Smi::MIN_VALUE);
        test_smi_compare(masm, exit.p(), 0xD0, Smi::MIN_VALUE, -1);
        test_smi_compare(masm, exit.p(), 0xE0, -1, Smi::MAX_VALUE);
        test_smi_compare(masm, exit.p(), 0xF0, Smi::MAX_VALUE, -1);
        test_smi_compare(masm, exit.p(), 0x100, Smi::MIN_VALUE, Smi::MIN_VALUE);
        test_smi_compare(masm, exit.p(), 0x110, Smi::MIN_VALUE, Smi::MAX_VALUE);
        test_smi_compare(masm, exit.p(), 0x120, Smi::MAX_VALUE, Smi::MIN_VALUE);
        test_smi_compare(masm, exit.p(), 0x130, Smi::MAX_VALUE, Smi::MAX_VALUE);
        masm.xorq_register::<Register>(RAX, RAX); // Success.
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_compare_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"SmiCompare".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 295)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 295), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 295), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiCompareTest>(TestFactoryImpl::<MacroAssemblerX64TestSmiCompareTest>::new_macro_assembler_x64_test_smi_compare_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestSmiCompareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_VTABLE));
        // Test that we can compare smis for equality (and more).
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiCompareTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiCompareTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSmiCompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSmiCompareTestVtable {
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
pub struct MacroAssemblerX64TestSmiTagTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiTagTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiTagTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(1)); // Test number.
        Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(0));
        masm.smi_tag(RCX);
        masm.move_(RDX, Smi::zero().ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(2)); // Test number.
        Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(1024));
        masm.smi_tag(RCX);
        masm.move_(RDX, Smi::from_int(1024).ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(3)); // Test number.
        Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(-1));
        masm.smi_tag(RCX);
        masm.move_(RDX, Smi::from_int(-1).ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(4)); // Test number.
        Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(Smi::MAX_VALUE));
        masm.smi_tag(RCX);
        masm.move_(RDX, Smi::from_int(Smi::MAX_VALUE).ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(5)); // Test number.
        Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(Smi::MIN_VALUE));
        masm.smi_tag(RCX);
        masm.move_(RDX, Smi::from_int(Smi::MIN_VALUE).ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(&*masm, RCX, RDX);
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        // Different target registers. Make sure to check that using register rcx
        // is okay even though that is also the src register in the calls to SmiTag.
        let mut targets: [Register; 2] = [R8, RCX];
        let mut i: usize = 0;
        while i < arraysize!(targets) {
            let target = *targets.p().cast::<Register>().add(i);
            let _cmp = cmp_ne_impl_register(RAX, target);
            rt::check!(_cmp, v8_fatal, c"rax != target");
            let _cmp = cmp_ne_impl_register(RDX, target);
            rt::check!(_cmp, v8_fatal, c"rdx != target");
            Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(6)); // Test number.
            Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(0));
            masm.smi_tag_with_src(target, RCX);
            masm.move_(RDX, Smi::zero().ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(&*masm, target, RDX);
            masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(7)); // Test number.
            Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(1024));
            masm.smi_tag_with_src(target, RCX);
            masm.move_(RDX, Smi::from_int(1024).ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(&*masm, target, RDX);
            masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(8)); // Test number.
            Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(-1));
            masm.smi_tag_with_src(target, RCX);
            masm.move_(RDX, Smi::from_int(-1).ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(&*masm, target, RDX);
            masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(9)); // Test number.
            Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(Smi::MAX_VALUE));
            masm.smi_tag_with_src(target, RCX);
            masm.move_(RDX, Smi::from_int(Smi::MAX_VALUE).ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(&*masm, target, RDX);
            masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(&*masm, RAX, Immediate::new(10)); // Test number.
            Assembler::movq::<Register, Immediate>(&*masm, RCX, Immediate::new(Smi::MIN_VALUE));
            masm.smi_tag_with_src(target, RCX);
            masm.move_(RDX, Smi::from_int(Smi::MIN_VALUE).ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(&*masm, target, RDX);
            masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
            i += 1;
        }
        masm.xorq_register::<Register>(RAX, RAX); // Success.
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_tag_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmiTag".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    340,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                340,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                340,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiTagTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestSmiTagTest>::new_macro_assembler_x64_test_smi_tag_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestSmiTagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiTagTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiTagTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSmiTagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSmiTagTestVtable {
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
pub struct MacroAssemblerX64TestSmiCheckTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiCheckTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiCheckTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let mut cond = Condition::Overflow;
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1)); // Test number.
        // CheckSmi

        masm.movl::<Register, Immediate>(RCX, Immediate::new(0));
        masm.smi_tag(RCX);
        cond = masm.check_smi(RCX);
        masm.j(negate_condition(cond), exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.xorq_register::<Immediate>(RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = masm.check_smi(RCX);
        masm.j(cond, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Immediate>(RCX, Immediate::new(-1));
        masm.smi_tag(RCX);
        cond = masm.check_smi(RCX);
        masm.j(negate_condition(cond), exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.xorq_register::<Immediate>(RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = masm.check_smi(RCX);
        masm.j(cond, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Immediate>(RCX, Immediate::new(Smi::MAX_VALUE));
        masm.smi_tag(RCX);
        cond = masm.check_smi(RCX);
        masm.j(negate_condition(cond), exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.xorq_register::<Immediate>(RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = masm.check_smi(RCX);
        masm.j(cond, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Immediate>(RCX, Immediate::new(Smi::MIN_VALUE));
        masm.smi_tag(RCX);
        cond = masm.check_smi(RCX);
        masm.j(negate_condition(cond), exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.xorq_register::<Immediate>(RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = masm.check_smi(RCX);
        masm.j(cond, exit.p(), LabelDistance::Far);
        // Success
        masm.xorq_register::<Register>(RAX, RAX);
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_check_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmiCheck".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    444,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                444,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                444,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiCheckTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestSmiCheckTest>::new_macro_assembler_x64_test_smi_check_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestSmiCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiCheckTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiCheckTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSmiCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSmiCheckTestVtable {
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

pub unsafe fn test_smi_index(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, id: i32, x: i32) {
    masm.movl::<Register, Immediate>(RAX, Immediate::new(id));
    for i in 0..8i32 {
        masm.move_smi(RCX, Smi::from_int(x));
        let mut index = masm.smi_to_index(RDX, RCX, i);
        check!(index.reg.eq(RCX.base) || index.reg.eq(RDX.base), c"index.reg == rcx || index.reg == rdx");
        masm.shlq_register(index.reg, Immediate::new(index.scale as i32));
        masm.move_(R8, (x as isize) << i);
        Assembler::cmpq::<Register, Register>(&*masm, index.reg, R8);
        masm.j(Condition::NotEqual, exit, LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.move_smi(RCX, Smi::from_int(x));
        index = masm.smi_to_index(RCX, RCX, i);
        check!(index.reg.eq(RCX.base), c"index.reg == rcx");
        masm.shlq_register(RCX, Immediate::new(index.scale as i32));
        masm.move_(R8, (x as isize) << i);
        Assembler::cmpq::<Register, Register>(&*masm, RCX, R8);
        masm.j(Condition::NotEqual, exit, LabelDistance::Far);
        masm.incq::<Register>(RAX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestEmbeddedObjTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestEmbeddedObjTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestEmbeddedObjTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.compact_on_every_full_gc.set(true);
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let old_array = Handle_2::<HeapObject>::from_handle(isolate.factory().new_fixed_array(
            2000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let my_array = Handle_2::<HeapObject>::from_handle(isolate.factory().new_fixed_array(
            1000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        masm.move_heap_object(RCX, my_array, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
        masm.move_heap_object(RAX, old_array, RelocInfoMode::FULL_EMBEDDED_OBJECT);
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
            <DirectHandle<Code>>::from_handle(t.build())
        };
        let mut f =
            GeneratedCode::<unsafe fn() -> usize>::from_address_usize_isolate(isolate.raw(), code.instruction_start());
        let result = TaggedObject::with_usize(GeneratedCode::<unsafe fn() -> usize>::call_usize(f.p().raw()));
        check_eq!(old_array.ptr(), result.ptr(), c"old_array->ptr() == result.ptr()");
        // Collect garbage to ensure reloc info can be walked by the heap.
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        // Test the user-facing reloc interface.
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        rt::local!(it = RelocIterator::construct_with_code(code.deref(), mode_mask));
        while !it.done() {
            let mode = it.rinfo().rmode();
            if RelocInfo::is_compressed_embedded_object(mode) {
                let _cmp =
                    cmp_eq_impl_heap_object_heap_object(my_array.deref_heap_object(), it.rinfo().target_object());
                rt::check!(_cmp, v8_fatal, c"*my_array == it.rinfo()->target_object()");
            } else {
                check!(RelocInfo::is_full_embedded_object(mode), c"RelocInfo::IsFullEmbeddedObject(mode)");
                let _cmp =
                    cmp_eq_impl_heap_object_heap_object(old_array.deref_heap_object(), it.rinfo().target_object());
                rt::check!(_cmp, v8_fatal, c"*old_array == it.rinfo()->target_object()");
            }
            it.next();
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_embedded_obj_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"EmbeddedObj".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 542)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 542), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 542), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestEmbeddedObjTest>(TestFactoryImpl::<MacroAssemblerX64TestEmbeddedObjTest>::new_macro_assembler_x64_test_embedded_obj_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestEmbeddedObjTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestEmbeddedObjTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestEmbeddedObjTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestEmbeddedObjTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestEmbeddedObjTestVtable {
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
pub struct MacroAssemblerX64TestSmiIndexTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSmiIndexTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSmiIndexTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer((2 * AssemblerBase::DEFAULT_BUFFER_SIZE) as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        test_smi_index(masm, exit.p(), 0x10, 0);
        test_smi_index(masm, exit.p(), 0x20, 1);
        test_smi_index(masm, exit.p(), 0x30, 100);
        test_smi_index(masm, exit.p(), 0x40, 1000);
        test_smi_index(masm, exit.p(), 0x50, Smi::MAX_VALUE);
        masm.xorq_register::<Register>(RAX, RAX); // Success.
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_index_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmiIndex".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    595,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                595,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                595,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSmiIndexTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestSmiIndexTest>::new_macro_assembler_x64_test_smi_index_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestSmiIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiIndexTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSmiIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSmiIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSmiIndexTestVtable {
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
pub struct MacroAssemblerX64TestOperandOffsetTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestOperandOffsetTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestOperandOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::local!(data, [u32; 256]);
        for i in 0..256u32 {
            *data.cast::<u32>().offset(i as isize).m() = i * 0x01010101;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let mut exit = Label::new();
        entry_code(masm);
        masm.pushq(R13);
        masm.pushq(R14);
        masm.pushq(RBX);
        masm.pushq(RBP);
        masm.pushq_immediate(Immediate::new(0x100)); // <-- rbp
        Assembler::movq::<Register, Register>(&*masm, RBP, RSP);
        masm.pushq_immediate(Immediate::new(0x101));
        masm.pushq_immediate(Immediate::new(0x102));
        masm.pushq_immediate(Immediate::new(0x103));
        masm.pushq_immediate(Immediate::new(0x104));
        masm.pushq_immediate(Immediate::new(0x105)); // <-- rbx
        masm.pushq_immediate(Immediate::new(0x106));
        masm.pushq_immediate(Immediate::new(0x107));
        masm.pushq_immediate(Immediate::new(0x108));
        masm.pushq_immediate(Immediate::new(0x109)); // <-- rsp
        // rbp = rsp[9]
        // r15 = rsp[3]
        // rbx = rsp[5]
        // r13 = rsp[7]
        masm.leaq(R14, {
            rt::local!(v = Operand::construct(RSP, 3 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.leaq(R13, {
            rt::local!(v = Operand::construct(RBP, -3 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.leaq(RBX, {
            rt::local!(v = Operand::construct(RBP, -5 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.movl::<Register, Immediate>(RCX, Immediate::new(2));
        masm.move_usize(R8, data[128].p().raw() as usize, RelocInfoMode::NO_INFO);
        masm.movl::<Register, Immediate>(RAX, Immediate::new(1));
        rt::local!(sp0 = Operand::construct(RSP, 0));
        // Test 1.
        masm.movl::<Register, Operand>(RDX, *sp0); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x109));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Test 2.
        // Zero to non-zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp0, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x107));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(sp2 = Operand::construct(RSP, 2 * SYSTEM_POINTER_SIZE));
        // Test 3.
        masm.movl::<Register, Operand>(RDX, *sp2); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x107));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x105));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Non-zero to zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x109));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(
            sp2c2 = Operand::construct_with_index(
                RSP,
                RCX,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                2 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 6.
        masm.movl::<Register, Operand>(RDX, *sp2c2); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x105));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2c2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x103));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Non-zero to zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2c2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x107));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(bp0 = Operand::construct(RBP, 0));
        // Test 9.
        masm.movl::<Register, Operand>(RDX, *bp0); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x100));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Zero to non-zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp0, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x102));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(bp2 = Operand::construct(RBP, -2 * SYSTEM_POINTER_SIZE));
        // Test 11.
        masm.movl::<Register, Operand>(RDX, *bp2); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x102));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Non-zero to zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x100));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x104));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(
            bp2c4 = Operand::construct_with_index(
                RBP,
                RCX,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                -4 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 14:
        masm.movl::<Register, Operand>(RDX, *bp2c4); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x102));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2c4, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x100));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2c4, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x104));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(bx0 = Operand::construct(RBX, 0));
        // Test 17.
        masm.movl::<Register, Operand>(RDX, *bx0); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x105));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx0, 5 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x100));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx0, -4 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x109));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(bx2 = Operand::construct(RBX, 2 * SYSTEM_POINTER_SIZE));
        // Test 20.
        masm.movl::<Register, Operand>(RDX, *bx2); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x103));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x101));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Non-zero to zero displacement.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x105));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(
            bx2c2 = Operand::construct_with_index(
                RBX,
                RCX,
                ScaleFactor::TIMES_SYSTEM_POINTER_SIZE,
                -2 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 23.
        masm.movl::<Register, Operand>(RDX, *bx2c2); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x105));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2c2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x103));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2c2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x107));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(r80 = Operand::construct(R8, 0));
        // Test 26.
        masm.movl::<Register, Operand>(RDX, *r80); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2139062144));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x78787878));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2004318072));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -64 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x40404040));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 64 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1061109568));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(r88 = Operand::construct(R8, 8 * INT_SIZE));
        // Test 31.
        masm.movl::<Register, Operand>(RDX, *r88); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2004318072));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, -8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2139062144));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, 8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1869574000));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, -64 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x48484848));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, 64 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-926365496));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        rt::local!(r864 = Operand::construct(R8, 64 * INT_SIZE));
        // Test 36.
        masm.movl::<Register, Operand>(RDX, *r864); // Sanity check.
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1061109568));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1195853640));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 8 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-926365496));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -64 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2139062144));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 32 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-522133280));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // 32-bit offset to 8-bit offset.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -60 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2071690108));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 60 * INT_SIZE));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-50529028));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Test unaligned offsets.

        // Test 43.
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 2));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2122219392));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -2));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-2139062401));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 126));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1600086113));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -126));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x61616060));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 254));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(-1061109825));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        masm.movl::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -254));
            *v
        });
        masm.cmpl::<Register, Immediate>(RDX, Immediate::new(0x41414040));
        masm.j(Condition::NotEqual, exit.p(), LabelDistance::Far);
        masm.incq::<Register>(RAX);
        // Success.

        masm.movl::<Register, Immediate>(RAX, Immediate::new(0));
        masm.bind(exit.p());
        masm.leaq(RSP, {
            rt::local!(v = Operand::construct(RBP, SYSTEM_POINTER_SIZE));
            *v
        });
        masm.popq(RBP);
        masm.popq(RBX);
        masm.popq(R14);
        masm.popq(R13);
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_operand_offset_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"OperandOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 626)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 626), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 626), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestOperandOffsetTest>(TestFactoryImpl::<MacroAssemblerX64TestOperandOffsetTest>::new_macro_assembler_x64_test_operand_offset_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestOperandOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestOperandOffsetTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestOperandOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestOperandOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestOperandOffsetTestVtable {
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

pub unsafe fn test_float16x8_abs(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    masm.movups::<XMMRegister, Operand>(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.absph(XMM0, XMM0, SCRATCH_REGISTER);
    masm.movups::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(x)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(y)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(z)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(w)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(a)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(b)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(c)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(d)) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float16x8_neg(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    masm.movw_operand(
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    masm.movups::<XMMRegister, Operand>(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.negph(XMM0, XMM0, SCRATCH_REGISTER);
    masm.movups::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-x) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-y) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-z) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-w) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-a) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-b) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-c) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    Assembler::movq::<Register, Immediate>(
        &*masm,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-d) as i32),
    );
    masm.cmpw_register_operand(SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float32x4_abs(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, x: f32, y: f32, z: f32, w: f32) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    masm.move_xmm_register(XMM1, x);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register(XMM2, y);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register(XMM3, z);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register(XMM4, w);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    masm.movups::<XMMRegister, Operand>(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.absps(XMM0, XMM0, SCRATCH_REGISTER);
    masm.movups::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM1, rt::math::fabsf(x));
    masm.ucomiss::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM2, rt::math::fabsf(y));
    masm.ucomiss::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM3, rt::math::fabsf(z));
    masm.ucomiss::<Operand>(XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM4, rt::math::fabsf(w));
    masm.ucomiss::<Operand>(XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float32x4_neg(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, x: f32, y: f32, z: f32, w: f32) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    masm.move_xmm_register(XMM1, x);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register(XMM2, y);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register(XMM3, z);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register(XMM4, w);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    masm.movups::<XMMRegister, Operand>(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::negps(&*masm, XMM0, XMM0, SCRATCH_REGISTER);
    masm.movups::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM1, -x);
    masm.ucomiss::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM2, -y);
    masm.ucomiss::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM3, -z);
    masm.ucomiss::<Operand>(XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM4, -w);
    masm.ucomiss::<Operand>(XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x2_abs(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, x: f64, y: f64) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    masm.move_xmm_register_f64(XMM1, x);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register_f64(XMM2, y);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    masm.movupd(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.abspd(XMM0, XMM0, SCRATCH_REGISTER);
    masm.movupd_operand(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM1, rt::math::fabs(x));
    masm.ucomisd::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, rt::math::fabs(y));
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x2_neg(masm: Ptr<MacroAssembler>, exit: Ptr<Label>, x: f64, y: f64) {
    masm.allocate_stack_space_i32(SIMD128_SIZE);
    masm.move_xmm_register_f64(XMM1, x);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register_f64(XMM2, y);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    masm.movupd(XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::negpd(&*masm, XMM0, XMM0, SCRATCH_REGISTER);
    masm.movupd_operand(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM1, -x);
    masm.ucomisd::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -y);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x4_neg_no_dst_same_as_src(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    masm.allocate_stack_space_i32(SIMD256_SIZE);
    masm.move_xmm_register_f64(XMM1, x);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register_f64(XMM2, y);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register_f64(XMM3, z);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register_f64(XMM4, w);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
            *v
        },
        XMM4,
    );
    masm.vmovupd_ymm_register(YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.negpd(YMM1, YMM0, SCRATCH_SIMD256_REG);
    masm.vmovupd_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM1,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM1, -x);
    masm.ucomisd::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -y);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -z);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -w);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float64x4_neg_dst_same_as_src(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    masm.allocate_stack_space_i32(SIMD256_SIZE);
    masm.move_xmm_register_f64(XMM1, x);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register_f64(XMM2, y);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register_f64(XMM3, z);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register_f64(XMM4, w);
    masm.movsd::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
            *v
        },
        XMM4,
    );
    masm.vmovupd_ymm_register(YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.negpd(YMM0, YMM0, SCRATCH_SIMD256_REG);
    masm.vmovupd_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM1, -x);
    masm.ucomisd::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -y);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -z);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register_f64(XMM2, -w);
    masm.ucomisd::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float32x8_neg_no_dst_same_as_src(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    masm.allocate_stack_space_i32(SIMD256_SIZE);
    masm.move_xmm_register(XMM1, x);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register(XMM2, y);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register(XMM3, z);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register(XMM4, w);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    masm.move_xmm_register(XMM5, a);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
            *v
        },
        XMM5,
    );
    masm.move_xmm_register(XMM6, b);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
            *v
        },
        XMM6,
    );
    masm.move_xmm_register(XMM7, c);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
            *v
        },
        XMM7,
    );
    masm.move_xmm_register(XMM8, d);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
            *v
        },
        XMM8,
    );
    masm.vmovups_ymm_register_operand(YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.negps(YMM1, YMM0, SCRATCH_SIMD256_REG);
    masm.vmovups_operand_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM1,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM1, -x);
    masm.ucomiss::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM2, -y);
    masm.ucomiss::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM3, -z);
    masm.ucomiss::<Operand>(XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM4, -w);
    masm.ucomiss::<Operand>(XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM5, -a);
    masm.ucomiss::<Operand>(XMM5, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM6, -b);
    masm.ucomiss::<Operand>(XMM6, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM7, -c);
    masm.ucomiss::<Operand>(XMM7, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM8, -d);
    masm.ucomiss::<Operand>(XMM8, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float32x8_neg_dst_same_as_src(
    masm: Ptr<MacroAssembler>,
    exit: Ptr<Label>,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    masm.allocate_stack_space_i32(SIMD256_SIZE);
    masm.move_xmm_register(XMM1, x);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    masm.move_xmm_register(XMM2, y);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    masm.move_xmm_register(XMM3, z);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    masm.move_xmm_register(XMM4, w);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    masm.move_xmm_register(XMM5, a);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
            *v
        },
        XMM5,
    );
    masm.move_xmm_register(XMM6, b);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
            *v
        },
        XMM6,
    );
    masm.move_xmm_register(XMM7, c);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
            *v
        },
        XMM7,
    );
    masm.move_xmm_register(XMM8, d);
    masm.movss::<Operand, XMMRegister>(
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
            *v
        },
        XMM8,
    );
    masm.vmovups_ymm_register_operand(YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    masm.negps(YMM0, YMM0, SCRATCH_SIMD256_REG);
    masm.vmovups_operand_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM0,
    );
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM1, -x);
    masm.ucomiss::<Operand>(XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM2, -y);
    masm.ucomiss::<Operand>(XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM3, -z);
    masm.ucomiss::<Operand>(XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM4, -w);
    masm.ucomiss::<Operand>(XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM5, -a);
    masm.ucomiss::<Operand>(XMM5, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM6, -b);
    masm.ucomiss::<Operand>(XMM6, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM7, -c);
    masm.ucomiss::<Operand>(XMM7, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.incq::<Register>(RAX);
    masm.move_xmm_register(XMM8, -d);
    masm.ucomiss::<Operand>(XMM8, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
        *v
    });
    masm.j(Condition::NotEqual, exit, LabelDistance::Far);
    masm.addq::<Register, Immediate>(RSP, Immediate::new(SIMD256_SIZE));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSIMDMacrosTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestSIMDMacrosTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestSIMDMacrosTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let nan: f32 = f32::NAN;
        let inf: f32 = f32::INFINITY;
        masm.xorq_register::<Register>(RAX, RAX);
        test_float16x8_abs(
            masm,
            exit.p(),
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        test_float16x8_neg(
            masm,
            exit.p(),
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        test_float32x4_abs(masm, exit.p(), 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        test_float32x4_neg(masm, exit.p(), 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        test_float64x2_abs(masm, exit.p(), 1.75, -1.75);
        test_float64x2_neg(masm, exit.p(), 1.75, -1.75);
        // There are two different paths in codegen, depend on the equality of dst and
        // src register.
        test_float64x4_neg_dst_same_as_src(masm, exit.p(), 1.75, -1.75, 0.5, -0.5);
        test_float64x4_neg_no_dst_same_as_src(masm, exit.p(), 1.75, -1.75, 0.5, -0.5);
        test_float32x8_neg_dst_same_as_src(
            masm,
            exit.p(),
            1.75f64 as f32,
            -1.75f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        test_float32x8_neg_no_dst_same_as_src(
            masm,
            exit.p(),
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        masm.xorq_register::<Register>(RAX, RAX); // Success.
        masm.bind(exit.p());
        exit_code(masm);
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(isolate, desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn() -> i32>::from_buffer_isolate_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let result = GeneratedCode::<unsafe fn() -> i32>::call_i32(f.p().raw());
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_simd_macros_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"SIMDMacros".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1288)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1288), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1288), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestSIMDMacrosTest>(TestFactoryImpl::<MacroAssemblerX64TestSIMDMacrosTest>::new_macro_assembler_x64_test_simd_macros_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestSIMDMacrosTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSIMDMacrosTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestSIMDMacrosTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestSIMDMacrosTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestSIMDMacrosTestVtable {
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

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestS256SelectTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestS256SelectTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestS256SelectTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let mask = YMM1;
        let src1 = YMM2;
        let src2 = YMM3;
        let tmp = YMM4;
        // Load src1, src2, mask
        masm.vmovdqu_ymm_register(src1, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(src2, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.vmovdqu_ymm_register(mask, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        });
        // Bitselect
        masm.s256_select(dst, mask, src1, src2, tmp);
        // Store result
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[3], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCodeUsizePtr::from_buffer_usize_ptr_usize(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        rt::scoped!(
            VectorUsizeArray12,
            test_cases = VectorUsizeArray12::from_initializer_list(initializer_list::of(&[
                array::<usize, 12> {
                    __elems: [
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0x00112345F00FFFFF,
                        0x10112021BBAABBAA,
                        0,
                        0
                    ]
                },
                array::<usize, 12> {
                    __elems: [
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0xBBBBBBBBBBBBBBBB,
                        0x1111111111111111,
                        0x1111111111111111,
                        0x0123456789ABCDEF,
                        0xFEDCBA9876543210
                    ]
                },
                array::<usize, 12> {
                    __elems: [
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0xAAAAAAAAAAAAAAAA,
                        0x5555555555555555,
                        0x5555555555555555,
                        0x5555555555555555,
                        0x5555555555555555,
                        0x0123456789ABCDEF,
                        0xFEDCBA9876543210,
                        0x55555555AAAAAAAA,
                        0x00000000FFFFFFFF
                    ]
                },
                array::<usize, 12> {
                    __elems: [
                        0x499602D2499602D2,
                        0x499602D2499602D2,
                        0x1234567812345678,
                        0x1234567812345678,
                        0xB669FD2EB669FD2E,
                        0xB669FD2EB669FD2E,
                        0x90ABCDEF90ABCDEF,
                        0x90ABCDEF90ABCDEF,
                        0xCDEFCDEFCDEFCDEF,
                        0xCDEFCDEFCDEFCDEF,
                        0xCDEFCDEFCDEFCDEF,
                        0xCDEFCDEFCDEFCDEF
                    ]
                }
            ]))
        );
        let mut v1 = rt::room!([usize; 4]);
        let mut v2 = rt::room!([usize; 4]);
        let mut c = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            v1[0] = *arr.index(0);
            v1[1] = *arr.index(1);
            v1[2] = *arr.index(2);
            v1[3] = *arr.index(3);
            v2[0] = *arr.index(4);
            v2[1] = *arr.index(5);
            v2[2] = *arr.index(6);
            v2[3] = *arr.index(7);
            c[0] = *arr.index(8);
            c[1] = *arr.index(9);
            c[2] = *arr.index(10);
            c[3] = *arr.index(11);
            GeneratedCodeUsizePtr::call_with_4_args_4(
                f.p().raw(),
                v1.p().raw() as *mut usize,
                v2.p().raw() as *mut usize,
                c.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            for i in 0..4i32 {
                check_eq!(
                    *output.p().cast::<usize>().offset(i as isize),
                    (*v1.p().cast::<usize>().offset(i as isize) & *c.p().cast::<usize>().offset(i as isize))
                        | (*v2.p().cast::<usize>().offset(i as isize) & !*c.p().cast::<usize>().offset(i as isize)),
                    c"output[i] == (v1[i] & c[i]) | (v2[i] & ~c[i])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_s256_select_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"S256Select".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1333)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1333), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1333), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestS256SelectTest>(TestFactoryImpl::<MacroAssemblerX64TestS256SelectTest>::new_macro_assembler_x64_test_s256_select_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestS256SelectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_VTABLE));
        // Test the pre-AVX10 path.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestS256SelectTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestS256SelectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestS256SelectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestS256SelectTestVtable {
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
pub struct MacroAssemblerX64TestAreAliasedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestAreAliasedTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestAreAliasedTest {
    pub unsafe fn test_body(&self) {
        // DCHECK(!are_aliased(rax));
        // DCHECK(!are_aliased(rax, no_reg));
        rt::dcheck!(!are_aliased(NO_REG, RAX, NO_REG));
        // DCHECK(are_aliased(rax, rax));
        // DCHECK(!are_aliased(no_reg, no_reg));
        // DCHECK(!are_aliased(rax, rbx, rcx, rdx, no_reg));
        // DCHECK(are_aliased(rax, rbx, rcx, rdx, rax, no_reg));
        // no_regs are allowed in
        // DCHECK(!are_aliased(rax, no_reg, rbx, no_reg, rcx, no_reg, rdx, no_reg));
        // DCHECK(are_aliased(rax, no_reg, rbx, no_reg, rcx, no_reg, rdx, rax, no_reg));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_are_aliased_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"AreAliased".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1646)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1646), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1646), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestAreAliasedTest>(TestFactoryImpl::<MacroAssemblerX64TestAreAliasedTest>::new_macro_assembler_x64_test_are_aliased_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestAreAliasedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestAreAliasedTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestAreAliasedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestAreAliasedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestAreAliasedTestVtable {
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
pub struct MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestDeoptExitSizeIsFixedTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
        for i in 0..DEOPTIMIZE_KIND_COUNT {
            let kind = DeoptimizeKind::from_raw(i as u8);
            let mut before_exit = Label::new();
            masm.bind(before_exit.p());
            if matches!(kind, DeoptimizeKind::Lazy) {
                masm.code_entry();
            }
            let target = Deoptimizer::get_deoptimization_entry(kind);
            masm.call_for_deoptimization(target, 42, before_exit.p(), kind, before_exit.p(), Ptr::null());
            let _cmp = masm.size_of_code_generated_since(before_exit.p())
                == if matches!(kind, DeoptimizeKind::Lazy) {
                    *LAZY_DEOPT_EXIT_SIZE.p()
                } else {
                    *EAGER_DEOPT_EXIT_SIZE.p()
                };
            rt::check!(_cmp, v8_fatal, c"masm.SizeOfCodeGeneratedSince(&before_exit) == kind == DeoptimizeKind::kLazy ? Deoptimizer::kLazyDeoptExitSize : Deoptimizer::kEagerDeoptExitSize");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_deopt_exit_size_is_fixed_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptExitSizeIsFixed".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1662)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1662), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1662), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestDeoptExitSizeIsFixedTest>(TestFactoryImpl::<MacroAssemblerX64TestDeoptExitSizeIsFixedTest>::new_macro_assembler_x64_test_deopt_exit_size_is_fixed_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestDeoptExitSizeIsFixedTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestDeoptExitSizeIsFixedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestDeoptExitSizeIsFixedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestDeoptExitSizeIsFixedTestVtable {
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

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x2MulTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x2MulTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x2MulTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = XMM0;
        let lhs = XMM1;
        let rhs = XMM2;
        let tmp1 = XMM3;
        let tmp2 = XMM4;
        // Load array
        Assembler::movdqu_xmm_register(&*masm, lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        Assembler::movdqu_xmm_register(&*masm, rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.i64x2_mul_pre_avx10(dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f =
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
                TestWithIsolate::i_isolate(self).raw(),
                buffer.start().raw(),
            );
        let uint64_max: usize = usize::MAX;
        rt::scoped!(
            VectorUsizeArray4,
            test_cases = VectorUsizeArray4::from_initializer_list(initializer_list::of(&[
                array::<usize, 4> { __elems: [1, 2, 3, 4] },
                array::<usize, 4> { __elems: [324, 25, 124, 62346] },
                array::<usize, 4> { __elems: [345, 263, 2346, 3468] },
                array::<usize, 4> { __elems: [0, 0, 0, 0] },
                array::<usize, 4> { __elems: [uint64_max, uint64_max, uint64_max, uint64_max] }
            ]))
        );
        let mut left = rt::room!([usize; 2]);
        let mut right = rt::room!([usize; 2]);
        let mut output = rt::room!([usize; 2]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            left[0] = *arr.index(0);
            left[1] = *arr.index(1);
            right[0] = *arr.index(2);
            right[1] = *arr.index(3);
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            check_eq!(output[0], left[0].wrapping_mul(right[0]), c"output[0] == left[0] * right[0]");
            check_eq!(output[1], left[1].wrapping_mul(right[1]), c"output[1] == left[1] * right[1]");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x2_mul_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"I64x2Mul".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1688,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1688,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1688,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x2MulTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestI64x2MulTest>::new_macro_assembler_x64_test_i64x2_mul_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestI64x2MulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_VTABLE));
        // Test the pre-AVX10 path.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x2MulTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI64x2MulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x2MulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x2MulTestVtable {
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

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4MulTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x4MulTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x4MulTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp1 = YMM3;
        let tmp2 = YMM4;
        // Load array
        masm.vmovdqu_ymm_register(lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.i64x4_mul(dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f =
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
                TestWithIsolate::i_isolate(self).raw(),
                buffer.start().raw(),
            );
        let uint64_max: usize = usize::MAX;
        rt::scoped!(
            VectorUsizeArray8,
            test_cases = VectorUsizeArray8::from_initializer_list(initializer_list::of(&[
                array::<usize, 8> { __elems: [1, 2, 3, 4, 5, 6, 7, 8] },
                array::<usize, 8> { __elems: [324, 25, 124, 62346, 2356, 236, 12534, 6346] },
                array::<usize, 8> { __elems: [345, 263, 2346, 3468, 2346, 1264, 236, 236] },
                array::<usize, 8> { __elems: [0, 0, 0, 0, 0, 0, 0, 0] },
                array::<usize, 8> {
                    __elems: [
                        uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max
                    ]
                }
            ]))
        );
        let mut left = rt::room!([usize; 4]);
        let mut right = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            left[0] = *arr.index(0);
            left[1] = *arr.index(1);
            left[2] = *arr.index(2);
            left[3] = *arr.index(3);
            right[0] = *arr.index(4);
            right[1] = *arr.index(5);
            right[2] = *arr.index(6);
            right[3] = *arr.index(7);
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            check_eq!(output[0], left[0].wrapping_mul(right[0]), c"output[0] == left[0] * right[0]");
            check_eq!(output[1], left[1].wrapping_mul(right[1]), c"output[1] == left[1] * right[1]");
            check_eq!(output[2], left[2].wrapping_mul(right[2]), c"output[2] == left[2] * right[2]");
            check_eq!(output[3], left[3].wrapping_mul(right[3]), c"output[3] == left[3] * right[3]");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_mul_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"I64x4Mul".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1746,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1746,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1746,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x4MulTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestI64x4MulTest>::new_macro_assembler_x64_test_i64x4_mul_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestI64x4MulTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_VTABLE));
        // Test the pre-AVX10 path.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4MulTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI64x4MulTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x4MulTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x4MulTestVtable {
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
pub struct MacroAssemblerX64TestI8x32SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI8x32SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI8x32SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.i8x32_splat_register(YMM0, C_ARG_REGS.p()[0]);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            YMM0,
        );
        masm.i8x32_splat(YMM0, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f = GeneratedCodeI8::from_buffer_i8(TestWithIsolate::i_isolate(self).raw(), buffer.start().raw());
        let range = ValueHelper::int8_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = input.p();
            rt::local!(output1, [i8; 32]);
            rt::local!(output2, [i8; 32]);
            GeneratedCodeI8::call_i8_2(
                f.p().raw(),
                input,
                input_addr.raw(),
                output1.raw() as *mut i8,
                output2.raw() as *mut i8,
            );
            for i in 0..32i32 {
                let _cmp = input == *output1.cast::<i8>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = input == *output2.cast::<i8>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i8x32_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I8x32Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1861)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1861), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1861), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI8x32SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestI8x32SplatTest>::new_macro_assembler_x64_test_i8x32_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI8x32SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI8x32SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI8x32SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI8x32SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI8x32SplatTestVtable {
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
pub struct MacroAssemblerX64TestI16x16SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x16SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x16SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.i16x16_splat_register(YMM0, C_ARG_REGS.p()[0]);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            YMM0,
        );
        masm.i16x16_splat(YMM0, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f = GeneratedCodeI16::from_buffer_i16(TestWithIsolate::i_isolate(self).raw(), buffer.start().raw());
        let range = ValueHelper::int16_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = input.p();
            rt::local!(output1, [i16; 16]);
            rt::local!(output2, [i16; 16]);
            GeneratedCodeI16::call_i16_2(
                f.p().raw(),
                input,
                input_addr.raw(),
                output1.raw() as *mut i16,
                output2.raw() as *mut i16,
            );
            for i in 0..16i32 {
                let _cmp = input == *output1.cast::<i16>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = input == *output2.cast::<i16>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x16Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1862)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1862), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1862), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x16SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestI16x16SplatTest>::new_macro_assembler_x64_test_i16x16_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x16SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI16x16SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x16SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x16SplatTestVtable {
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
pub struct MacroAssemblerX64TestI32x8SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.i32x8_splat_register(YMM0, C_ARG_REGS.p()[0]);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            YMM0,
        );
        masm.i32x8_splat(YMM0, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f =
            GeneratedCodeI32Ptr::from_buffer_i32_i32_i32(TestWithIsolate::i_isolate(self).raw(), buffer.start().raw());
        let range = ValueHelper::int32_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = input.p();
            rt::local!(output1, [i32; 8]);
            rt::local!(output2, [i32; 8]);
            GeneratedCodeI32Ptr::call_i32_i32_ptr(
                f.p().raw(),
                input,
                input_addr.raw(),
                output1.raw() as *mut i32,
                output2.raw() as *mut i32,
            );
            for i in 0..8i32 {
                let _cmp = input == *output1.cast::<i32>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = input == *output2.cast::<i32>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1863)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1863), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1863), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestI32x8SplatTest>::new_macro_assembler_x64_test_i32x8_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI32x8SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8SplatTestVtable {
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
pub struct MacroAssemblerX64TestI64x4SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x4SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x4SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.i64x4_splat_register(YMM0, C_ARG_REGS.p()[0]);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            YMM0,
        );
        masm.i64x4_splat(YMM0, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f =
            GeneratedCodeIsizePtr::from_buffer_isize_ptr(TestWithIsolate::i_isolate(self).raw(), buffer.start().raw());
        let range = ValueHelper::int64_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = input.p();
            let mut output1 = rt::room!([isize; 4]);
            let mut output2 = rt::room!([isize; 4]);
            GeneratedCodeIsizePtr::call_isize_isize_ptr(
                f.p().raw(),
                input,
                input_addr.raw(),
                output1.p().raw() as *mut isize,
                output2.p().raw() as *mut isize,
            );
            for i in 0..4i32 {
                let _cmp = input == *output1.p().cast::<isize>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = input == *output2.p().cast::<isize>().offset(i as isize);
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I64x4Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1864)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1864), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 1864), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x4SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestI64x4SplatTest>::new_macro_assembler_x64_test_i64x4_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI64x4SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI64x4SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x4SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x4SplatTestVtable {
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
pub struct MacroAssemblerX64TestF64x4MinTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF64x4MinTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF64x4MinTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        masm.vmovdqu_ymm_register(lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.f64x4_min(dst, lhs, rhs, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>::from_buffer_f64_f64_f64(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::scoped!(
            VectorF64Array,
            test_cases = VectorF64Array::from_initializer_list(initializer_list::of(&[
                array::<f64, 8> { __elems: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                array::<f64, 8> { __elems: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                array::<f64, 8> { __elems: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                array::<f64, 8> { __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                array::<f64, 8> {
                    __elems: [
                        double_min, double_min, double_max, double_max, double_max, double_max, double_min, double_min
                    ]
                }
            ]))
        );
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..4i32 {
                *left.p().cast::<f64>().offset(i as isize).m() = *arr.index(i as usize);
                *right.p().cast::<f64>().offset(i as isize).m() = *arr.index((i + 4) as usize);
            }
            GeneratedCode::<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>::call_f64_ptr_f64_f64(
                f.p().raw(),
                left.p().raw() as *mut f64,
                right.p().raw() as *mut f64,
                output.p().raw() as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = *output.p().cast::<f64>().offset(i as isize)
                    == rt::min(*left.p().cast::<f64>().offset(i as isize), *right.p().cast::<f64>().offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_min_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"F64x4Min".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1868,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1868,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1868,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF64x4MinTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestF64x4MinTest>::new_macro_assembler_x64_test_f64x4_min_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestF64x4MinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4MinTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF64x4MinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF64x4MinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF64x4MinTestVtable {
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
pub struct MacroAssemblerX64TestF64x4MaxTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF64x4MaxTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF64x4MaxTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        masm.vmovdqu_ymm_register(lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.f64x4_max(dst, lhs, rhs, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>::from_buffer_f64_f64_f64(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::scoped!(
            VectorF64Array,
            test_cases = VectorF64Array::from_initializer_list(initializer_list::of(&[
                array::<f64, 8> { __elems: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                array::<f64, 8> { __elems: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                array::<f64, 8> { __elems: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                array::<f64, 8> { __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                array::<f64, 8> {
                    __elems: [
                        double_min, double_min, double_max, double_max, double_max, double_max, double_min, double_min
                    ]
                }
            ]))
        );
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..4i32 {
                *left.p().cast::<f64>().offset(i as isize).m() = *arr.index(i as usize);
                *right.p().cast::<f64>().offset(i as isize).m() = *arr.index((i + 4) as usize);
            }
            GeneratedCode::<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>::call_f64_ptr_f64_f64(
                f.p().raw(),
                left.p().raw() as *mut f64,
                right.p().raw() as *mut f64,
                output.p().raw() as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = *output.p().cast::<f64>().offset(i as isize)
                    == rt::max(*left.p().cast::<f64>().offset(i as isize), *right.p().cast::<f64>().offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_max_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"F64x4Max".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    1935,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1935,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                1935,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF64x4MaxTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestF64x4MaxTest>::new_macro_assembler_x64_test_f64x4_max_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestF64x4MaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4MaxTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF64x4MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF64x4MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF64x4MaxTestVtable {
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
pub struct MacroAssemblerX64TestF32x8MinTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF32x8MinTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF32x8MinTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        masm.vmovdqu_ymm_register(lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.f32x8_min(dst, lhs, rhs, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>::from_buffer_f32_f32_f32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::scoped!(
            VectorF32_16,
            test_cases = VectorF32_16::from_initializer_list(initializer_list::of(&[
                array::<f32, 16> {
                    __elems: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0]
                },
                array::<f32, 16> {
                    __elems: [
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32,
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32
                    ]
                },
                array::<f32, 16> {
                    __elems: [
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32,
                        234.6f64 as f32,
                        1.264f64 as f32,
                        23.6f64 as f32,
                        2.36f64 as f32,
                        234.6f64 as f32,
                        1.264f64 as f32,
                        23.6f64 as f32,
                        2.36f64 as f32,
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32
                    ]
                },
                array::<f32, 16> {
                    __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
                },
                array::<f32, 16> {
                    __elems: [
                        float_min, float_min, float_max, float_max, float_max, float_max, float_min, float_min,
                        float_max, float_max, float_min, float_min, float_min, float_min, float_max, float_max
                    ]
                }
            ]))
        );
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..8i32 {
                *left.cast::<f32>().offset(i as isize).m() = *arr.index(i as usize);
                *right.cast::<f32>().offset(i as isize).m() = *arr.index((i + 8) as usize);
            }
            GeneratedCode::<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>::call_f32_f32_f32(
                f.p().raw(),
                left.raw() as *mut f32,
                right.raw() as *mut f32,
                output.raw() as *mut f32,
            );
            for i in 0..8i32 {
                let _cmp = *output.cast::<f32>().offset(i as isize)
                    == rt::min(*left.cast::<f32>().offset(i as isize), *right.cast::<f32>().offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_min_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"F32x8Min".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2002,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2002,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2002,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF32x8MinTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestF32x8MinTest>::new_macro_assembler_x64_test_f32x8_min_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestF32x8MinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8MinTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF32x8MinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF32x8MinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF32x8MinTestVtable {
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
pub struct MacroAssemblerX64TestF32x8MaxTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF32x8MaxTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF32x8MaxTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        masm.vmovdqu_ymm_register(lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.vmovdqu_ymm_register(rhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        // Calculation
        masm.f32x8_max(dst, lhs, rhs, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>::from_buffer_f32_f32_f32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::scoped!(
            VectorF32_16,
            test_cases = VectorF32_16::from_initializer_list(initializer_list::of(&[
                array::<f32, 16> {
                    __elems: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0]
                },
                array::<f32, 16> {
                    __elems: [
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32,
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32
                    ]
                },
                array::<f32, 16> {
                    __elems: [
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32,
                        234.6f64 as f32,
                        1.264f64 as f32,
                        23.6f64 as f32,
                        2.36f64 as f32,
                        234.6f64 as f32,
                        1.264f64 as f32,
                        23.6f64 as f32,
                        2.36f64 as f32,
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32
                    ]
                },
                array::<f32, 16> {
                    __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
                },
                array::<f32, 16> {
                    __elems: [
                        float_min, float_min, float_max, float_max, float_max, float_max, float_min, float_min,
                        float_max, float_max, float_min, float_min, float_min, float_min, float_max, float_max
                    ]
                }
            ]))
        );
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..8i32 {
                *left.cast::<f32>().offset(i as isize).m() = *arr.index(i as usize);
                *right.cast::<f32>().offset(i as isize).m() = *arr.index((i + 8) as usize);
            }
            GeneratedCode::<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>::call_f32_f32_f32(
                f.p().raw(),
                left.raw() as *mut f32,
                right.raw() as *mut f32,
                output.raw() as *mut f32,
            );
            for i in 0..8i32 {
                let _cmp = *output.cast::<f32>().offset(i as isize)
                    == rt::max(*left.cast::<f32>().offset(i as isize), *right.cast::<f32>().offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_max_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"F32x8Max".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2072,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2072,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2072,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF32x8MaxTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestF32x8MaxTest>::new_macro_assembler_x64_test_f32x8_max_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestF32x8MaxTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8MaxTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF32x8MaxTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF32x8MaxTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF32x8MaxTestVtable {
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
pub struct MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = XMM0;
        let lhs = XMM1;
        let tmp = XMM2;
        Assembler::movdqu_xmm_register(&*masm, lhs, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        Assembler::movdqu_xmm_register(&*masm, dst, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
            *v
        });
        masm.i16x8_ext_mul_high_s(dst, lhs, dst, tmp);
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(*mut i8, *mut i8, *mut i16) -> i32>::from_buffer_i8_ptr_i8_i16(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        rt::scoped!(
            VectorI8Array32,
            test_cases = VectorI8Array32::from_initializer_list(initializer_list::of(&[
                array::<i8, 32> {
                    __elems: [
                        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, -1, -2, -3, -4, -5, -6, -7, -8, 9, 10,
                        11, -12, -13, 14, 15, -16
                    ]
                },
                array::<i8, 32> {
                    __elems: [
                        1, 1, 1, 1, 1, 1, 1, 1, 127, 126, -128, -1, 64, -64, 3, -3, 2, -2, 4, -4, 5, -5, 6, -6, 7, -7,
                        8, -8, 9, -9, 10, -10
                    ]
                }
            ]))
        );
        rt::local!(left, [i8; 16]);
        rt::local!(right, [i8; 16]);
        rt::local!(output, [i16; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..16i32 {
                *left.cast::<i8>().offset(i as isize).m() = *arr.index(i as usize);
                *right.cast::<i8>().offset(i as isize).m() = *arr.index((i + 16) as usize);
            }
            GeneratedCode::<unsafe fn(*mut i8, *mut i8, *mut i16) -> i32>::call_i8_ptr_i8_i16(
                f.p().raw(),
                left.raw() as *mut i8,
                right.raw() as *mut i8,
                output.raw() as *mut i16,
            );
            for i in 0..8i32 {
                check_eq!(
                    (*left.cast::<i8>().offset((i + 8) as isize) as i16)
                        .wrapping_mul(*right.cast::<i8>().offset((i + 8) as isize) as i16),
                    *output.cast::<i16>().offset(i as isize),
                    c"static_cast<int16_t>(left[i + 8] * right[i + 8]) == output[i]"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_ext_mul_high_i8x16_s_with_dst_aliasing_src2_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x8ExtMulHighI8x16SWithDstAliasingSrc2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2142)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2142), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2142), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test>(TestFactoryImpl::<MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test>::new_macro_assembler_x64_test_i16x8_ext_mul_high_i8x16_s_with_dst_aliasing_src2_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2TestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test),
    pub setup: unsafe fn(
        *mut MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2TestVtable {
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

pub unsafe fn run_ext_mul_test_i32(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(i32, i32) -> isize>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<isize>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i32>()) as i32;
    let g = output.p().cast::<isize>();
    let range = ValueHelper::get_vector_i32();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_i32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i32>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<i32>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i32>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i32>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: isize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_i16(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(i16, i16) -> i32>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<i32>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i16>()) as i32;
    let g = output.p().cast::<i32>();
    let range = ValueHelper::get_vector_i16();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i16>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<i16>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i16>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i16>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: i32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_i8(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(i8, i8) -> i16>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<i16>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i8>()) as i32;
    let g = output.p().cast::<i16>();
    let range = ValueHelper::get_vector();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i8>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<i8>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i8>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i8>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: i16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u8(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(u8, u8) -> u16>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<u16>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u8>()) as i32;
    let g = output.p().cast::<u16>();
    let range = ValueHelper::get_vector_u8();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_u8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u8>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<u8>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u8>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u8>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: u16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u32(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(u32, u32) -> usize>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<usize>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u32>()) as i32;
    let g = output.p().cast::<usize>();
    let range = ValueHelper::get_vector_u32();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_u32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u32>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<u32>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u32>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u32>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: usize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u16(isolate: Ptr<Isolate>, expected_op: Option<unsafe fn(u16, u16) -> u32>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
    rt::object!(assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    masm.vmovdqu(lhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
        *v
    });
    masm.vmovdqu(rhs, {
        rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<u32>() {
        8 => {
            masm.i64x4_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            masm.i32x8_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            masm.i16x16_ext_mul(dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    masm.vmovdqu_operand_ymm_register(
        {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(&*masm, 0);
    let mut desc = CodeDesc::new();
    masm.get_code_isolate(isolate, desc.p());
    print_code(isolate, desc);
    buffer.make_executable();
    // Call the function from C++.
    let mut f = GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::from_buffer_usize_ptr_isolate(
        isolate.raw(),
        buffer.start().raw(),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u16>()) as i32;
    let g = output.p().cast::<u32>();
    let range = ValueHelper::get_vector_u16();
    for x in rt::values(range.begin(), range.end()) {
        let range_2 = ValueHelper::get_vector_u16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u16>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(SIMD128_SIZE as usize / size_of::<u16>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u16>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u16>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode::<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>::call_with_3_args_4(
                f.p().raw(),
                left.p().raw() as *mut usize,
                right.p().raw() as *mut usize,
                output.p().raw() as *mut usize,
            );
            let expected: u32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16STest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x16ExtMulI8x16STest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x16ExtMulI8x16STest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_i8(isolate, Some(multiply_long_i16));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_mul_i8x16_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x16ExtMulI8x16S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2274)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2274), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2274), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16STest>(TestFactoryImpl::<MacroAssemblerX64TestI16x16ExtMulI8x16STest>::new_macro_assembler_x64_test_i16x16_ext_mul_i8x16_s_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16STest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16STestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x16ExtMulI8x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtMulI8x16STestVtable {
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
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x16ExtMulI8x16UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_u8(isolate, Some(multiply_long_u16));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_mul_i8x16_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x16ExtMulI8x16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2279)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2279), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16UTest>(TestFactoryImpl::<MacroAssemblerX64TestI16x16ExtMulI8x16UTest>::new_macro_assembler_x64_test_i16x16_ext_mul_i8x16_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtMulI8x16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x16ExtMulI8x16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtMulI8x16UTestVtable {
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
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8STest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8ExtMulI16x8STest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8ExtMulI16x8STest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_i16(isolate, Some(multiply_long_i32));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_mul_i16x8_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8ExtMulI16x8S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2284)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2284), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8STest>(TestFactoryImpl::<MacroAssemblerX64TestI32x8ExtMulI16x8STest>::new_macro_assembler_x64_test_i32x8_ext_mul_i16x8_s_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8STest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8STestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8ExtMulI16x8STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtMulI16x8STestVtable {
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
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8ExtMulI16x8UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_u16(isolate, Some(multiply_long_u32));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_mul_i16x8_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8ExtMulI16x8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2289)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2289), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8UTest>(TestFactoryImpl::<MacroAssemblerX64TestI32x8ExtMulI16x8UTest>::new_macro_assembler_x64_test_i32x8_ext_mul_i16x8_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtMulI16x8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8ExtMulI16x8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtMulI16x8UTestVtable {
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
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4STest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x4ExtMulI32x4STest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x4ExtMulI32x4STest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_i32(isolate, Some(multiply_long_isize));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_ext_mul_i32x4_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I64x4ExtMulI32x4S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2294)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2294), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4STest>(TestFactoryImpl::<MacroAssemblerX64TestI64x4ExtMulI32x4STest>::new_macro_assembler_x64_test_i64x4_ext_mul_i32x4_s_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4STest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4STestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x4ExtMulI32x4STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x4ExtMulI32x4STestVtable {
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
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x4ExtMulI32x4UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        run_ext_mul_test_u32(isolate, Some(multiply_long_usize));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_ext_mul_i32x4_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I64x4ExtMulI32x4U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2299)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2299), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2299), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4UTest>(TestFactoryImpl::<MacroAssemblerX64TestI64x4ExtMulI32x4UTest>::new_macro_assembler_x64_test_i64x4_ext_mul_i32x4_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI64x4ExtMulI32x4UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x4ExtMulI32x4UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x4ExtMulI32x4UTestVtable {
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
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        // Calculation
        masm.i32x8_ext_add_pairwise_i16x16_s(dst, src, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut i16, *mut i32) -> i32>::from_buffer_i16_ptr(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let int16_max: i16 = i16::MAX;
        rt::scoped!(
            VectorI16,
            test_cases = VectorI16::from_initializer_list(initializer_list::of(&[
                array::<i16, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                array::<i16, 16> { __elems: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115] },
                array::<i16, 16> { __elems: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                array::<i16, 16> { __elems: [-1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16] },
                array::<i16, 16> {
                    __elems: [
                        int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max,
                        int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max
                    ]
                }
            ]))
        );
        rt::local!(input, [i16; 16]);
        rt::local!(output, [i32; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..16i32 {
                *input.cast::<i16>().offset(i as isize).m() = *arr.index(i as usize);
            }
            GeneratedCode::<unsafe fn(*mut i16, *mut i32) -> i32>::call_i16_ptr(
                f.p().raw(),
                input.raw() as *mut i16,
                output.raw() as *mut i32,
            );
            for i in 0..8i32 {
                check_eq!(
                    *output.cast::<i32>().offset(i as isize),
                    *input.cast::<i16>().offset((2 * i) as isize) as i32
                        + *input.cast::<i16>().offset((2 * i + 1) as isize) as i32,
                    c"output[i] == (int32_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8ExtAddPairwiseI16x16S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2304)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2304), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2304), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest>(TestFactoryImpl::<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest>::new_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_s_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest),
    pub setup:
        unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STestVtable {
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
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        // Calculation
        masm.i16x16_ext_add_pairwise_i8x32_s(dst, src, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut i8, *mut i16) -> i32>::from_buffer_i8_ptr_i16(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let int8_max: i8 = i8::MAX;
        rt::scoped!(
            VectorI8Array32,
            test_cases = VectorI8Array32::from_initializer_list(initializer_list::of(&[
                array::<i8, 32> {
                    __elems: [
                        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                        26, 27, 28, 29, 30, 31
                    ]
                },
                array::<i8, 32> {
                    __elems: [
                        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
                    ]
                },
                array::<i8, 32> {
                    __elems: [
                        -1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16, -17, 18, 19, -20, -21, 22, 23,
                        -24, -25, 26, 27, -28, -29, 30, 31, 0
                    ]
                },
                array::<i8, 32> {
                    __elems: [
                        int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                        int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                        int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                        int8_max, int8_max, int8_max, int8_max, int8_max,
                    ]
                }
            ]))
        );
        rt::local!(input, [i8; 32]);
        rt::local!(output, [i16; 16]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..32i32 {
                *input.cast::<i8>().offset(i as isize).m() = *arr.index(i as usize);
            }
            GeneratedCode::<unsafe fn(*mut i8, *mut i16) -> i32>::call_i8_ptr_i16(
                f.p().raw(),
                input.raw() as *mut i8,
                output.raw() as *mut i16,
            );
            for i in 0..16i32 {
                check_eq!(
                    *output.cast::<i16>().offset(i as isize),
                    (*input.cast::<i8>().offset((2 * i) as isize) as i16)
                        .wrapping_add(*input.cast::<i8>().offset((2 * i + 1) as isize) as i16),
                    c"output[i] == (int16_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x16ExtAddPairwiseI8x32S".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2362)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2362), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2362), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest>(TestFactoryImpl::<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest>::new_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_s_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest),
    pub setup:
        unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STestVtable {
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
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        // Calculation
        masm.i32x8_ext_add_pairwise_i16x16_u(dst, src, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut u16, *mut u32) -> i32>::from_buffer_u16_u32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let uint16_max: u16 = u16::MAX;
        rt::scoped!(
            VectorU16Array,
            test_cases = VectorU16Array::from_initializer_list(initializer_list::of(&[
                array::<u16, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                array::<u16, 16> { __elems: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115] },
                array::<u16, 16> { __elems: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                array::<u16, 16> {
                    __elems: [
                        uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max,
                        uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max
                    ]
                }
            ]))
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u32; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..16i32 {
                *input.cast::<u16>().offset(i as isize).m() = *arr.index(i as usize);
            }
            GeneratedCode::<unsafe fn(*mut u16, *mut u32) -> i32>::call_u16_u32(
                f.p().raw(),
                input.raw() as *mut u16,
                output.raw() as *mut u32,
            );
            for i in 0..8i32 {
                check_eq!(
                    *output.cast::<u32>().offset(i as isize),
                    (*input.cast::<u16>().offset((2 * i) as isize) as u32)
                        .wrapping_add(*input.cast::<u16>().offset((2 * i + 1) as isize) as u32),
                    c"output[i] == (uint32_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8ExtAddPairwiseI16x16U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2424)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2424), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2424), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest>(TestFactoryImpl::<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest>::new_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest),
    pub setup:
        unsafe fn(*mut MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTestVtable {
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
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        // Calculation
        masm.i16x16_ext_add_pairwise_i8x32_u(dst, src, tmp);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(TestWithIsolate::i_isolate(self), desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut u8, *mut u16) -> i32>::from_buffer_u8(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let uint8_max: u8 = u8::MAX;
        rt::scoped!(
            VectorU8Array32,
            test_cases = VectorU8Array32::from_initializer_list(initializer_list::of(&[
                array::<u8, 32> {
                    __elems: [
                        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
                        26, 27, 28, 29, 30, 31
                    ]
                },
                array::<u8, 32> {
                    __elems: [
                        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
                    ]
                },
                array::<u8, 32> {
                    __elems: [
                        uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                        uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                        uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                        uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                    ]
                }
            ]))
        );
        rt::local!(input, [u8; 32]);
        rt::local!(output, [u16; 16]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..32i32 {
                *input.cast::<u8>().offset(i as isize).m() = *arr.index(i as usize);
            }
            GeneratedCode::<unsafe fn(*mut u8, *mut u16) -> i32>::call_u8_2(
                f.p().raw(),
                input.raw() as *mut u8,
                output.raw() as *mut u16,
            );
            for i in 0..16i32 {
                check_eq!(
                    *output.cast::<u16>().offset(i as isize),
                    (*input.cast::<u8>().offset((2 * i) as isize) as u16)
                        .wrapping_add(*input.cast::<u8>().offset((2 * i + 1) as isize) as u16),
                    c"output[i] == (uint16_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x16ExtAddPairwiseI8x32U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2481)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2481), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2481), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest>(TestFactoryImpl::<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest>::new_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest),
    pub setup:
        unsafe fn(*mut MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTestVtable {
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
pub struct MacroAssemblerX64TestF64x4SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF64x4SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF64x4SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.vmovsd(XMM1, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.f64x4_splat(YMM2, XMM1);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            YMM2,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f64, *mut f64) -> i32>::from_buffer_f64_f64_isolate(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let lane_num: i32 = 4;
        let mut output = rt::room!([f64; 4]);
        let range = ValueHelper::float64_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            GeneratedCode::<unsafe fn(*mut f64, *mut f64) -> i32>::call_f64_ptr_f64(
                f.p().raw(),
                input.p().raw(),
                output.p().raw() as *mut f64,
            );
            for i in 0..lane_num {
                check_eq!(
                    0,
                    rt::memcmp(
                        input.p().cast::<rt::c_void>(),
                        output.p().cast::<f64>().offset(i as isize).cast::<rt::c_void>(),
                        size_of::<f64>()
                    ),
                    c"0 == std::memcmp(&input, &output[i], sizeof(double))"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"F64x4Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2542)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2542), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2542), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF64x4SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestF64x4SplatTest>::new_macro_assembler_x64_test_f64x4_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestF64x4SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF64x4SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF64x4SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF64x4SplatTestVtable {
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
pub struct MacroAssemblerX64TestF32x8SplatTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestF32x8SplatTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestF32x8SplatTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.vmovss(XMM1, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.f32x8_splat(YMM2, XMM1);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            YMM2,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f32, *mut f32) -> i32>::from_buffer_f32_f32_isolate(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let lane_num: i32 = 8;
        rt::local!(output, [f32; 8]);
        let range = ValueHelper::float32_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            GeneratedCode::<unsafe fn(*mut f32, *mut f32) -> i32>::call_f32_f32(
                f.p().raw(),
                input.p().raw(),
                output.raw() as *mut f32,
            );
            for i in 0..lane_num {
                check_eq!(
                    0,
                    rt::memcmp(
                        input.p().cast::<rt::c_void>(),
                        output.cast::<f32>().offset(i as isize).cast::<rt::c_void>(),
                        size_of::<f32>()
                    ),
                    c"0 == std::memcmp(&input, &output[i], sizeof(float))"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"F32x8Splat".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2576)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2576), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2576), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestF32x8SplatTest>(TestFactoryImpl::<MacroAssemblerX64TestF32x8SplatTest>::new_macro_assembler_x64_test_f32x8_splat_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestF32x8SplatTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8SplatTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestF32x8SplatTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestF32x8SplatTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestF32x8SplatTestVtable {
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
pub struct MacroAssemblerX64TestI32x8SConvertF32x8Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI32x8SConvertF32x8Test, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI32x8SConvertF32x8Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.set_root_array_available(false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        let scratch = R10;
        // Load array
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        // Calculation
        masm.i32x8_s_convert_f32x8(dst, src, tmp, scratch);
        // Store result array
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        // Call the function from C++.
        let mut f = GeneratedCode::<unsafe fn(*mut f32, *mut i32) -> i32>::from_buffer_f32_i32(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let convert_to_int = |val: f64| -> i32 {
            if isnan_f64(val) {
                return 0;
            }
            if val < MIN_INT as f64 {
                return MIN_INT;
            }
            if val > MAX_INT as f64 {
                return MAX_INT;
            }
            rt::f64_to_i32(val)
        };
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        let nan: f32 = f32::NAN;
        rt::scoped!(
            VectorF32_8,
            test_cases = VectorF32_8::from_initializer_list(initializer_list::of(&[
                array::<f32, 8> {
                    __elems: [
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32
                    ]
                },
                array::<f32, 8> {
                    __elems: [
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32,
                        -234.6f64 as f32,
                        -1.264f64 as f32,
                        -23.6f64 as f32,
                        -2.36f64 as f32
                    ]
                },
                array::<f32, 8> { __elems: [nan, 0.0, 0.0, 0.0, nan, -nan, 0.0, 0.0] },
                array::<f32, 8> {
                    __elems: [
                        float_max,
                        float_max,
                        float_min,
                        float_min,
                        float_max + 1.0,
                        float_max + 1.0,
                        float_min - 1.0,
                        float_min - 1.0
                    ]
                }
            ]))
        );
        rt::local!(input, [f32; 8]);
        rt::local!(output, [i32; 8]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..8i32 {
                *input.cast::<f32>().offset(i as isize).m() = *arr.index(i as usize);
            }
            GeneratedCode::<unsafe fn(*mut f32, *mut i32) -> i32>::call_f32_i32(
                f.p().raw(),
                input.raw() as *mut f32,
                output.raw() as *mut i32,
            );
            for i in 0..8i32 {
                check_eq!(
                    *output.cast::<i32>().offset(i as isize),
                    convert_to_int(*input.cast::<f32>().offset(i as isize) as f64),
                    c"output[i] == convert_to_int(input[i])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_s_convert_f32x8_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I32x8SConvertF32x8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2610)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2610), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2610), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI32x8SConvertF32x8Test>(TestFactoryImpl::<MacroAssemblerX64TestI32x8SConvertF32x8Test>::new_macro_assembler_x64_test_i32x8_s_convert_f32x8_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI32x8SConvertF32x8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8SConvertF32x8TestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI32x8SConvertF32x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI32x8SConvertF32x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI32x8SConvertF32x8TestVtable {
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
pub struct MacroAssemblerX64TestI16x8SConvertF16x8Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x8SConvertF16x8Test, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x8SConvertF16x8Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C)
            || !CpuFeatures::is_supported(CpuFeature::AVX)
            || !CpuFeatures::is_supported(CpuFeature::AVX2)
        {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.set_root_array_available(false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        let scratch = R10;
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.i16x8_s_convert_f16x8(dst, src.base, tmp, scratch);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(*mut u16, *mut i16) -> i32>::from_buffer_u16_i16(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let convert_to_int = |val: f32| -> i16 {
            if isnan(val) {
                return 0;
            }
            if val < MIN_INT16 as f32 {
                return MIN_INT16 as i16;
            }
            if val > MAX_INT16 as f32 {
                return MAX_INT16 as i16;
            }
            rt::f32_to_i16(val)
        };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let nan: f32 = f32::NAN;
        let neg_zero = bit_cast::<f32, u32>(Ptr::to(&mut 0x80000000));
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::scoped!(
            VectorF32_8,
            test_cases = VectorF32_8::from_initializer_list(initializer_list::of(&[
                array::<f32, 8> {
                    __elems: [
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32
                    ]
                },
                array::<f32, 8> {
                    __elems: [
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32,
                        -234.6f64 as f32,
                        -1.264f64 as f32,
                        -23.6f64 as f32,
                        -2.36f64 as f32
                    ]
                },
                array::<f32, 8> { __elems: [nan, 0.0, 0.0, neg_zero, nan, -nan, neg_zero, neg_zero] },
                array::<f32, 8> {
                    __elems: [fp16_max, fp16_max, fp16_min, fp16_min, fp16_max + 1.0, inf, fp16_min - 1.0, neg_inf]
                }
            ]))
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [i16; 16]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..8i32 {
                *input.cast::<u16>().offset(i as isize).m() = fp16_ieee_from_fp32_value(*arr.index(i as usize));
            }
            GeneratedCode::<unsafe fn(*mut u16, *mut i16) -> i32>::call_u16_i16(
                f.p().raw(),
                input.raw() as *mut u16,
                output.raw() as *mut i16,
            );
            for i in 0..8i32 {
                check_eq!(
                    *output.cast::<i16>().offset(i as isize),
                    convert_to_int(*arr.index(i as usize)),
                    c"output[i] == convert_to_int(arr[i])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_s_convert_f16x8_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x8SConvertF16x8".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2678)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2678), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2678), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x8SConvertF16x8Test>(TestFactoryImpl::<MacroAssemblerX64TestI16x8SConvertF16x8Test>::new_macro_assembler_x64_test_i16x8_s_convert_f16x8_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x8SConvertF16x8Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8SConvertF16x8TestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI16x8SConvertF16x8Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x8SConvertF16x8TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x8SConvertF16x8TestVtable {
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
pub struct MacroAssemblerX64TestI16x8TruncF16x8UTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI16x8TruncF16x8UTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI16x8TruncF16x8UTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C)
            || !CpuFeatures::is_supported(CpuFeature::AVX)
            || !CpuFeatures::is_supported(CpuFeature::AVX2)
        {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.set_root_array_available(false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        masm.vmovdqu_ymm_register(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.i16x8_trunc_f16x8_u(dst, src.base, tmp);
        masm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(*mut u16, *mut u16) -> i32>::from_buffer_u16_u16(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        let convert_to_uint = |val: f32| -> u16 {
            if isnan(val) {
                return 0;
            }
            if val < 0.0 {
                return 0;
            }
            if val > MAX_UINT16 as f32 {
                return MAX_UINT16 as u16;
            }
            rt::f32_to_u16(val)
        };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let nan: f32 = f32::NAN;
        let neg_zero = bit_cast::<f32, u32>(Ptr::to(&mut 0x80000000));
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::scoped!(
            VectorF32_8,
            test_cases = VectorF32_8::from_initializer_list(initializer_list::of(&[
                array::<f32, 8> {
                    __elems: [
                        32.4f64 as f32,
                        2.5f64 as f32,
                        12.4f64 as f32,
                        62.346f64 as f32,
                        235.6f64 as f32,
                        2.36f64 as f32,
                        1253.4f64 as f32,
                        63.46f64 as f32
                    ]
                },
                array::<f32, 8> {
                    __elems: [
                        34.5f64 as f32,
                        2.63f64 as f32,
                        234.6f64 as f32,
                        34.68f64 as f32,
                        -234.6f64 as f32,
                        -1.264f64 as f32,
                        -23.6f64 as f32,
                        -2.36f64 as f32
                    ]
                },
                array::<f32, 8> { __elems: [nan, 0.0, 0.0, neg_zero, nan, -nan, neg_zero, neg_zero] },
                array::<f32, 8> {
                    __elems: [fp16_max, fp16_max, fp16_min, fp16_min, fp16_max + 1.0, inf, fp16_min - 1.0, neg_inf]
                }
            ]))
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u16; 16]);
        for arr in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            for i in 0..8i32 {
                *input.cast::<u16>().offset(i as isize).m() = fp16_ieee_from_fp32_value(*arr.index(i as usize));
            }
            GeneratedCode::<unsafe fn(*mut u16, *mut u16) -> i32>::call_u16_u16(
                f.p().raw(),
                input.raw() as *mut u16,
                output.raw() as *mut u16,
            );
            for i in 0..8i32 {
                check_eq!(
                    *output.cast::<u16>().offset(i as isize),
                    convert_to_uint(fp16_ieee_to_fp32_value(*input.cast::<u16>().offset(i as isize))),
                    c"output[i] == convert_to_uint(fp16_ieee_to_fp32_value(input[i]))"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_trunc_f16x8_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I16x8TruncF16x8U".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2750)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2750), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2750), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI16x8TruncF16x8UTest>(TestFactoryImpl::<MacroAssemblerX64TestI16x8TruncF16x8UTest>::new_macro_assembler_x64_test_i16x8_trunc_f16x8_u_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI16x8TruncF16x8UTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8TruncF16x8UTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI16x8TruncF16x8UTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI16x8TruncF16x8UTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI16x8TruncF16x8UTestVtable {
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
pub struct MacroAssemblerX64TestCvtpd2phTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestCvtpd2phTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestCvtpd2phTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(
            assembler = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view())
        );
        let masm = assembler;
        masm.set_root_array_available(false);
        let dst = XMM0;
        let src = XMM1;
        let tmp = R8;
        masm.vmovsd(src, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.cvtpd2ph(dst, src, tmp);
        masm.vmovss_operand(
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(&*masm, 0);
        let mut desc = CodeDesc::new();
        masm.get_code_isolate(TestWithIsolate::i_isolate(self), desc.p());
        print_code(isolate, desc);
        buffer.make_executable();
        let mut f = GeneratedCode::<unsafe fn(*mut f64, *mut u16) -> i32>::from_buffer_f64_u16(
            TestWithIsolate::i_isolate(self).raw(),
            buffer.start().raw(),
        );
        // Float16 subnormal numbers.
        // Float16 normal numbers.
        // Underflow to zero.
        // Overflow to infinity.
        // An integer which rounds down under ties-to-even when cast to
        // float16.
        // An integer which rounds up under ties-to-even when cast to
        // float16.
        // Smallest normal float16.
        // Largest subnormal float16.
        // Smallest float16.
        // Largest double which rounds to 0 when cast to
        // float16.
        // Smallest double which does not round to 0 when
        // cast to float16.
        // A double which rounds up to a subnormal under
        // ties-to-even when cast to float16.
        // A double which rounds down to a subnormal under
        // ties-to-even when cast to float16.
        // The next double above the one on the previous
        // line one.
        // Max finite float16.
        // Smallest double which rounds to infinity when cast to float16.
        // Largest double which does not round to infinity
        // when cast to float16.
        // Smallest double which rounds to a
        // non-subnormal when cast to float16.
        // Largest double which rounds to a subnormal when
        // cast to float16.
        rt::scoped!(vector<f64, allocator<f64>>, test_cases = vector::from_initializer_list(initializer_list::<f64>::of(&[8.940696716308592e-8, 0.000060945749282836914, 0.00006094574928283692, 0.000061035154431010596, 0.00006103515625, 0.0000610649585723877, 0.00006106495857238771, 0.00006112456321716307, -999.75, 2.980232594040899e-8, 2.9802320611338473e-8, 65536.0, 2049.0, 2051.0, 0.00006103515625, 0.00006097555160522461, 5.960464477539063e-8, 2.9802322387695312e-8, 2.980232238769532e-8, 8.940696716308594e-8, 1.4901161193847656e-7, 1.490116119384766e-7, 65504.0, 6.552e04,
            65519.99999999999, 0.000061005353927612305, 0.0000610053539276123])));
        let mut input = 0.0f64;
        let mut output = rt::room!([u16; 2]);
        for val in rt::each(test_cases.begin_mut().__i, test_cases.end_mut().__i) {
            input = *val;
            GeneratedCode::<unsafe fn(*mut f64, *mut u16) -> i32>::call_f64_ptr_u16(
                f.p().raw(),
                input.p().raw(),
                output.p().raw() as *mut u16,
            );
            check_eq!(output[0], double_to_float16(*val), c"output[0] == DoubleToFloat16(val)");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_cvtpd2ph_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"Cvtpd2ph".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    2821,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2821,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                2821,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestCvtpd2phTest>(
                    TestFactoryImpl::<MacroAssemblerX64TestCvtpd2phTest>::new_macro_assembler_x64_test_cvtpd2ph_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MacroAssemblerX64TestCvtpd2phTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestCvtpd2phTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestCvtpd2phTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestCvtpd2phTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestCvtpd2phTestVtable {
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
pub struct MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI64x2ShrSSignReplication63Test, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for i64x2_shr_s with shift count 63:
        //   - x64: 2-instruction sequence: pshufd/vpshufd + psrad/vpsrad
        let size_63: i32;
        {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
            Assembler::movdqu_xmm_register(&*masm, XMM0, {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
                *v
            });
            masm.i64x2_shr_s_pre_avx10(XMM0, XMM0, 63, XMM1);
            Assembler::movdqu(
                &*masm,
                {
                    rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                    *v
                },
                XMM0,
            );
            Assembler::ret(&*masm, 0);
            let mut desc = CodeDesc::new();
            masm.get_code_isolate(isolate, desc.p());
            size_63 = desc.instr_size;
            // Run and assert correctness
            buffer.make_executable();
            let mut f = GeneratedCode::<unsafe fn(*mut isize, *mut isize) -> i32>::from_buffer_isize_ptr_2(
                TestWithIsolate::i_isolate(self).raw(),
                buffer.start().raw(),
            );
            let mut input: [isize; 2] = [1, -2];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCode::<unsafe fn(*mut isize, *mut isize) -> i32>::call_isize_ptr(
                f.p().raw(),
                input.p().raw() as *mut isize,
                output.p().raw() as *mut isize,
            );
            check_eq!(output[0], 1 >> 63, c"output[0] == static_cast<int64_t>(1) >> 63");
            check_eq!(output[1], -2 >> 63, c"output[1] == static_cast<int64_t>(-2) >> 63");
        }
        let size_other: i32;
        {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
            Assembler::movdqu_xmm_register(&*masm, XMM0, {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
                *v
            });
            masm.i64x2_shr_s_pre_avx10(XMM0, XMM0, 13, XMM1);
            Assembler::movdqu(
                &*masm,
                {
                    rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                    *v
                },
                XMM0,
            );
            Assembler::ret(&*masm, 0);
            let mut desc = CodeDesc::new();
            masm.get_code_isolate(isolate, desc.p());
            size_other = desc.instr_size;
            // Run and assert correctness
            buffer.make_executable();
            let mut f = GeneratedCode::<unsafe fn(*mut isize, *mut isize) -> i32>::from_buffer_isize_ptr_2(
                TestWithIsolate::i_isolate(self).raw(),
                buffer.start().raw(),
            );
            let mut input: [isize; 2] = [isize::MAX, isize::MIN];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCode::<unsafe fn(*mut isize, *mut isize) -> i32>::call_isize_ptr(
                f.p().raw(),
                input.p().raw() as *mut isize,
                output.p().raw() as *mut isize,
            );
            check_eq!(output[0], isize::MAX >> 13, c"output[0] == std::numeric_limits<int64_t>::max() >> 13");
            check_eq!(output[1], isize::MIN >> 13, c"output[1] == std::numeric_limits<int64_t>::min() >> 13");
        }
        check_lt!(size_63, size_other, c"size_63 < size_other");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION_63_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x2_shr_s_sign_replication_63_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION_63_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I64x2ShrS_SignReplication_63".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2916)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2916), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2916), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI64x2ShrSSignReplication63Test>(TestFactoryImpl::<MacroAssemblerX64TestI64x2ShrSSignReplication63Test>::new_macro_assembler_x64_test_i64x2_shr_s_sign_replication_63_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION63_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x2ShrSSignReplication63TestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test),
    pub setup:
        unsafe fn(*mut MacroAssemblerX64TestI64x2ShrSSignReplication63Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION63_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI64x2ShrSSignReplication63TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI64x2ShrSSignReplication63TestVtable {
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
pub struct MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestI8x16ShrSSignReplication7Test, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
    pub unsafe fn test_body(&self) {
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for i8x16_shr_s with shift count 7:
        //   - x64: instruction sequence: pxor/vpxor + pcmpgtb/vpcmpgtb +
        //   (if necessary based on register choices) movaps/vmovaps
        let run_test = move |shift: u8| -> i32 {
            rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
            rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(true), buffer.create_view()));
            Assembler::movdqu_xmm_register(&*masm, XMM0, {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
                *v
            });
            masm.i8x16_shr_s(XMM0, XMM0, shift, XMM1);
            Assembler::movdqu(
                &*masm,
                {
                    rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                    *v
                },
                XMM0,
            );
            Assembler::ret(&*masm, 0);
            let mut desc = CodeDesc::new();
            masm.get_code_isolate(isolate, desc.p());
            // Run and assert correctness
            buffer.make_executable();
            let mut f = GeneratedCode::<unsafe fn(*mut i8, *mut i8) -> i32>::from_buffer_i8_ptr_i8_isolate(
                TestWithIsolate::i_isolate(self).raw(),
                buffer.start().raw(),
            );
            let mut input: [i8; 16] = [1, -2, 127, -128, 0, -1, 42, -42, 10, -20, 30, -40, 50, -60, 70, -80];
            let mut output: [i8; 16] = [0; 16];
            GeneratedCode::<unsafe fn(*mut i8, *mut i8) -> i32>::call_i8_ptr_i8_i8(
                f.p().raw(),
                input.p().raw() as *mut i8,
                output.p().raw() as *mut i8,
            );
            for i in 0..16i32 {
                check_eq!(
                    *output.p().cast::<i8>().offset(i as isize),
                    (*input.p().cast::<i8>().offset(i as isize) as i32).wrapping_shr(shift as u32) as i8,
                    c"output[i] == static_cast<int8_t>(input[i] >> shift)"
                );
            }
            desc.instr_size
        };
        check_lt!(run_test(7), run_test(3), c"run_test(7) < run_test(3)");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION_7_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i8x16_shr_s_sign_replication_7_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION_7_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"I8x16ShrS_SignReplication_7".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 2976)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2976), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 2976), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestI8x16ShrSSignReplication7Test>(TestFactoryImpl::<MacroAssemblerX64TestI8x16ShrSSignReplication7Test>::new_macro_assembler_x64_test_i8x16_shr_s_sign_replication_7_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION7_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI8x16ShrSSignReplication7TestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION7_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestI8x16ShrSSignReplication7TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestI8x16ShrSSignReplication7TestVtable {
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
pub struct MacroAssemblerX64TestPshufdOptimizationTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(MacroAssemblerX64TestPshufdOptimizationTest, base: InternalTestWithIsolate);

impl MacroAssemblerX64TestPshufdOptimizationTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = TestWithIsolate::i_isolate(self);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let xmm_regs: [XMMRegister; 16] =
            [XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMM10, XMM11, XMM12, XMM13, XMM14, XMM15];
        for dst in rt::values_in(xmm_regs.p()) {
            for src in rt::values_in(xmm_regs.p()) {
                rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
                rt::object!(
                    masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(false), buffer.create_view())
                );
                let size_before = masm.pc_offset();
                masm.pshufd(dst, src, 0);
                let size = masm.pc_offset().wrapping_sub(size_before);
                let code = masm.buffer_start().offset(size_before as isize);
                expect_eq!(
                    size.p(),
                    Ptr::to(&mut 5),
                    i32,
                    i32,
                    c"size",
                    c"5",
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                    3035
                );
                if src.code() > 7 {
                    // When src is in xmm8-xmm15, VPBROADCASTD is 5 bytes:
                    // 3-byte VEX prefix (0xC4) + opcode 0x58 + ModR/M
                    expect_eq!(
                        code.add(0),
                        Ptr::to(&mut 0xC4),
                        u8,
                        i32,
                        c"code[0]",
                        c"0xC4",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3040
                    );
                    expect_eq_2!(
                        code.add(3),
                        Ptr::to(&mut 0x58),
                        u8,
                        i32,
                        c"code[3]",
                        c"0x58",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3041
                    );
                } else {
                    // When src is in xmm0-xmm7, VPSHUFD is 5 bytes:
                    // 2-byte VEX prefix (0xC5) + opcode 0x70 + ModR/M + imm8(0x00)
                    expect_eq!(
                        code.add(0),
                        Ptr::to(&mut 0xC5),
                        u8,
                        i32,
                        c"code[0]",
                        c"0xC5",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3045
                    );
                    expect_eq!(
                        code.add(2),
                        Ptr::to(&mut 0x70),
                        u8,
                        i32,
                        c"code[2]",
                        c"0x70",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3046
                    );
                    expect_eq_2!(
                        code.add(4),
                        Ptr::to(&mut 0),
                        u8,
                        i32,
                        c"code[4]",
                        c"0x00",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3047
                    );
                }
            }
        }
        // Non-zero shuffle should always emit VPSHUFD
        for dst in rt::values_in(xmm_regs.p()) {
            for src in rt::values_in(xmm_regs.p()) {
                rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
                rt::object!(
                    masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(false), buffer.create_view())
                );
                let size_before = masm.pc_offset();
                masm.pshufd(dst, src, 0x55);
                let size = masm.pc_offset().wrapping_sub(size_before);
                let code = masm.buffer_start().offset(size_before as isize);
                if src.code() > 7 {
                    // 3-byte VEX (0xC4) + opcode 0x70 + ModR/M + imm8
                    expect_eq!(
                        size.p(),
                        Ptr::to(&mut 6),
                        i32,
                        i32,
                        c"size",
                        c"6",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3068
                    );
                    expect_eq!(
                        code.add(0),
                        Ptr::to(&mut 0xC4),
                        u8,
                        i32,
                        c"code[0]",
                        c"0xC4",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3069
                    );
                    expect_eq!(
                        code.add(3),
                        Ptr::to(&mut 0x70),
                        u8,
                        i32,
                        c"code[3]",
                        c"0x70",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3070
                    );
                    expect_eq_2!(
                        code.add(5),
                        Ptr::to(&mut 0x55),
                        u8,
                        i32,
                        c"code[5]",
                        c"0x55",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3071
                    );
                } else {
                    // 2-byte VEX (0xC5) + opcode 0x70 + ModR/M + imm8
                    expect_eq!(
                        size.p(),
                        Ptr::to(&mut 5),
                        i32,
                        i32,
                        c"size",
                        c"5",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3074
                    );
                    expect_eq!(
                        code.add(0),
                        Ptr::to(&mut 0xC5),
                        u8,
                        i32,
                        c"code[0]",
                        c"0xC5",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3075
                    );
                    expect_eq!(
                        code.add(2),
                        Ptr::to(&mut 0x70),
                        u8,
                        i32,
                        c"code[2]",
                        c"0x70",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3076
                    );
                    expect_eq_2!(
                        code.add(4),
                        Ptr::to(&mut 0x55),
                        u8,
                        i32,
                        c"code[4]",
                        c"0x55",
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc",
                        3077
                    );
                }
            }
        }
        // Verify functional execution correctness of pshufd(dst, src, 0)
        rt::scoped!(unique_ptr<TestingAssemblerBuffer, default_delete<TestingAssemblerBuffer>>, buffer = allocate_assembler_buffer(AssemblerBase::DEFAULT_BUFFER_SIZE as usize, Ptr::null(), JitPermission::MapAsJittable));
        rt::object!(masm = MacroAssembler::construct(isolate, CodeObjectRequired::new(false), buffer.create_view()));
        // Save callee-saved registers on Windows x64 (xmm6-xmm15 are non-volatile).
        masm.allocate_stack_space_i32(3 * SIMD128_SIZE);
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 0 * SIMD128_SIZE));
                *v
            },
            XMM8,
        );
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 1 * SIMD128_SIZE));
                *v
            },
            XMM9,
        );
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(RSP, 2 * SIMD128_SIZE));
                *v
            },
            XMM10,
        );
        // Test combinations: high-high, high-low, low-high, low-low
        Assembler::movdqu_xmm_register(&*masm, XMM8, {
            rt::local!(v = Operand::construct(C_ARG_REGS.p()[0], 0));
            *v
        });
        masm.pshufd(XMM9, XMM8, 0); // src > 7: vpbroadcastd
        masm.pshufd(XMM0, XMM8, 0); // src > 7: vpbroadcastd
        masm.pshufd(XMM10, XMM0, 0); // src <= 7: vpshufd
        masm.pshufd(XMM1, XMM0, 0); // src <= 7: vpshufd
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 0));
                *v
            },
            XMM9,
        );
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 16));
                *v
            },
            XMM0,
        );
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 32));
                *v
            },
            XMM10,
        );
        Assembler::movdqu(
            &*masm,
            {
                rt::local!(v = Operand::construct(C_ARG_REGS.p()[1], 48));
                *v
            },
            XMM1,
        );
        // Restore callee-saved registers.
        Assembler::movdqu_xmm_register(&*masm, XMM8, {
            rt::local!(v = Operand::construct(RSP, 0 * SIMD128_SIZE));
            *v
        });
        Assembler::movdqu_xmm_register(&*masm, XMM9, {
            rt::local!(v = Operand::construct(RSP, 1 * SIMD128_SIZE));
            *v
        });
        Assembler::movdqu_xmm_register(&*masm, XMM10, {
            rt::local!(v = Operand::construct(RSP, 2 * SIMD128_SIZE));
            *v
        });
        masm.addq::<Register, Immediate>(RSP, Immediate::new(3 * SIMD128_SIZE));
        Assembler::ret(&*masm, 0);
        buffer.make_executable();
        let mut f =
            GeneratedCode::<unsafe fn(*const u32, *mut u32)>::from_buffer_u32(isolate.raw(), buffer.start().raw());
        let mut input: [u32; 4] = [0x12345678, 0x9ABCDEF0, 0x13579BDF, 0x2468ACE0];
        let mut output: [u32; 16] = [0; 16];
        GeneratedCode::<unsafe fn(*const u32, *mut u32)>::call_u32_ptr(
            f.p().raw(),
            input.p().raw() as *const u32,
            output.p().raw() as *mut u32,
        );
        for i in 0..16i32 {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"output[i]".p(), c"input[0]".p(), output.p().cast::<u32>().offset(i as isize), input[0].p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(),
                        3122,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_pshufd_optimization_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MacroAssemblerX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"PshufdOptimization".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 3012)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 3012), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".p(), 3012), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMacroAssemblerX64TestPshufdOptimizationTest>(TestFactoryImpl::<MacroAssemblerX64TestPshufdOptimizationTest>::new_macro_assembler_x64_test_pshufd_optimization_test())).0).release().cast())
    };
}

impl MacroAssemblerX64TestPshufdOptimizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestPshufdOptimizationTestVtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest),
    pub delete: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest),
    pub set_up: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest),
    pub tear_down: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest),
    pub test_body: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest),
    pub setup: unsafe fn(*mut MacroAssemblerX64TestPshufdOptimizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64TestPshufdOptimizationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MacroAssemblerX64TestPshufdOptimizationTestVtable {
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
