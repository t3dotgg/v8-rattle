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

use crate::include::v8_internal::SMI_TAG_MASK;
use crate::lib::array::array;
use crate::lib::initializer_list::{
    InitializerListF32_16, InitializerListF32_8, InitializerListF64, InitializerListI16, InitializerListI8,
    InitializerListU16, InitializerListU8, InitializerListUsize12, InitializerListUsize4, InitializerListUsize8,
    initializer_list,
};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrMacroAssemblerX64TestAreAliasedTest, UniquePtrMacroAssemblerX64TestCvtpd2phTest,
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
    UniquePtrMacroAssemblerX64TestTestHardAbortTest, UniquePtrTestingAssemblerBuffer, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::{
    VectorF32ArrayAllocator16, VectorF32ArrayAllocator8, VectorF64Allocator, VectorF64ArrayAllocator,
    VectorI16ArrayAllocator, VectorI8ArrayAllocator32, VectorU16ArrayAllocator, VectorU8ArrayAllocator32,
    VectorUsizeArrayAllocator12, VectorUsizeArrayAllocator4, VectorUsizeArrayAllocator8,
};
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_eq_4, check_lt, cmp_eq_impl, cmp_eq_impl_i32, unreachable, v8_fatal,
};
use crate::src::base::macros::{arraysize, bit_cast};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfoMode, RelocIterator, RelocIteratorBase};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssembler, SharedMacroAssemblerBase,
};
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
use crate::src::copies::base::logging::{cmp_eq_impl_isize_isize, cmp_ne_impl_register};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::x64::deoptimizer_x64::{EAGER_DEOPT_EXIT_SIZE, LAZY_DEOPT_EXIT_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCodeF32PtrF32, GeneratedCodeF32PtrF32F32, GeneratedCodeF32PtrI32, GeneratedCodeF64PtrF64,
    GeneratedCodeF64PtrF64F64, GeneratedCodeF64PtrU16, GeneratedCodeI16, GeneratedCodeI16Ptr, GeneratedCodeI32I32Ptr,
    GeneratedCodeI32Void, GeneratedCodeI8, GeneratedCodeI8PtrI16, GeneratedCodeI8PtrI8, GeneratedCodeI8PtrI8I16,
    GeneratedCodeIsizeIsizePtr, GeneratedCodeIsizePtr, GeneratedCodeU16I16, GeneratedCodeU16U16, GeneratedCodeU16U32,
    GeneratedCodeU32Ptr, GeneratedCodeU8, GeneratedCodeUsizePtrI32, GeneratedCodeUsizePtrI32Usize, GeneratedCode_3,
};
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::{CodeBuilder, Factory};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::double_to_float16;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::utils::allocation::JitPermission;
use crate::test_::common::assembler_tester::{TestingAssemblerBuffer, allocate_assembler_buffer};
use crate::test_::common::copies::src::base::logging::{cmp_eq_impl_f32, cmp_eq_impl_f64};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_smi_smi;
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_heap_object_heap_object, cmp_eq_impl_i16, cmp_eq_impl_i8_i8,
};
use crate::test_::unittests::copies::src::utils::utils::{
    multiply_long_i16, multiply_long_i32, multiply_long_isize, multiply_long_u16, multiply_long_u32,
    multiply_long_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

pub unsafe fn print_code(isolate: *mut Isolate, desc: CodeDesc) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestTestHardAbortTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestTestHardAbortTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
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
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        MacroAssemblerBase::set_abort_hard(masm as *mut MacroAssemblerBase, true);
        MacroAssembler::abort(masm, AbortReason::NoReason);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(
            masm as *mut Assembler,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCode_3::<(), unsafe fn()>::from_buffer(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            },
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ f.Call(); }".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                if FlagValues::DEBUG_CODE.to_bool() {
                                    c"abort: no reason".as_ptr()
                                } else {
                                    rt::EMPTY.as_ptr()
                                },
                            );
                            t.live()
                        },
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        86,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                GeneratedCode_3::<(), unsafe fn()>::call(&raw mut f);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        86,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestTestHardAbortTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestHardAbort".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrMacroAssemblerX64TestTestHardAbortTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestTestHardAbortTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestTestHardAbortTest>::new_macro_assembler_x64_test_test_hard_abort_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestTestHardAbortTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_TEST_HARD_ABORT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestTestHardAbortTestVtable {
        destroy: MacroAssemblerX64TestTestHardAbortTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestTestHardAbortTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestTestHardAbortTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestTestCheckTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestTestCheckTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = MacroAssembler::construct_assembler_options(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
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
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        MacroAssemblerBase::set_abort_hard(masm as *mut MacroAssemblerBase, true);
        // Fail if the first parameter is 17.
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(17));
        Assembler::cmpl::<Register, Register>(masm as *mut Assembler, RAX, (*C_ARG_REGS.p())[0]);
        MacroAssembler::check(masm, Condition::not_equal, AbortReason::NoReason);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(
            masm as *mut Assembler,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI32Void::from_buffer(
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            },
        );
        GeneratedCodeI32Void::call(&raw mut f, 0);
        GeneratedCodeI32Void::call(&raw mut f, 18);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ f.Call(17); }".as_ptr(),
                        {
                            make_death_test_matcher(
                                t.p(),
                                if FlagValues::DEBUG_CODE.to_bool() {
                                    c"abort: no reason".as_ptr()
                                } else {
                                    rt::EMPTY.as_ptr()
                                },
                            );
                            t.live()
                        },
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        110,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                GeneratedCodeI32Void::call(&raw mut f, 17);
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        110,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_test_check_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestTestCheckTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrMacroAssemblerX64TestTestCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestTestCheckTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestTestCheckTest>::new_macro_assembler_x64_test_test_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestTestCheckTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_TEST_CHECK_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestTestCheckTestVtable {
        destroy: MacroAssemblerX64TestTestCheckTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestTestCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestTestCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn entry_code(masm: *mut MacroAssembler) {
    // Smi constant register is callee save.
    Assembler::pushq(masm as *mut Assembler, ROOT_REGISTER);
    Assembler::pushq(masm as *mut Assembler, PTR_COMPR_CAGE_BASE_REGISTER);
    MacroAssembler::initialize_root_register(masm);
}

pub unsafe fn exit_code(masm: *mut MacroAssembler) {
    Assembler::popq(masm as *mut Assembler, PTR_COMPR_CAGE_BASE_REGISTER);
    Assembler::popq(masm as *mut Assembler, ROOT_REGISTER);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiTest {
    pub unsafe fn test_body(this: *mut Self) {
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
            let number = *(&raw mut test_numbers as *mut isize).offset(i as isize);
            let is_valid = Smi::is_valid::<isize>(number);
            let is_in_range = number >= Smi::MIN_VALUE as isize && number <= Smi::MAX_VALUE as isize;
            check_eq_4!(is_in_range, is_valid, c"is_in_range == is_valid");
            if is_valid {
                let smi_from_intptr = Smi::from_intptr(number);
                if number as i32 as isize == number {
                    // Is a 32-bit int.
                    let smi_from_int = Smi::from_int(number as i32);
                    let _cmp = cmp_eq_impl_smi_smi(smi_from_int, smi_from_intptr);
                    rt::check!(_cmp, v8_fatal, c"smi_from_int == smi_from_intptr");
                }
                let smi_value = smi_from_intptr.value() as isize;
                let _cmp = cmp_eq_impl_isize_isize(number, smi_value);
                rt::check!(_cmp, v8_fatal, c"number == smi_value");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Smi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrMacroAssemblerX64TestSmiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiTest>>(
                    TestFactoryImplVtable::<MacroAssemblerX64TestSmiTest>::new_macro_assembler_x64_test_smi_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        type_info: std::ptr::null(),
        slots: MacroAssemblerX64TestSmiTestVtable {
            destroy: MacroAssemblerX64TestSmiTest::destroy,
            delete: |p0| unsafe {
                MacroAssemblerX64TestSmiTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MacroAssemblerX64TestSmiTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn test_move_smi(masm: *mut MacroAssembler, exit: *mut Label, id: i32, value: TaggedSmi) {
    Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id));
    MacroAssembler::move_smi(masm, RCX, value);
    MacroAssembler::move_(masm, RDX, value.base.ptr() as isize);
    Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
}

/// Test that we can move a Smi value literally into a register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiMoveTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler; // Create a pointer for the __ macro.
        entry_code(masm);
        let mut exit = Label::new();
        test_move_smi(masm, &raw mut exit, 1, Smi::zero());
        test_move_smi(masm, &raw mut exit, 2, Smi::from_int(127));
        test_move_smi(masm, &raw mut exit, 3, Smi::from_int(128));
        test_move_smi(masm, &raw mut exit, 4, Smi::from_int(255));
        test_move_smi(masm, &raw mut exit, 5, Smi::from_int(256));
        test_move_smi(masm, &raw mut exit, 6, Smi::from_int(0xFFFF - 1));
        test_move_smi(masm, &raw mut exit, 7, Smi::from_int(0xFFFF));
        test_move_smi(masm, &raw mut exit, 8, Smi::from_int(0xFFFF + 1));
        test_move_smi(masm, &raw mut exit, 9, Smi::from_int(Smi::MAX_VALUE));
        test_move_smi(masm, &raw mut exit, 10, Smi::from_int(-1));
        test_move_smi(masm, &raw mut exit, 11, Smi::from_int(-128));
        test_move_smi(masm, &raw mut exit, 12, Smi::from_int(-129));
        test_move_smi(masm, &raw mut exit, 13, Smi::from_int(-256));
        test_move_smi(masm, &raw mut exit, 14, Smi::from_int(-257));
        test_move_smi(masm, &raw mut exit, 15, Smi::from_int(-0xFFFF + 1));
        test_move_smi(masm, &raw mut exit, 16, Smi::from_int(-0xFFFF));
        test_move_smi(masm, &raw mut exit, 17, Smi::from_int(-0xFFFF - 1));
        test_move_smi(masm, &raw mut exit, 18, Smi::from_int(Smi::MIN_VALUE));
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_move_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    200,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                200,
            ),
            UniquePtrMacroAssemblerX64TestSmiMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiMoveTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestSmiMoveTest>::new_macro_assembler_x64_test_smi_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiMoveTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that we can move a Smi value literally into a register.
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSmiMoveTestVtable {
        destroy: MacroAssemblerX64TestSmiMoveTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSmiMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSmiMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_smi_compare(masm: *mut MacroAssembler, exit: *mut Label, id: i32, x: i32, y: i32) {
    MacroAssembler::move_smi(masm, RCX, Smi::from_int(x));
    Assembler::movq::<Register, Register>(masm as *mut Assembler, R8, RCX);
    MacroAssembler::move_smi(masm, RDX, Smi::from_int(y));
    Assembler::movq::<Register, Register>(masm as *mut Assembler, R9, RDX);
    MacroAssembler::smi_compare(masm, RCX, RDX);
    if x < y {
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(1)));
        Assembler::j(masm as *mut Assembler, Condition::greater_equal, exit, LabelDistance::Far);
    } else if x > y {
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(2)));
        Assembler::j(masm as *mut Assembler, Condition::less_equal, exit, LabelDistance::Far);
    } else {
        check_eq!(x, y, c"x == y");
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(3)));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    }
    // In this build config we clobber SMIs to stress test consumers, thus
    // smi_compare can actually change unused bits.

    Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(4)));
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RCX, R8);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RDX, R9);
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    if x != y {
        MacroAssembler::smi_compare(masm, RDX, RCX);
        if y < x {
            Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(9)));
            Assembler::j(masm as *mut Assembler, Condition::greater_equal, exit, LabelDistance::Far);
        } else {
            check!(y > x, c"y > x");
            Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(10)));
            Assembler::j(masm as *mut Assembler, Condition::less_equal, exit, LabelDistance::Far);
        }
    } else {
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RCX, RCX);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id.wrapping_add(11)));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RCX, R8);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    }
}

/// Test that we can compare smis for equality (and more).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiCompareTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiCompareTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                (2 * AssemblerBase::DEFAULT_BUFFER_SIZE) as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        test_smi_compare(masm, &raw mut exit, 0x10, 0, 0);
        test_smi_compare(masm, &raw mut exit, 0x20, 0, 1);
        test_smi_compare(masm, &raw mut exit, 0x30, 1, 0);
        test_smi_compare(masm, &raw mut exit, 0x40, 1, 1);
        test_smi_compare(masm, &raw mut exit, 0x50, 0, -1);
        test_smi_compare(masm, &raw mut exit, 0x60, -1, 0);
        test_smi_compare(masm, &raw mut exit, 0x70, -1, -1);
        test_smi_compare(masm, &raw mut exit, 0x80, 0, Smi::MIN_VALUE);
        test_smi_compare(masm, &raw mut exit, 0x90, Smi::MIN_VALUE, 0);
        test_smi_compare(masm, &raw mut exit, 0xA0, 0, Smi::MAX_VALUE);
        test_smi_compare(masm, &raw mut exit, 0xB0, Smi::MAX_VALUE, 0);
        test_smi_compare(masm, &raw mut exit, 0xC0, -1, Smi::MIN_VALUE);
        test_smi_compare(masm, &raw mut exit, 0xD0, Smi::MIN_VALUE, -1);
        test_smi_compare(masm, &raw mut exit, 0xE0, -1, Smi::MAX_VALUE);
        test_smi_compare(masm, &raw mut exit, 0xF0, Smi::MAX_VALUE, -1);
        test_smi_compare(masm, &raw mut exit, 0x100, Smi::MIN_VALUE, Smi::MIN_VALUE);
        test_smi_compare(masm, &raw mut exit, 0x110, Smi::MIN_VALUE, Smi::MAX_VALUE);
        test_smi_compare(masm, &raw mut exit, 0x120, Smi::MAX_VALUE, Smi::MIN_VALUE);
        test_smi_compare(masm, &raw mut exit, 0x130, Smi::MAX_VALUE, Smi::MAX_VALUE);
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_compare_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiCompareTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    295,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                295,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                295,
            ),
            UniquePtrMacroAssemblerX64TestSmiCompareTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiCompareTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestSmiCompareTest>::new_macro_assembler_x64_test_smi_compare_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiCompareTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_COMPARE_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that we can compare smis for equality (and more).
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSmiCompareTestVtable {
        destroy: MacroAssemblerX64TestSmiCompareTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSmiCompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSmiCompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiTagTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiTagTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number.
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(0));
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::move_(masm, RDX, Smi::zero().base.ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(2)); // Test number.
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(1024));
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::move_(masm, RDX, Smi::from_int(1024).base.ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(3)); // Test number.
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(-1));
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::move_(masm, RDX, Smi::from_int(-1).base.ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(4)); // Test number.
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MAX_VALUE));
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::move_(masm, RDX, Smi::from_int(Smi::MAX_VALUE).base.ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(5)); // Test number.
        Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MIN_VALUE));
        MacroAssembler::smi_tag(masm, RCX);
        MacroAssembler::move_(masm, RDX, Smi::from_int(Smi::MIN_VALUE).base.ptr() as isize);
        Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, RCX, RDX);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        // Different target registers. Make sure to check that using register rcx
        // is okay even though that is also the src register in the calls to SmiTag.
        let mut targets: [Register; 2] = [R8, RCX];
        let mut i: usize = 0;
        while i < arraysize!(targets) {
            let target = *(&raw mut targets as *mut Register).add(i);
            let _cmp = cmp_ne_impl_register(RAX, target);
            rt::check!(_cmp, v8_fatal, c"rax != target");
            let _cmp = cmp_ne_impl_register(RDX, target);
            rt::check!(_cmp, v8_fatal, c"rdx != target");
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(6)); // Test number.
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(0));
            MacroAssembler::smi_tag_with_src(masm, target, RCX);
            MacroAssembler::move_(masm, RDX, Smi::zero().base.ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, target, RDX);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(7)); // Test number.
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(1024));
            MacroAssembler::smi_tag_with_src(masm, target, RCX);
            MacroAssembler::move_(masm, RDX, Smi::from_int(1024).base.ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, target, RDX);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(8)); // Test number.
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(-1));
            MacroAssembler::smi_tag_with_src(masm, target, RCX);
            MacroAssembler::move_(masm, RDX, Smi::from_int(-1).base.ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, target, RDX);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(9)); // Test number.
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MAX_VALUE));
            MacroAssembler::smi_tag_with_src(masm, target, RCX);
            MacroAssembler::move_(masm, RDX, Smi::from_int(Smi::MAX_VALUE).base.ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, target, RDX);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(10)); // Test number.
            Assembler::movq::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MIN_VALUE));
            MacroAssembler::smi_tag_with_src(masm, target, RCX);
            MacroAssembler::move_(masm, RDX, Smi::from_int(Smi::MIN_VALUE).base.ptr() as isize);
            Assembler::cmp_tagged::<Register, Register>(masm as *mut Assembler, target, RDX);
            Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
            i += 1;
        }
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_tag_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiTagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    340,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                340,
            ),
            UniquePtrMacroAssemblerX64TestSmiTagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiTagTest>>(
                    TestFactoryImplVtable::<MacroAssemblerX64TestSmiTagTest>::new_macro_assembler_x64_test_smi_tag_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiTagTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_TAG_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSmiTagTestVtable {
        destroy: MacroAssemblerX64TestSmiTagTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSmiTagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSmiTagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiCheckTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiCheckTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let mut cond = Condition::overflow;
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1)); // Test number.
        // CheckSmi

        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(0));
        MacroAssembler::smi_tag(masm, RCX);
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, negate_condition(cond), &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::xorq_register::<Immediate>(masm as *mut Assembler, RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, cond, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(-1));
        MacroAssembler::smi_tag(masm, RCX);
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, negate_condition(cond), &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::xorq_register::<Immediate>(masm as *mut Assembler, RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, cond, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MAX_VALUE));
        MacroAssembler::smi_tag(masm, RCX);
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, negate_condition(cond), &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::xorq_register::<Immediate>(masm as *mut Assembler, RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, cond, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(Smi::MIN_VALUE));
        MacroAssembler::smi_tag(masm, RCX);
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, negate_condition(cond), &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::xorq_register::<Immediate>(masm as *mut Assembler, RCX, Immediate::new(SMI_TAG_MASK as i32));
        cond = MacroAssembler::check_smi(masm, RCX);
        Assembler::j(masm as *mut Assembler, cond, &raw mut exit, LabelDistance::Far);
        // Success
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_check_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiCheckTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    444,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                444,
            ),
            UniquePtrMacroAssemblerX64TestSmiCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiCheckTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestSmiCheckTest>::new_macro_assembler_x64_test_smi_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiCheckTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_CHECK_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSmiCheckTestVtable {
        destroy: MacroAssemblerX64TestSmiCheckTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSmiCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSmiCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_smi_index(masm: *mut MacroAssembler, exit: *mut Label, id: i32, x: i32) {
    Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(id));
    for i in 0..8i32 {
        MacroAssembler::move_smi(masm, RCX, Smi::from_int(x));
        let mut index = MacroAssembler::smi_to_index(masm, RDX, RCX, i);
        check!(index.reg.base.eq(RCX.base) || index.reg.base.eq(RDX.base), c"index.reg == rcx || index.reg == rdx");
        Assembler::shlq_register(masm as *mut Assembler, index.reg, Immediate::new(index.scale as i32));
        MacroAssembler::move_(masm, R8, (x as isize) << i);
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, index.reg, R8);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        MacroAssembler::move_smi(masm, RCX, Smi::from_int(x));
        index = MacroAssembler::smi_to_index(masm, RCX, RCX, i);
        check!(index.reg.base.eq(RCX.base), c"index.reg == rcx");
        Assembler::shlq_register(masm as *mut Assembler, RCX, Immediate::new(index.scale as i32));
        MacroAssembler::move_(masm, R8, (x as isize) << i);
        Assembler::cmpq::<Register, Register>(masm as *mut Assembler, RCX, R8);
        Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestEmbeddedObjTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestEmbeddedObjTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).compact_on_every_full_gc, true);
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let old_array = Handle::<HeapObject>::from_handle::<FixedArray>(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            2000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let my_array = Handle::<HeapObject>::from_handle::<FixedArray>(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            1000,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        MacroAssembler::move_heap_object(masm, RCX, my_array, RelocInfoMode::COMPRESSED_EMBEDDED_OBJECT);
        MacroAssembler::move_heap_object(masm, RAX, old_array, RelocInfoMode::FULL_EMBEDDED_OBJECT);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t = CodeBuilder::construct(isolate, &raw const desc, CodeKind::FOR_TESTING));
            DirectHandle::<Code>::from_handle(CodeBuilder::build(t))
        };
        let mut f =
            <GeneratedCode_3<usize>>::from_address(isolate, Code::instruction_start(code.arrow().arrow().arrow()));
        let result = TaggedObject::with_o(<GeneratedCode_3<usize>>::call(&raw mut f));
        check_eq_3!(
            HeapObject::ptr(old_array.arrow_heap_object().arrow()),
            result.base.ptr(),
            c"old_array->ptr() == result.ptr()"
        );
        // Collect garbage to ensure reloc info can be walked by the heap.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
        // Test the user-facing reloc interface.
        let mode_mask = RelocInfo::embedded_object_mode_mask();
        {
            rt::local!(it = RelocIterator::construct_with_code(code.deref(), mode_mask));
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                let mode =
                    RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>));
                if RelocInfo::is_compressed_embedded_object(mode) {
                    let _cmp = cmp_eq_impl_heap_object_heap_object(
                        my_array.deref_heap_object(),
                        RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )),
                    );
                    rt::check!(_cmp, v8_fatal, c"*my_array == it.rinfo()->target_object()");
                } else {
                    check!(RelocInfo::is_full_embedded_object(mode), c"RelocInfo::IsFullEmbeddedObject(mode)");
                    let _cmp = cmp_eq_impl_heap_object_heap_object(
                        old_array.deref_heap_object(),
                        RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )),
                    );
                    rt::check!(_cmp, v8_fatal, c"*old_array == it.rinfo()->target_object()");
                }
                RelocIteratorBase::<RelocInfo>::next(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_embedded_obj_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestEmbeddedObjTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmbeddedObj".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    542,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                542,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                542,
            ),
            UniquePtrMacroAssemblerX64TestEmbeddedObjTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestEmbeddedObjTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestEmbeddedObjTest>::new_macro_assembler_x64_test_embedded_obj_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestEmbeddedObjTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_EMBEDDED_OBJ_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestEmbeddedObjTestVtable {
        destroy: MacroAssemblerX64TestEmbeddedObjTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestEmbeddedObjTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestEmbeddedObjTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSmiIndexTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSmiIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                (2 * AssemblerBase::DEFAULT_BUFFER_SIZE) as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        test_smi_index(masm, &raw mut exit, 0x10, 0);
        test_smi_index(masm, &raw mut exit, 0x20, 1);
        test_smi_index(masm, &raw mut exit, 0x30, 100);
        test_smi_index(masm, &raw mut exit, 0x40, 1000);
        test_smi_index(masm, &raw mut exit, 0x50, Smi::MAX_VALUE);
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_smi_index_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSmiIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmiIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    595,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                595,
            ),
            UniquePtrMacroAssemblerX64TestSmiIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSmiIndexTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestSmiIndexTest>::new_macro_assembler_x64_test_smi_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSmiIndexTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SMI_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSmiIndexTestVtable {
        destroy: MacroAssemblerX64TestSmiIndexTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSmiIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSmiIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestOperandOffsetTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestOperandOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(data, [u32; 256]);
        for i in 0..256u32 {
            *(data as *mut u32).offset(i as isize) = i * 0x01010101;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let mut exit = Label::new();
        entry_code(masm);
        Assembler::pushq(masm as *mut Assembler, R13);
        Assembler::pushq(masm as *mut Assembler, R14);
        Assembler::pushq(masm as *mut Assembler, RBX);
        Assembler::pushq(masm as *mut Assembler, RBP);
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x100)); // <-- rbp
        Assembler::movq::<Register, Register>(masm as *mut Assembler, RBP, RSP);
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x101));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x102));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x103));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x104));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x105)); // <-- rbx
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x106));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x107));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x108));
        Assembler::pushq_immediate(masm as *mut Assembler, Immediate::new(0x109)); // <-- rsp
        // rbp = rsp[9]
        // r15 = rsp[3]
        // rbx = rsp[5]
        // r13 = rsp[7]
        Assembler::leaq(masm as *mut Assembler, R14, {
            rt::local!(v = Operand::construct(RSP, 3 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::leaq(masm as *mut Assembler, R13, {
            rt::local!(v = Operand::construct(RBP, -3 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::leaq(masm as *mut Assembler, RBX, {
            rt::local!(v = Operand::construct(RBP, -5 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RCX, Immediate::new(2));
        MacroAssembler::move_usize(masm, R8, &raw mut (*data)[128] as usize, RelocInfoMode::NO_INFO);
        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(1));
        rt::local!(sp0 = Operand::construct(RSP, 0));
        // Test 1.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *sp0); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x109));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Test 2.
        // Zero to non-zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp0, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x107));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(sp2 = Operand::construct(RSP, 2 * SYSTEM_POINTER_SIZE));
        // Test 3.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *sp2); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x107));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x105));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Non-zero to zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x109));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(
            sp2c2 = Operand::construct_with_index(
                RSP,
                RCX,
                ScaleFactor::times_system_pointer_size,
                2 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 6.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *sp2c2); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x105));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2c2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x103));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Non-zero to zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*sp2c2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x107));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(bp0 = Operand::construct(RBP, 0));
        // Test 9.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bp0); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x100));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Zero to non-zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp0, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x102));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(bp2 = Operand::construct(RBP, -2 * SYSTEM_POINTER_SIZE));
        // Test 11.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bp2); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x102));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Non-zero to zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x100));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x104));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(
            bp2c4 = Operand::construct_with_index(
                RBP,
                RCX,
                ScaleFactor::times_system_pointer_size,
                -4 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 14:
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bp2c4); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x102));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2c4, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x100));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bp2c4, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x104));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(bx0 = Operand::construct(RBX, 0));
        // Test 17.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bx0); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x105));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx0, 5 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x100));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx0, -4 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x109));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(bx2 = Operand::construct(RBX, 2 * SYSTEM_POINTER_SIZE));
        // Test 20.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bx2); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x103));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x101));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Non-zero to zero displacement.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x105));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(
            bx2c2 = Operand::construct_with_index(
                RBX,
                RCX,
                ScaleFactor::times_system_pointer_size,
                -2 * SYSTEM_POINTER_SIZE
            )
        );
        // Test 23.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *bx2c2); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x105));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2c2, 2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x103));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*bx2c2, -2 * SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x107));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(r80 = Operand::construct(R8, 0));
        // Test 26.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *r80); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2139062144));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x78787878));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2004318072));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -64 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x40404040));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 64 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1061109568));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(r88 = Operand::construct(R8, 8 * INT_SIZE));
        // Test 31.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *r88); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2004318072));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, -8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2139062144));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, 8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1869574000));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, -64 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x48484848));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r88, 64 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-926365496));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        rt::local!(r864 = Operand::construct(R8, 64 * INT_SIZE));
        // Test 36.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, *r864); // Sanity check.
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1061109568));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1195853640));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 8 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-926365496));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -64 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2139062144));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 32 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-522133280));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // 32-bit offset to 8-bit offset.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, -60 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2071690108));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r864, 60 * INT_SIZE));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-50529028));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Test unaligned offsets.

        // Test 43.
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 2));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2122219392));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -2));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-2139062401));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 126));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1600086113));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -126));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x61616060));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, 254));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(-1061109825));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        Assembler::movl::<Register, Operand>(masm as *mut Assembler, RDX, {
            rt::local!(v = Operand::construct_with_operand(*r80, -254));
            *v
        });
        Assembler::cmpl::<Register, Immediate>(masm as *mut Assembler, RDX, Immediate::new(0x41414040));
        Assembler::j(masm as *mut Assembler, Condition::not_equal, &raw mut exit, LabelDistance::Far);
        Assembler::incq::<Register>(masm as *mut Assembler, RAX);
        // Success.

        Assembler::movl::<Register, Immediate>(masm as *mut Assembler, RAX, Immediate::new(0));
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::leaq(masm as *mut Assembler, RSP, {
            rt::local!(v = Operand::construct(RBP, SYSTEM_POINTER_SIZE));
            *v
        });
        Assembler::popq(masm as *mut Assembler, RBP);
        Assembler::popq(masm as *mut Assembler, RBX);
        Assembler::popq(masm as *mut Assembler, R14);
        Assembler::popq(masm as *mut Assembler, R13);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_operand_offset_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestOperandOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OperandOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    626,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                626,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                626,
            ),
            UniquePtrMacroAssemblerX64TestOperandOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestOperandOffsetTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestOperandOffsetTest>::new_macro_assembler_x64_test_operand_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestOperandOffsetTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_OPERAND_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestOperandOffsetTestVtable {
        destroy: MacroAssemblerX64TestOperandOffsetTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestOperandOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestOperandOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn test_float16x8_abs(
    masm: *mut MacroAssembler,
    exit: *mut Label,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    SharedMacroAssemblerBase::movups::<XMMRegister, Operand>(masm as *mut SharedMacroAssemblerBase, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::absph(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    SharedMacroAssemblerBase::movups::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(x)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(y)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(z)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(w)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(a)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(b)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(c)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(d)) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float16x8_neg(
    masm: *mut MacroAssembler,
    exit: *mut Label,
    x: f32,
    y: f32,
    z: f32,
    w: f32,
    a: f32,
    b: f32,
    c: f32,
    d: f32,
) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    Assembler::movw_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
            *v
        },
        SCRATCH_REGISTER,
    );
    SharedMacroAssemblerBase::movups::<XMMRegister, Operand>(masm as *mut SharedMacroAssemblerBase, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::negph(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    SharedMacroAssemblerBase::movups::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-x) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-y) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-z) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-w) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-a) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-b) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-c) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    Assembler::movq::<Register, Immediate>(
        masm as *mut Assembler,
        SCRATCH_REGISTER,
        Immediate::new(fp16_ieee_from_fp32_value(-d) as i32),
    );
    Assembler::cmpw_register_operand(masm as *mut Assembler, SCRATCH_REGISTER, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT16_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float32x4_abs(masm: *mut MacroAssembler, exit: *mut Label, x: f32, y: f32, z: f32, w: f32) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    MacroAssembler::move_xmm_register(masm, XMM1, x);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register(masm, XMM2, y);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register(masm, XMM3, z);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register(masm, XMM4, w);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    SharedMacroAssemblerBase::movups::<XMMRegister, Operand>(masm as *mut SharedMacroAssemblerBase, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::absps(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    SharedMacroAssemblerBase::movups::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM1, rt::math::fabsf(x));
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM2, rt::math::fabsf(y));
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM3, rt::math::fabsf(z));
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM4, rt::math::fabsf(w));
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float32x4_neg(masm: *mut MacroAssembler, exit: *mut Label, x: f32, y: f32, z: f32, w: f32) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    MacroAssembler::move_xmm_register(masm, XMM1, x);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register(masm, XMM2, y);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register(masm, XMM3, z);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register(masm, XMM4, w);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    SharedMacroAssemblerBase::movups::<XMMRegister, Operand>(masm as *mut SharedMacroAssemblerBase, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::negps(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    SharedMacroAssemblerBase::movups::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM3, -z);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM4, -w);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x2_abs(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, x);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM2, y);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    Assembler::movupd(masm as *mut Assembler, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::abspd(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    Assembler::movupd_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, rt::math::fabs(x));
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, rt::math::fabs(y));
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x2_neg(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64) {
    MacroAssembler::allocate_stack_space_i32(masm, SIMD128_SIZE);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, x);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM2, y);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    Assembler::movupd(masm as *mut Assembler, XMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    SharedMacroAssembler::negpd(masm as *mut SharedMacroAssembler, XMM0, XMM0, SCRATCH_REGISTER);
    Assembler::movupd_operand(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        XMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD128_SIZE));
}

pub unsafe fn test_float64x4_neg_no_dst_same_as_src(
    masm: *mut MacroAssembler,
    exit: *mut Label,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    MacroAssembler::allocate_stack_space_i32(masm, SIMD256_SIZE);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, x);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM2, y);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM3, z);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM4, w);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
            *v
        },
        XMM4,
    );
    Assembler::vmovupd_ymm_register(masm as *mut Assembler, YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    MacroAssembler::negpd(masm, YMM1, YMM0, SCRATCH_SIMD256_REG);
    Assembler::vmovupd_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM1,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -z);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -w);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float64x4_neg_dst_same_as_src(
    masm: *mut MacroAssembler,
    exit: *mut Label,
    x: f64,
    y: f64,
    z: f64,
    w: f64,
) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    MacroAssembler::allocate_stack_space_i32(masm, SIMD256_SIZE);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, x);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM2, y);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM3, z);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register_f64(masm, XMM4, w);
    SharedMacroAssemblerBase::movsd::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
            *v
        },
        XMM4,
    );
    Assembler::vmovupd_ymm_register(masm as *mut Assembler, YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    MacroAssembler::negpd(masm, YMM0, YMM0, SCRATCH_SIMD256_REG);
    Assembler::vmovupd_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -z);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 2 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register_f64(masm, XMM2, -w);
    SharedMacroAssemblerBase::ucomisd::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 3 * DOUBLE_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float32x8_neg_no_dst_same_as_src(
    masm: *mut MacroAssembler,
    exit: *mut Label,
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
    MacroAssembler::allocate_stack_space_i32(masm, SIMD256_SIZE);
    MacroAssembler::move_xmm_register(masm, XMM1, x);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register(masm, XMM2, y);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register(masm, XMM3, z);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register(masm, XMM4, w);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    MacroAssembler::move_xmm_register(masm, XMM5, a);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
            *v
        },
        XMM5,
    );
    MacroAssembler::move_xmm_register(masm, XMM6, b);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
            *v
        },
        XMM6,
    );
    MacroAssembler::move_xmm_register(masm, XMM7, c);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
            *v
        },
        XMM7,
    );
    MacroAssembler::move_xmm_register(masm, XMM8, d);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
            *v
        },
        XMM8,
    );
    Assembler::vmovups_ymm_register_operand(masm as *mut Assembler, YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    MacroAssembler::negps(masm, YMM1, YMM0, SCRATCH_SIMD256_REG);
    Assembler::vmovups_operand_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM1,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM3, -z);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM4, -w);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM5, -a);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM5, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM6, -b);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM6, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM7, -c);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM7, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM8, -d);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM8, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD256_SIZE));
}

pub unsafe fn test_float32x8_neg_dst_same_as_src(
    masm: *mut MacroAssembler,
    exit: *mut Label,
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
    MacroAssembler::allocate_stack_space_i32(masm, SIMD256_SIZE);
    MacroAssembler::move_xmm_register(masm, XMM1, x);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
            *v
        },
        XMM1,
    );
    MacroAssembler::move_xmm_register(masm, XMM2, y);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
            *v
        },
        XMM2,
    );
    MacroAssembler::move_xmm_register(masm, XMM3, z);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
            *v
        },
        XMM3,
    );
    MacroAssembler::move_xmm_register(masm, XMM4, w);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
            *v
        },
        XMM4,
    );
    MacroAssembler::move_xmm_register(masm, XMM5, a);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
            *v
        },
        XMM5,
    );
    MacroAssembler::move_xmm_register(masm, XMM6, b);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
            *v
        },
        XMM6,
    );
    MacroAssembler::move_xmm_register(masm, XMM7, c);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
            *v
        },
        XMM7,
    );
    MacroAssembler::move_xmm_register(masm, XMM8, d);
    SharedMacroAssemblerBase::movss::<Operand, XMMRegister>(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
            *v
        },
        XMM8,
    );
    Assembler::vmovups_ymm_register_operand(masm as *mut Assembler, YMM0, {
        rt::local!(v = Operand::construct(RSP, 0));
        *v
    });
    MacroAssembler::negps(masm, YMM0, YMM0, SCRATCH_SIMD256_REG);
    Assembler::vmovups_operand_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        },
        YMM0,
    );
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM1, -x);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM1, {
        rt::local!(v = Operand::construct(RSP, 0 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM2, -y);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM2, {
        rt::local!(v = Operand::construct(RSP, 1 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM3, -z);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM3, {
        rt::local!(v = Operand::construct(RSP, 2 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM4, -w);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM4, {
        rt::local!(v = Operand::construct(RSP, 3 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM5, -a);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM5, {
        rt::local!(v = Operand::construct(RSP, 4 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM6, -b);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM6, {
        rt::local!(v = Operand::construct(RSP, 5 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM7, -c);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM7, {
        rt::local!(v = Operand::construct(RSP, 6 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::incq::<Register>(masm as *mut Assembler, RAX);
    MacroAssembler::move_xmm_register(masm, XMM8, -d);
    SharedMacroAssemblerBase::ucomiss::<Operand>(masm as *mut SharedMacroAssemblerBase, XMM8, {
        rt::local!(v = Operand::construct(RSP, 7 * FLOAT_SIZE));
        *v
    });
    Assembler::j(masm as *mut Assembler, Condition::not_equal, exit, LabelDistance::Far);
    Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(SIMD256_SIZE));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestSIMDMacrosTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestSIMDMacrosTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        entry_code(masm);
        let mut exit = Label::new();
        let nan: f32 = f32::NAN;
        let inf: f32 = f32::INFINITY;
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX);
        test_float16x8_abs(
            masm,
            &raw mut exit,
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
            &raw mut exit,
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        test_float32x4_abs(masm, &raw mut exit, 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        test_float32x4_neg(masm, &raw mut exit, 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        test_float64x2_abs(masm, &raw mut exit, 1.75, -1.75);
        test_float64x2_neg(masm, &raw mut exit, 1.75, -1.75);
        // There are two different paths in codegen, depend on the equality of dst and
        // src register.
        test_float64x4_neg_dst_same_as_src(masm, &raw mut exit, 1.75, -1.75, 0.5, -0.5);
        test_float64x4_neg_no_dst_same_as_src(masm, &raw mut exit, 1.75, -1.75, 0.5, -0.5);
        test_float32x8_neg_dst_same_as_src(
            masm,
            &raw mut exit,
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
            &raw mut exit,
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            nan,
            -nan,
            inf,
            -inf,
        );
        Assembler::xorq_register::<Register>(masm as *mut Assembler, RAX, RAX); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        exit_code(masm);
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = <GeneratedCode_3<i32>>::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let result = <GeneratedCode_3<i32>>::call(&raw mut f);
        check_eq!(0, result, c"0 == result");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_simd_macros_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestSIMDMacrosTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SIMDMacros".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1288,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1288,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1288,
            ),
            UniquePtrMacroAssemblerX64TestSIMDMacrosTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestSIMDMacrosTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestSIMDMacrosTest>::new_macro_assembler_x64_test_simd_macros_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestSIMDMacrosTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_SIMD_MACROS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestSIMDMacrosTestVtable {
        destroy: MacroAssemblerX64TestSIMDMacrosTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestSIMDMacrosTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestSIMDMacrosTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestS256SelectTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestS256SelectTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let mask = YMM1;
        let src1 = YMM2;
        let src2 = YMM3;
        let tmp = YMM4;
        // Load src1, src2, mask
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src1, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src2, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, mask, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        });
        // Bitselect
        MacroAssembler::s256_select(masm, dst, mask, src1, src2, tmp);
        // Store result
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[3], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeUsizePtrI32Usize::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        rt::object!(
            test_cases = VectorUsizeArrayAllocator12::construct_from_initializer_list(InitializerListUsize12 {
                __begin: &[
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
                ] as *const [array<usize, 12>; 4] as *const array<usize, 12>,
                __size: 4
            })
        );
        let mut v1 = rt::room!([usize; 4]);
        let mut v2 = rt::room!([usize; 4]);
        let mut c = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in rt::each(
            VectorUsizeArrayAllocator12::begin(test_cases).__i,
            VectorUsizeArrayAllocator12::end(test_cases).__i,
        ) {
            v1[0] = *array::<usize, 12>::index_const(arr, 0);
            v1[1] = *array::<usize, 12>::index_const(arr, 1);
            v1[2] = *array::<usize, 12>::index_const(arr, 2);
            v1[3] = *array::<usize, 12>::index_const(arr, 3);
            v2[0] = *array::<usize, 12>::index_const(arr, 4);
            v2[1] = *array::<usize, 12>::index_const(arr, 5);
            v2[2] = *array::<usize, 12>::index_const(arr, 6);
            v2[3] = *array::<usize, 12>::index_const(arr, 7);
            c[0] = *array::<usize, 12>::index_const(arr, 8);
            c[1] = *array::<usize, 12>::index_const(arr, 9);
            c[2] = *array::<usize, 12>::index_const(arr, 10);
            c[3] = *array::<usize, 12>::index_const(arr, 11);
            GeneratedCodeUsizePtrI32Usize::call(
                &raw mut f,
                &raw mut v1 as *mut usize,
                &raw mut v2 as *mut usize,
                &raw mut c as *mut usize,
                &raw mut output as *mut usize,
            );
            for i in 0..4i32 {
                check_eq_3!(
                    *(&raw mut output as *mut usize).offset(i as isize),
                    (*(&raw mut v1 as *mut usize).offset(i as isize) & *(&raw mut c as *mut usize).offset(i as isize))
                        | (*(&raw mut v2 as *mut usize).offset(i as isize)
                            & !*(&raw mut c as *mut usize).offset(i as isize)),
                    c"output[i] == (v1[i] & c[i]) | (v2[i] & ~c[i])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_s256_select_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestS256SelectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"S256Select".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1333,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1333,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1333,
            ),
            UniquePtrMacroAssemblerX64TestS256SelectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestS256SelectTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestS256SelectTest>::new_macro_assembler_x64_test_s256_select_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestS256SelectTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_S256_SELECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestS256SelectTestVtable {
        destroy: MacroAssemblerX64TestS256SelectTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestS256SelectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestS256SelectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestAreAliasedTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestAreAliasedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // no_regs are allowed in
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_are_aliased_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestAreAliasedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AreAliased".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1646,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1646,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1646,
            ),
            UniquePtrMacroAssemblerX64TestAreAliasedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestAreAliasedTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestAreAliasedTest>::new_macro_assembler_x64_test_are_aliased_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestAreAliasedTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_ARE_ALIASED_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestAreAliasedTestVtable {
        destroy: MacroAssemblerX64TestAreAliasedTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestAreAliasedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestAreAliasedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        for i in 0..DEOPTIMIZE_KIND_COUNT {
            let kind = DeoptimizeKind::deoptimize_kind(i as u8);
            let mut before_exit = Label::new();
            Assembler::bind(masm as *mut Assembler, &raw mut before_exit);
            if matches!(kind, DeoptimizeKind::Lazy) {
                MacroAssembler::code_entry(masm);
            }
            let target = Deoptimizer::get_deoptimization_entry(kind);
            MacroAssembler::call_for_deoptimization(
                masm,
                target,
                42,
                &raw mut before_exit,
                kind,
                &raw mut before_exit,
                std::ptr::null_mut::<Label>(),
            );
            let _cmp = cmp_eq_impl_i32(
                Assembler::size_of_code_generated_since(masm as *mut Assembler, &raw mut before_exit),
                if matches!(kind, DeoptimizeKind::Lazy) {
                    *LAZY_DEOPT_EXIT_SIZE.p()
                } else {
                    *EAGER_DEOPT_EXIT_SIZE.p()
                },
            );
            rt::check!(_cmp, v8_fatal, c"masm.SizeOfCodeGeneratedSince(&before_exit) == kind == DeoptimizeKind::kLazy ? Deoptimizer::kLazyDeoptExitSize : Deoptimizer::kEagerDeoptExitSize");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_deopt_exit_size_is_fixed_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestDeoptExitSizeIsFixedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptExitSizeIsFixed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1662,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1662,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1662,
            ),
            UniquePtrMacroAssemblerX64TestDeoptExitSizeIsFixedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestDeoptExitSizeIsFixedTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestDeoptExitSizeIsFixedTest>::new_macro_assembler_x64_test_deopt_exit_size_is_fixed_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestDeoptExitSizeIsFixedTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_DEOPT_EXIT_SIZE_IS_FIXED_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestDeoptExitSizeIsFixedTestVtable {
        destroy: MacroAssemblerX64TestDeoptExitSizeIsFixedTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestDeoptExitSizeIsFixedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestDeoptExitSizeIsFixedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x2MulTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x2MulTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = XMM0;
        let lhs = XMM1;
        let rhs = XMM2;
        let tmp1 = XMM3;
        let tmp2 = XMM4;
        // Load array
        Assembler::movdqu_xmm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::movdqu_xmm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        SharedMacroAssemblerBase::i64x2_mul_pre_avx10(masm as *mut SharedMacroAssemblerBase, dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeUsizePtrI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let uint64_max: usize = usize::MAX;
        rt::object!(
            test_cases = VectorUsizeArrayAllocator4::construct_from_initializer_list(InitializerListUsize4 {
                __begin: &[
                    array::<usize, 4> { __elems: [1, 2, 3, 4] },
                    array::<usize, 4> { __elems: [324, 25, 124, 62346] },
                    array::<usize, 4> { __elems: [345, 263, 2346, 3468] },
                    array::<usize, 4> { __elems: [0, 0, 0, 0] },
                    array::<usize, 4> { __elems: [uint64_max, uint64_max, uint64_max, uint64_max] }
                ] as *const [array<usize, 4>; 5] as *const array<usize, 4>,
                __size: 5
            })
        );
        let mut left = rt::room!([usize; 2]);
        let mut right = rt::room!([usize; 2]);
        let mut output = rt::room!([usize; 2]);
        for arr in
            rt::each(VectorUsizeArrayAllocator4::begin(test_cases).__i, VectorUsizeArrayAllocator4::end(test_cases).__i)
        {
            left[0] = *array::<usize, 4>::index_const(arr, 0);
            left[1] = *array::<usize, 4>::index_const(arr, 1);
            right[0] = *array::<usize, 4>::index_const(arr, 2);
            right[1] = *array::<usize, 4>::index_const(arr, 3);
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            check_eq_3!(output[0], left[0].wrapping_mul(right[0]), c"output[0] == left[0] * right[0]");
            check_eq_3!(output[1], left[1].wrapping_mul(right[1]), c"output[1] == left[1] * right[1]");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x2_mul_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x2MulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x2Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1688,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1688,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1688,
            ),
            UniquePtrMacroAssemblerX64TestI64x2MulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x2MulTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x2MulTest>::new_macro_assembler_x64_test_i64x2_mul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x2MulTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X2_MUL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x2MulTestVtable {
        destroy: MacroAssemblerX64TestI64x2MulTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x2MulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x2MulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4MulTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x4MulTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp1 = YMM3;
        let tmp2 = YMM4;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        MacroAssembler::i64x4_mul(masm, dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeUsizePtrI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let uint64_max: usize = usize::MAX;
        rt::object!(
            test_cases = VectorUsizeArrayAllocator8::construct_from_initializer_list(InitializerListUsize8 {
                __begin: &[
                    array::<usize, 8> { __elems: [1, 2, 3, 4, 5, 6, 7, 8] },
                    array::<usize, 8> { __elems: [324, 25, 124, 62346, 2356, 236, 12534, 6346] },
                    array::<usize, 8> { __elems: [345, 263, 2346, 3468, 2346, 1264, 236, 236] },
                    array::<usize, 8> { __elems: [0, 0, 0, 0, 0, 0, 0, 0] },
                    array::<usize, 8> {
                        __elems: [
                            uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max,
                            uint64_max
                        ]
                    }
                ] as *const [array<usize, 8>; 5] as *const array<usize, 8>,
                __size: 5
            })
        );
        let mut left = rt::room!([usize; 4]);
        let mut right = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in
            rt::each(VectorUsizeArrayAllocator8::begin(test_cases).__i, VectorUsizeArrayAllocator8::end(test_cases).__i)
        {
            left[0] = *array::<usize, 8>::index_const(arr, 0);
            left[1] = *array::<usize, 8>::index_const(arr, 1);
            left[2] = *array::<usize, 8>::index_const(arr, 2);
            left[3] = *array::<usize, 8>::index_const(arr, 3);
            right[0] = *array::<usize, 8>::index_const(arr, 4);
            right[1] = *array::<usize, 8>::index_const(arr, 5);
            right[2] = *array::<usize, 8>::index_const(arr, 6);
            right[3] = *array::<usize, 8>::index_const(arr, 7);
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            check_eq_3!(output[0], left[0].wrapping_mul(right[0]), c"output[0] == left[0] * right[0]");
            check_eq_3!(output[1], left[1].wrapping_mul(right[1]), c"output[1] == left[1] * right[1]");
            check_eq_3!(output[2], left[2].wrapping_mul(right[2]), c"output[2] == left[2] * right[2]");
            check_eq_3!(output[3], left[3].wrapping_mul(right[3]), c"output[3] == left[3] * right[3]");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_mul_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x4MulTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x4Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1746,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1746,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1746,
            ),
            UniquePtrMacroAssemblerX64TestI64x4MulTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x4MulTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x4MulTest>::new_macro_assembler_x64_test_i64x4_mul_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x4MulTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X4_MUL_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x4MulTestVtable {
        destroy: MacroAssemblerX64TestI64x4MulTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x4MulTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x4MulTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI8x32SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI8x32SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssembler::i8x32_splat_register(masm, YMM0, (*C_ARG_REGS.p())[0]);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            YMM0,
        );
        MacroAssembler::i8x32_splat(masm, YMM0, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI8::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let range = ValueHelper::int8_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i8; 32]);
            rt::local!(output2, [i8; 32]);
            GeneratedCodeI8::call(&raw mut f, input, input_addr, output1 as *mut i8, output2 as *mut i8);
            for i in 0..32i32 {
                let _cmp = cmp_eq_impl_i8_i8(input, *(output1 as *mut i8).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = cmp_eq_impl_i8_i8(input, *(output2 as *mut i8).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i8x32_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI8x32SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I8x32Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1861,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1861,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1861,
            ),
            UniquePtrMacroAssemblerX64TestI8x32SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI8x32SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI8x32SplatTest>::new_macro_assembler_x64_test_i8x32_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI8x32SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I8X32_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI8x32SplatTestVtable {
        destroy: MacroAssemblerX64TestI8x32SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI8x32SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI8x32SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x16SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssembler::i16x16_splat_register(masm, YMM0, (*C_ARG_REGS.p())[0]);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            YMM0,
        );
        MacroAssembler::i16x16_splat(masm, YMM0, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let range = ValueHelper::int16_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i16; 16]);
            rt::local!(output2, [i16; 16]);
            GeneratedCodeI16::call(&raw mut f, input, input_addr, output1 as *mut i16, output2 as *mut i16);
            for i in 0..16i32 {
                let _cmp = cmp_eq_impl_i16(input, *(output1 as *mut i16).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = cmp_eq_impl_i16(input, *(output2 as *mut i16).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x16SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x16Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1862,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1862,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1862,
            ),
            UniquePtrMacroAssemblerX64TestI16x16SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x16SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x16SplatTest>::new_macro_assembler_x64_test_i16x16_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x16SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X16_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x16SplatTestVtable {
        destroy: MacroAssemblerX64TestI16x16SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x16SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x16SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssembler::i32x8_splat_register(masm, YMM0, (*C_ARG_REGS.p())[0]);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            YMM0,
        );
        MacroAssembler::i32x8_splat(masm, YMM0, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI32I32Ptr::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let range = ValueHelper::int32_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i32; 8]);
            rt::local!(output2, [i32; 8]);
            GeneratedCodeI32I32Ptr::call(&raw mut f, input, input_addr, output1 as *mut i32, output2 as *mut i32);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i32(input, *(output1 as *mut i32).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = cmp_eq_impl_i32(input, *(output2 as *mut i32).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1863,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1863,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1863,
            ),
            UniquePtrMacroAssemblerX64TestI32x8SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8SplatTest>::new_macro_assembler_x64_test_i32x8_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI32x8SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8SplatTestVtable {
        destroy: MacroAssemblerX64TestI32x8SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x4SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssembler::i64x4_splat_register(masm, YMM0, (*C_ARG_REGS.p())[0]);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            YMM0,
        );
        MacroAssembler::i64x4_splat(masm, YMM0, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[3], 0));
                *v
            },
            YMM0,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeIsizeIsizePtr::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let range = ValueHelper::int64_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            let input_addr = &raw mut input;
            let mut output1 = rt::room!([isize; 4]);
            let mut output2 = rt::room!([isize; 4]);
            GeneratedCodeIsizeIsizePtr::call(
                &raw mut f,
                input,
                input_addr,
                &raw mut output1 as *mut isize,
                &raw mut output2 as *mut isize,
            );
            for i in 0..4i32 {
                let _cmp = cmp_eq_impl_isize_isize(input, *(&raw mut output1 as *mut isize).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output1[i]");
                let _cmp = cmp_eq_impl_isize_isize(input, *(&raw mut output2 as *mut isize).offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x4SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x4Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1864,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1864,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1864,
            ),
            UniquePtrMacroAssemblerX64TestI64x4SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x4SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x4SplatTest>::new_macro_assembler_x64_test_i64x4_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x4SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X4_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x4SplatTestVtable {
        destroy: MacroAssemblerX64TestI64x4SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x4SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x4SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4MinTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF64x4MinTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        MacroAssembler::f64x4_min(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF64PtrF64F64::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::object!(
            test_cases = VectorF64ArrayAllocator::construct_from_initializer_list(InitializerListF64 {
                __begin: &[
                    array::<f64, 8> { __elems: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                    array::<f64, 8> { __elems: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                    array::<f64, 8> { __elems: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                    array::<f64, 8> { __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                    array::<f64, 8> {
                        __elems: [
                            double_min, double_min, double_max, double_max, double_max, double_max, double_min,
                            double_min
                        ]
                    }
                ] as *const [array<f64, 8>; 5] as *const array<f64, 8>,
                __size: 5
            })
        );
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in
            rt::each(VectorF64ArrayAllocator::begin(test_cases).__i, VectorF64ArrayAllocator::end(test_cases).__i)
        {
            for i in 0..4i32 {
                *(&raw mut left as *mut f64).offset(i as isize) = *array::<f64, 8>::index_const(arr, i as usize);
                *(&raw mut right as *mut f64).offset(i as isize) = *array::<f64, 8>::index_const(arr, (i + 4) as usize);
            }
            GeneratedCodeF64PtrF64F64::call(
                &raw mut f,
                &raw mut left as *mut f64,
                &raw mut right as *mut f64,
                &raw mut output as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = cmp_eq_impl_f64(
                    *(&raw mut output as *mut f64).offset(i as isize),
                    rt::min(
                        *(&raw mut left as *mut f64).offset(i as isize),
                        *(&raw mut right as *mut f64).offset(i as isize),
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_min_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF64x4MinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F64x4Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1868,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1868,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1868,
            ),
            UniquePtrMacroAssemblerX64TestF64x4MinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF64x4MinTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF64x4MinTest>::new_macro_assembler_x64_test_f64x4_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF64x4MinTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F64X4_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF64x4MinTestVtable {
        destroy: MacroAssemblerX64TestF64x4MinTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF64x4MinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF64x4MinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4MaxTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF64x4MaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        MacroAssembler::f64x4_max(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF64PtrF64F64::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::object!(
            test_cases = VectorF64ArrayAllocator::construct_from_initializer_list(InitializerListF64 {
                __begin: &[
                    array::<f64, 8> { __elems: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                    array::<f64, 8> { __elems: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                    array::<f64, 8> { __elems: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                    array::<f64, 8> { __elems: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                    array::<f64, 8> {
                        __elems: [
                            double_min, double_min, double_max, double_max, double_max, double_max, double_min,
                            double_min
                        ]
                    }
                ] as *const [array<f64, 8>; 5] as *const array<f64, 8>,
                __size: 5
            })
        );
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in
            rt::each(VectorF64ArrayAllocator::begin(test_cases).__i, VectorF64ArrayAllocator::end(test_cases).__i)
        {
            for i in 0..4i32 {
                *(&raw mut left as *mut f64).offset(i as isize) = *array::<f64, 8>::index_const(arr, i as usize);
                *(&raw mut right as *mut f64).offset(i as isize) = *array::<f64, 8>::index_const(arr, (i + 4) as usize);
            }
            GeneratedCodeF64PtrF64F64::call(
                &raw mut f,
                &raw mut left as *mut f64,
                &raw mut right as *mut f64,
                &raw mut output as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = cmp_eq_impl_f64(
                    *(&raw mut output as *mut f64).offset(i as isize),
                    rt::max(
                        *(&raw mut left as *mut f64).offset(i as isize),
                        *(&raw mut right as *mut f64).offset(i as isize),
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_max_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF64x4MaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F64x4Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1935,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1935,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1935,
            ),
            UniquePtrMacroAssemblerX64TestF64x4MaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF64x4MaxTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF64x4MaxTest>::new_macro_assembler_x64_test_f64x4_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF64x4MaxTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F64X4_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF64x4MaxTestVtable {
        destroy: MacroAssemblerX64TestF64x4MaxTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF64x4MaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF64x4MaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8MinTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF32x8MinTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        MacroAssembler::f32x8_min(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF32PtrF32F32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::object!(
            test_cases = VectorF32ArrayAllocator16::construct_from_initializer_list(InitializerListF32_16 {
                __begin: &[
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
                ] as *const [array<f32, 16>; 5] as *const array<f32, 16>,
                __size: 5
            })
        );
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in
            rt::each(VectorF32ArrayAllocator16::begin(test_cases).__i, VectorF32ArrayAllocator16::end(test_cases).__i)
        {
            for i in 0..8i32 {
                *(left as *mut f32).offset(i as isize) = *array::<f32, 16>::index_const(arr, i as usize);
                *(right as *mut f32).offset(i as isize) = *array::<f32, 16>::index_const(arr, (i + 8) as usize);
            }
            GeneratedCodeF32PtrF32F32::call(&raw mut f, left as *mut f32, right as *mut f32, output as *mut f32);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_f32(
                    *(output as *mut f32).offset(i as isize),
                    rt::min(*(left as *mut f32).offset(i as isize), *(right as *mut f32).offset(i as isize)),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_min_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF32x8MinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F32x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2002,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2002,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2002,
            ),
            UniquePtrMacroAssemblerX64TestF32x8MinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF32x8MinTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF32x8MinTest>::new_macro_assembler_x64_test_f32x8_min_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF32x8MinTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F32X8_MIN_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF32x8MinTestVtable {
        destroy: MacroAssemblerX64TestF32x8MinTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF32x8MinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF32x8MinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8MaxTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF32x8MaxTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let lhs = YMM1;
        let rhs = YMM2;
        let tmp = YMM3;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, rhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        // Calculation
        MacroAssembler::f32x8_max(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF32PtrF32F32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::object!(
            test_cases = VectorF32ArrayAllocator16::construct_from_initializer_list(InitializerListF32_16 {
                __begin: &[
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
                ] as *const [array<f32, 16>; 5] as *const array<f32, 16>,
                __size: 5
            })
        );
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in
            rt::each(VectorF32ArrayAllocator16::begin(test_cases).__i, VectorF32ArrayAllocator16::end(test_cases).__i)
        {
            for i in 0..8i32 {
                *(left as *mut f32).offset(i as isize) = *array::<f32, 16>::index_const(arr, i as usize);
                *(right as *mut f32).offset(i as isize) = *array::<f32, 16>::index_const(arr, (i + 8) as usize);
            }
            GeneratedCodeF32PtrF32F32::call(&raw mut f, left as *mut f32, right as *mut f32, output as *mut f32);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_f32(
                    *(output as *mut f32).offset(i as isize),
                    rt::max(*(left as *mut f32).offset(i as isize), *(right as *mut f32).offset(i as isize)),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_max_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF32x8MaxTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F32x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2072,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2072,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2072,
            ),
            UniquePtrMacroAssemblerX64TestF32x8MaxTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF32x8MaxTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF32x8MaxTest>::new_macro_assembler_x64_test_f32x8_max_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF32x8MaxTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F32X8_MAX_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF32x8MaxTestVtable {
        destroy: MacroAssemblerX64TestF32x8MaxTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF32x8MaxTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF32x8MaxTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = XMM0;
        let lhs = XMM1;
        let tmp = XMM2;
        Assembler::movdqu_xmm_register(masm as *mut Assembler, lhs, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        Assembler::movdqu_xmm_register(masm as *mut Assembler, dst, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
            *v
        });
        SharedMacroAssemblerBase::i16x8_ext_mul_high_s(masm as *mut SharedMacroAssemblerBase, dst, lhs, dst, tmp);
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI8PtrI8I16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        rt::object!(
            test_cases = VectorI8ArrayAllocator32::construct_from_initializer_list(InitializerListI8 {
                __begin: &[
                    array::<i8, 32> {
                        __elems: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, -1, -2, -3, -4, -5, -6, -7, -8, 9,
                            10, 11, -12, -13, 14, 15, -16
                        ]
                    },
                    array::<i8, 32> {
                        __elems: [
                            1, 1, 1, 1, 1, 1, 1, 1, 127, 126, -128, -1, 64, -64, 3, -3, 2, -2, 4, -4, 5, -5, 6, -6, 7,
                            -7, 8, -8, 9, -9, 10, -10
                        ]
                    }
                ] as *const [array<i8, 32>; 2] as *const array<i8, 32>,
                __size: 2
            })
        );
        rt::local!(left, [i8; 16]);
        rt::local!(right, [i8; 16]);
        rt::local!(output, [i16; 8]);
        for arr in
            rt::each(VectorI8ArrayAllocator32::begin(test_cases).__i, VectorI8ArrayAllocator32::end(test_cases).__i)
        {
            for i in 0..16i32 {
                *(left as *mut i8).offset(i as isize) = *array::<i8, 32>::index_const(arr, i as usize);
                *(right as *mut i8).offset(i as isize) = *array::<i8, 32>::index_const(arr, (i + 16) as usize);
            }
            GeneratedCodeI8PtrI8I16::call(&raw mut f, left as *mut i8, right as *mut i8, output as *mut i16);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(
                    (*(left as *mut i8).offset((i + 8) as isize) as i16)
                        .wrapping_mul(*(right as *mut i8).offset((i + 8) as isize) as i16),
                    *(output as *mut i16).offset(i as isize),
                );
                rt::check!(_cmp, v8_fatal, c"static_cast<int16_t>(left[i + 8] * right[i + 8]) == output[i]");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_ext_mul_high_i8x16_s_with_dst_aliasing_src2_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x8ExtMulHighI8x16SWithDstAliasingSrc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2142,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2142,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2142,
            ),
            UniquePtrMacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test>::new_macro_assembler_x64_test_i16x8_ext_mul_high_i8x16_s_with_dst_aliasing_src2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X8_EXT_MUL_HIGH_I8X16_S_WITH_DST_ALIASING_SRC2_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2TestVtable {
        destroy: MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x8ExtMulHighI8x16SWithDstAliasingSrc2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_ext_mul_test_i32(isolate: *mut Isolate, expected_op: Option<unsafe fn(i32, i32) -> isize>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<isize>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i32>()) as i32;
    let g = &raw mut output as *mut isize;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i32>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i32>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: isize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = cmp_eq_impl_isize_isize(expected, *g.offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_i16(isolate: *mut Isolate, expected_op: Option<unsafe fn(i16, i16) -> i32>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<i32>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i16>()) as i32;
    let g = &raw mut output as *mut i32;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i16>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i16>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: i32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_i8(isolate: *mut Isolate, expected_op: Option<unsafe fn(i8, i8) -> i16>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = true;
    // Calculation
    match size_of::<i16>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<i8>()) as i32;
    let g = &raw mut output as *mut i16;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i8>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i8>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: i16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = cmp_eq_impl_i16(expected, *g.offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u8(isolate: *mut Isolate, expected_op: Option<unsafe fn(u8, u8) -> u16>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<u16>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u8>()) as i32;
    let g = &raw mut output as *mut u16;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u8>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u8>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: u16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = cmp_eq_impl(expected, *g.offset(i as isize));
                rt::check!(_cmp, v8_fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u32(isolate: *mut Isolate, expected_op: Option<unsafe fn(u32, u32) -> usize>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<usize>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u32>()) as i32;
    let g = &raw mut output as *mut usize;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u32>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u32>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: usize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq_3!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn run_ext_mul_test_u16(isolate: *mut Isolate, expected_op: Option<unsafe fn(u16, u16) -> u32>) {
    if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        UniquePtrTestingAssemblerBuffer,
        buffer = allocate_assembler_buffer(
            AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
            std::ptr::null_mut::<rt::c_void>(),
            JitPermission::MapAsJittable
        )
    );
    rt::object!(
        assembler = MacroAssembler::construct(
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
            TestingAssemblerBuffer::create_view(buffer.arrow())
        )
    );
    let masm = assembler;
    let dst = YMM0;
    let lhs = XMM1;
    let rhs = XMM2;
    let tmp = YMM3;
    // Load array
    Assembler::vmovdqu(masm as *mut Assembler, lhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
        *v
    });
    Assembler::vmovdqu(masm as *mut Assembler, rhs, {
        rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
        *v
    });
    let is_signed = false;
    // Calculation
    match size_of::<u32>() {
        8 => {
            MacroAssembler::i64x4_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::i32x8_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::i16x16_ext_mul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            unreachable!();
        }
    }
    // Store result array
    Assembler::vmovdqu_operand_ymm_register(
        masm as *mut Assembler,
        {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[2], 0));
            *v
        },
        dst,
    );
    Assembler::ret(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
    print_code(isolate, desc);
    TestingAssemblerBuffer::make_executable(buffer.arrow());
    // Call the function from C++.
    let object = buffer.arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCodeUsizePtrI32::from_buffer(isolate, TestingAssemblerBuffer::start(object));
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (SIMD128_SIZE as usize / size_of::<u16>()) as i32;
    let g = &raw mut output as *mut u32;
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
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u16>() * i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u16>() * i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCodeUsizePtrI32::call(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: u32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                check_eq_2!(expected, *g.offset(i as isize), c"expected == g[i]");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16STest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16STest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_i8(isolate, Some(multiply_long_i16));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_mul_i8x16_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x16ExtMulI8x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2274,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2274,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2274,
            ),
            UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x16ExtMulI8x16STest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x16ExtMulI8x16STest>::new_macro_assembler_x64_test_i16x16_ext_mul_i8x16_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16STest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_S_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtMulI8x16STestVtable {
        destroy: MacroAssemblerX64TestI16x16ExtMulI8x16STest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x16ExtMulI8x16STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x16ExtMulI8x16STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_u8(isolate, Some(multiply_long_u16));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_mul_i8x16_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x16ExtMulI8x16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2279,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2279,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2279,
            ),
            UniquePtrMacroAssemblerX64TestI16x16ExtMulI8x16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x16ExtMulI8x16UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x16ExtMulI8x16UTest>::new_macro_assembler_x64_test_i16x16_ext_mul_i8x16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x16ExtMulI8x16UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_MUL_I8X16_U_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtMulI8x16UTestVtable {
        destroy: MacroAssemblerX64TestI16x16ExtMulI8x16UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x16ExtMulI8x16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x16ExtMulI8x16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8STest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8STest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_i16(isolate, Some(multiply_long_i32));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_mul_i16x8_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8ExtMulI16x8S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2284,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2284,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2284,
            ),
            UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8ExtMulI16x8STest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8ExtMulI16x8STest>::new_macro_assembler_x64_test_i32x8_ext_mul_i16x8_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8STest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_S_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtMulI16x8STestVtable {
        destroy: MacroAssemblerX64TestI32x8ExtMulI16x8STest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8ExtMulI16x8STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8ExtMulI16x8STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_u16(isolate, Some(multiply_long_u32));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_mul_i16x8_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8ExtMulI16x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2289,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2289,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2289,
            ),
            UniquePtrMacroAssemblerX64TestI32x8ExtMulI16x8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8ExtMulI16x8UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8ExtMulI16x8UTest>::new_macro_assembler_x64_test_i32x8_ext_mul_i16x8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI32x8ExtMulI16x8UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_MUL_I16X8_U_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtMulI16x8UTestVtable {
        destroy: MacroAssemblerX64TestI32x8ExtMulI16x8UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8ExtMulI16x8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8ExtMulI16x8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4STest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4STest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_i32(isolate, Some(multiply_long_isize));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_ext_mul_i32x4_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x4ExtMulI32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2294,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2294,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2294,
            ),
            UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x4ExtMulI32x4STest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x4ExtMulI32x4STest>::new_macro_assembler_x64_test_i64x4_ext_mul_i32x4_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4STest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_S_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x4ExtMulI32x4STestVtable {
        destroy: MacroAssemblerX64TestI64x4ExtMulI32x4STest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x4ExtMulI32x4STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x4ExtMulI32x4STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        run_ext_mul_test_u32(isolate, Some(multiply_long_usize));
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x4_ext_mul_i32x4_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x4ExtMulI32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2299,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2299,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2299,
            ),
            UniquePtrMacroAssemblerX64TestI64x4ExtMulI32x4UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x4ExtMulI32x4UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x4ExtMulI32x4UTest>::new_macro_assembler_x64_test_i64x4_ext_mul_i32x4_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x4ExtMulI32x4UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X4_EXT_MUL_I32X4_U_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x4ExtMulI32x4UTestVtable {
        destroy: MacroAssemblerX64TestI64x4ExtMulI32x4UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x4ExtMulI32x4UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x4ExtMulI32x4UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        // Calculation
        MacroAssembler::i32x8_ext_add_pairwise_i16x16_s(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeI16Ptr::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let int16_max: i16 = i16::MAX;
        rt::object!(
            test_cases = VectorI16ArrayAllocator::construct_from_initializer_list(InitializerListI16 {
                __begin: &[
                    array::<i16, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                    array::<i16, 16> {
                        __elems: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115]
                    },
                    array::<i16, 16> { __elems: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    array::<i16, 16> { __elems: [-1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16] },
                    array::<i16, 16> {
                        __elems: [
                            int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max,
                            int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max
                        ]
                    }
                ] as *const [array<i16, 16>; 5] as *const array<i16, 16>,
                __size: 5
            })
        );
        rt::local!(input, [i16; 16]);
        rt::local!(output, [i32; 8]);
        for arr in
            rt::each(VectorI16ArrayAllocator::begin(test_cases).__i, VectorI16ArrayAllocator::end(test_cases).__i)
        {
            for i in 0..16i32 {
                *(input as *mut i16).offset(i as isize) = *array::<i16, 16>::index_const(arr, i as usize);
            }
            GeneratedCodeI16Ptr::call(&raw mut f, input as *mut i16, output as *mut i32);
            for i in 0..8i32 {
                check_eq!(
                    *(output as *mut i32).offset(i as isize),
                    *(input as *mut i16).offset((2 * i) as isize) as i32
                        + *(input as *mut i16).offset((2 * i + 1) as isize) as i32,
                    c"output[i] == (int32_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8ExtAddPairwiseI16x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2304,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2304,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2304,
            ),
            UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest>::new_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STestVtable {
        destroy: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        // Calculation
        MacroAssembler::i16x16_ext_add_pairwise_i8x32_s(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeI8PtrI16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let int8_max: i8 = i8::MAX;
        rt::object!(
            test_cases = VectorI8ArrayAllocator32::construct_from_initializer_list(InitializerListI8 {
                __begin: &[
                    array::<i8, 32> {
                        __elems: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
                            25, 26, 27, 28, 29, 30, 31
                        ]
                    },
                    array::<i8, 32> {
                        __elems: [
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0, 0
                        ]
                    },
                    array::<i8, 32> {
                        __elems: [
                            -1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16, -17, 18, 19, -20, -21, 22,
                            23, -24, -25, 26, 27, -28, -29, 30, 31, 0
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
                ] as *const [array<i8, 32>; 4] as *const array<i8, 32>,
                __size: 4
            })
        );
        rt::local!(input, [i8; 32]);
        rt::local!(output, [i16; 16]);
        for arr in
            rt::each(VectorI8ArrayAllocator32::begin(test_cases).__i, VectorI8ArrayAllocator32::end(test_cases).__i)
        {
            for i in 0..32i32 {
                *(input as *mut i8).offset(i as isize) = *array::<i8, 32>::index_const(arr, i as usize);
            }
            GeneratedCodeI8PtrI16::call(&raw mut f, input as *mut i8, output as *mut i16);
            for i in 0..16i32 {
                let _cmp = cmp_eq_impl_i16(
                    *(output as *mut i16).offset(i as isize),
                    (*(input as *mut i8).offset((2 * i) as isize) as i16)
                        .wrapping_add(*(input as *mut i8).offset((2 * i + 1) as isize) as i16),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == (int16_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_s_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x16ExtAddPairwiseI8x32S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2362,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2362,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2362,
            ),
            UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest>::new_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_s_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_S_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STestVtable {
        destroy: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32STest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        // Calculation
        MacroAssembler::i32x8_ext_add_pairwise_i16x16_u(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeU16U32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let uint16_max: u16 = u16::MAX;
        rt::object!(
            test_cases = VectorU16ArrayAllocator::construct_from_initializer_list(InitializerListU16 {
                __begin: &[
                    array::<u16, 16> { __elems: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                    array::<u16, 16> {
                        __elems: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115]
                    },
                    array::<u16, 16> { __elems: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    array::<u16, 16> {
                        __elems: [
                            uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max,
                            uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max,
                            uint16_max, uint16_max
                        ]
                    }
                ] as *const [array<u16, 16>; 4] as *const array<u16, 16>,
                __size: 4
            })
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u32; 8]);
        for arr in
            rt::each(VectorU16ArrayAllocator::begin(test_cases).__i, VectorU16ArrayAllocator::end(test_cases).__i)
        {
            for i in 0..16i32 {
                *(input as *mut u16).offset(i as isize) = *array::<u16, 16>::index_const(arr, i as usize);
            }
            GeneratedCodeU16U32::call(&raw mut f, input as *mut u16, output as *mut u32);
            for i in 0..8i32 {
                check_eq_2!(
                    *(output as *mut u32).offset(i as isize),
                    (*(input as *mut u16).offset((2 * i) as isize) as u32)
                        .wrapping_add(*(input as *mut u16).offset((2 * i + 1) as isize) as u32),
                    c"output[i] == (uint32_t)(input[2 * i] + input[2 * i + 1])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8ExtAddPairwiseI16x16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2424,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2424,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2424,
            ),
            UniquePtrMacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest>::new_macro_assembler_x64_test_i32x8_ext_add_pairwise_i16x16_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_EXT_ADD_PAIRWISE_I16X16_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTestVtable {
        destroy: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8ExtAddPairwiseI16x16UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        // Calculation
        MacroAssembler::i16x16_ext_add_pairwise_i8x32_u(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeU8::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let uint8_max: u8 = u8::MAX;
        rt::object!(
            test_cases = VectorU8ArrayAllocator32::construct_from_initializer_list(InitializerListU8 {
                __begin: &[
                    array::<u8, 32> {
                        __elems: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
                            25, 26, 27, 28, 29, 30, 31
                        ]
                    },
                    array::<u8, 32> {
                        __elems: [
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0, 0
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
                ] as *const [array<u8, 32>; 3] as *const array<u8, 32>,
                __size: 3
            })
        );
        rt::local!(input, [u8; 32]);
        rt::local!(output, [u16; 16]);
        for arr in
            rt::each(VectorU8ArrayAllocator32::begin(test_cases).__i, VectorU8ArrayAllocator32::end(test_cases).__i)
        {
            for i in 0..32i32 {
                *(input as *mut u8).offset(i as isize) = *array::<u8, 32>::index_const(arr, i as usize);
            }
            GeneratedCodeU8::call(&raw mut f, input as *mut u8, output as *mut u16);
            for i in 0..16i32 {
                let _cmp = cmp_eq_impl(
                    *(output as *mut u16).offset(i as isize),
                    (*(input as *mut u8).offset((2 * i) as isize) as u16)
                        .wrapping_add(*(input as *mut u8).offset((2 * i + 1) as isize) as u16),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == (uint16_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x16ExtAddPairwiseI8x32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2481,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2481,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2481,
            ),
            UniquePtrMacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest>::new_macro_assembler_x64_test_i16x16_ext_add_pairwise_i8x32_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X16_EXT_ADD_PAIRWISE_I8X32_U_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTestVtable {
        destroy: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x16ExtAddPairwiseI8x32UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF64x4SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF64x4SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        Assembler::vmovsd(masm as *mut Assembler, XMM1, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        MacroAssembler::f64x4_splat(masm, YMM2, XMM1);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            YMM2,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF64PtrF64::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let lane_num: i32 = 4;
        let mut output = rt::room!([f64; 4]);
        let range = ValueHelper::float64_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            GeneratedCodeF64PtrF64::call(&raw mut f, &raw mut input, &raw mut output as *mut f64);
            for i in 0..lane_num {
                check_eq!(
                    0,
                    rt::memcmp(
                        &raw mut input as *const rt::c_void,
                        (&raw mut output as *mut f64).offset(i as isize) as *const rt::c_void,
                        size_of::<f64>()
                    ),
                    c"0 == std::memcmp(&input, &output[i], sizeof(double))"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f64x4_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF64x4SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F64x4Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2542,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2542,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2542,
            ),
            UniquePtrMacroAssemblerX64TestF64x4SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF64x4SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF64x4SplatTest>::new_macro_assembler_x64_test_f64x4_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF64x4SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F64X4_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF64x4SplatTestVtable {
        destroy: MacroAssemblerX64TestF64x4SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF64x4SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF64x4SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestF32x8SplatTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestF32x8SplatTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        Assembler::vmovss(masm as *mut Assembler, XMM1, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        MacroAssembler::f32x8_splat(masm, YMM2, XMM1);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            YMM2,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF32PtrF32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let lane_num: i32 = 8;
        rt::local!(output, [f32; 8]);
        let range = ValueHelper::float32_vector();
        for mut input in rt::values(range.begin(), range.end()) {
            GeneratedCodeF32PtrF32::call(&raw mut f, &raw mut input, output as *mut f32);
            for i in 0..lane_num {
                check_eq!(
                    0,
                    rt::memcmp(
                        &raw mut input as *const rt::c_void,
                        (output as *mut f32).offset(i as isize) as *const rt::c_void,
                        size_of::<f32>()
                    ),
                    c"0 == std::memcmp(&input, &output[i], sizeof(float))"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_f32x8_splat_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestF32x8SplatTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"F32x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2576,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2576,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2576,
            ),
            UniquePtrMacroAssemblerX64TestF32x8SplatTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestF32x8SplatTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestF32x8SplatTest>::new_macro_assembler_x64_test_f32x8_splat_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestF32x8SplatTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_F32X8_SPLAT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestF32x8SplatTestVtable {
        destroy: MacroAssemblerX64TestF32x8SplatTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestF32x8SplatTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestF32x8SplatTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8SConvertF32x8Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI32x8SConvertF32x8Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) || !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        let scratch = R10;
        // Load array
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        // Calculation
        MacroAssembler::i32x8_s_convert_f32x8(masm, dst, src, tmp, scratch);
        // Store result array
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        // Call the function from C++.
        let mut f = GeneratedCodeF32PtrI32::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let convert_to_int = MacroAssemblerX64TestI32x8SConvertF32x8TestTestBodyClosure { _empty: 0 };
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        let nan: f32 = f32::NAN;
        rt::object!(
            test_cases = VectorF32ArrayAllocator8::construct_from_initializer_list(InitializerListF32_8 {
                __begin: &[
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
                ] as *const [array<f32, 8>; 4] as *const array<f32, 8>,
                __size: 4
            })
        );
        rt::local!(input, [f32; 8]);
        rt::local!(output, [i32; 8]);
        for arr in
            rt::each(VectorF32ArrayAllocator8::begin(test_cases).__i, VectorF32ArrayAllocator8::end(test_cases).__i)
        {
            for i in 0..8i32 {
                *(input as *mut f32).offset(i as isize) = *array::<f32, 8>::index_const(arr, i as usize);
            }
            GeneratedCodeF32PtrI32::call(&raw mut f, input as *mut f32, output as *mut i32);
            for i in 0..8i32 {
                check_eq!(
                    *(output as *mut i32).offset(i as isize),
                    MacroAssemblerX64TestI32x8SConvertF32x8TestTestBodyClosure::call(
                        &raw const convert_to_int,
                        *(input as *mut f32).offset(i as isize) as f64
                    ),
                    c"output[i] == convert_to_int(input[i])"
                );
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i32x8_s_convert_f32x8_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI32x8SConvertF32x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I32x8SConvertF32x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2610,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2610,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2610,
            ),
            UniquePtrMacroAssemblerX64TestI32x8SConvertF32x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI32x8SConvertF32x8Test>>(TestFactoryImplVtable::<MacroAssemblerX64TestI32x8SConvertF32x8Test>::new_macro_assembler_x64_test_i32x8_s_convert_f32x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI32x8SConvertF32x8TestTestBodyClosure {
    pub _empty: u8,
}

impl MacroAssemblerX64TestI32x8SConvertF32x8TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> i32 {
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
    }
}

impl MacroAssemblerX64TestI32x8SConvertF32x8Test {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I32X8_S_CONVERT_F32X8_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI32x8SConvertF32x8TestVtable {
        destroy: MacroAssemblerX64TestI32x8SConvertF32x8Test::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI32x8SConvertF32x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI32x8SConvertF32x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8SConvertF16x8Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x8SConvertF16x8Test {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C)
            || !CpuFeatures::is_supported(CpuFeature::AVX)
            || !CpuFeatures::is_supported(CpuFeature::AVX2)
        {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        let scratch = R10;
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        MacroAssembler::i16x8_s_convert_f16x8(masm, dst, src.base, tmp, scratch);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeU16I16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let convert_to_int = MacroAssemblerX64TestI16x8SConvertF16x8TestTestBodyClosure { _empty: 0 };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let nan: f32 = f32::NAN;
        let neg_zero = bit_cast::<u32, f32>(&0x80000000);
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::object!(
            test_cases = VectorF32ArrayAllocator8::construct_from_initializer_list(InitializerListF32_8 {
                __begin: &[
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
                ] as *const [array<f32, 8>; 4] as *const array<f32, 8>,
                __size: 4
            })
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [i16; 16]);
        for arr in
            rt::each(VectorF32ArrayAllocator8::begin(test_cases).__i, VectorF32ArrayAllocator8::end(test_cases).__i)
        {
            for i in 0..8i32 {
                *(input as *mut u16).offset(i as isize) =
                    fp16_ieee_from_fp32_value(*array::<f32, 8>::index_const(arr, i as usize));
            }
            GeneratedCodeU16I16::call(&raw mut f, input as *mut u16, output as *mut i16);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl_i16(
                    *(output as *mut i16).offset(i as isize),
                    MacroAssemblerX64TestI16x8SConvertF16x8TestTestBodyClosure::call(
                        &raw const convert_to_int,
                        *array::<f32, 8>::index_const(arr, i as usize),
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == convert_to_int(arr[i])");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_s_convert_f16x8_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x8SConvertF16x8Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x8SConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2678,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2678,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2678,
            ),
            UniquePtrMacroAssemblerX64TestI16x8SConvertF16x8Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x8SConvertF16x8Test>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x8SConvertF16x8Test>::new_macro_assembler_x64_test_i16x8_s_convert_f16x8_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8SConvertF16x8TestTestBodyClosure {
    pub _empty: u8,
}

impl MacroAssemblerX64TestI16x8SConvertF16x8TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f32) -> i16 {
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
    }
}

impl MacroAssemblerX64TestI16x8SConvertF16x8Test {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X8_S_CONVERT_F16X8_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x8SConvertF16x8TestVtable {
        destroy: MacroAssemblerX64TestI16x8SConvertF16x8Test::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x8SConvertF16x8Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x8SConvertF16x8Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8TruncF16x8UTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI16x8TruncF16x8UTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C)
            || !CpuFeatures::is_supported(CpuFeature::AVX)
            || !CpuFeatures::is_supported(CpuFeature::AVX2)
        {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = YMM0;
        let src = YMM1;
        let tmp = YMM2;
        Assembler::vmovdqu_ymm_register(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        MacroAssembler::i16x8_trunc_f16x8_u(masm, dst, src.base, tmp);
        Assembler::vmovdqu_operand_ymm_register(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeU16U16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let convert_to_uint = MacroAssemblerX64TestI16x8TruncF16x8UTestTestBodyClosure { _empty: 0 };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let nan: f32 = f32::NAN;
        let neg_zero = bit_cast::<u32, f32>(&0x80000000);
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::object!(
            test_cases = VectorF32ArrayAllocator8::construct_from_initializer_list(InitializerListF32_8 {
                __begin: &[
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
                ] as *const [array<f32, 8>; 4] as *const array<f32, 8>,
                __size: 4
            })
        );
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u16; 16]);
        for arr in
            rt::each(VectorF32ArrayAllocator8::begin(test_cases).__i, VectorF32ArrayAllocator8::end(test_cases).__i)
        {
            for i in 0..8i32 {
                *(input as *mut u16).offset(i as isize) =
                    fp16_ieee_from_fp32_value(*array::<f32, 8>::index_const(arr, i as usize));
            }
            GeneratedCodeU16U16::call(&raw mut f, input as *mut u16, output as *mut u16);
            for i in 0..8i32 {
                let _cmp = cmp_eq_impl(
                    *(output as *mut u16).offset(i as isize),
                    MacroAssemblerX64TestI16x8TruncF16x8UTestTestBodyClosure::call(
                        &raw const convert_to_uint,
                        fp16_ieee_to_fp32_value(*(input as *mut u16).offset(i as isize)),
                    ),
                );
                rt::check!(_cmp, v8_fatal, c"output[i] == convert_to_uint(fp16_ieee_to_fp32_value(input[i]))");
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i16x8_trunc_f16x8_u_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI16x8TruncF16x8UTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I16x8TruncF16x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2750,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2750,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2750,
            ),
            UniquePtrMacroAssemblerX64TestI16x8TruncF16x8UTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI16x8TruncF16x8UTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestI16x8TruncF16x8UTest>::new_macro_assembler_x64_test_i16x8_trunc_f16x8_u_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI16x8TruncF16x8UTestTestBodyClosure {
    pub _empty: u8,
}

impl MacroAssemblerX64TestI16x8TruncF16x8UTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f32) -> u16 {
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
    }
}

impl MacroAssemblerX64TestI16x8TruncF16x8UTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I16X8_TRUNC_F16X8_U_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI16x8TruncF16x8UTestVtable {
        destroy: MacroAssemblerX64TestI16x8TruncF16x8UTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI16x8TruncF16x8UTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI16x8TruncF16x8UTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestCvtpd2phTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestCvtpd2phTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C) || !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            assembler = MacroAssembler::construct(
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = XMM0;
        let src = XMM1;
        let tmp = R8;
        Assembler::vmovsd(masm as *mut Assembler, src, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        MacroAssembler::cvtpd2ph(masm, dst, src, tmp);
        Assembler::vmovss_operand(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            dst,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut desc);
        print_code(isolate, desc);
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeF64PtrU16::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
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
        rt::object!(
            test_cases = VectorF64Allocator::construct_from_initializer_list(initializer_list::<f64> {
                __begin: &[
                    8.940696716308592e-8f64,
                    0.000060945749282836914,
                    0.00006094574928283692,
                    0.000061035154431010596,
                    0.00006103515625,
                    0.0000610649585723877,
                    0.00006106495857238771,
                    0.00006112456321716307,
                    -999.75,
                    2.980232594040899e-8,
                    2.9802320611338473e-8,
                    65536.0,
                    2049.0,
                    2051.0,
                    0.00006103515625,
                    0.00006097555160522461,
                    5.960464477539063e-8,
                    2.9802322387695312e-8,
                    2.980232238769532e-8,
                    8.940696716308594e-8,
                    1.4901161193847656e-7,
                    1.490116119384766e-7,
                    65504.0,
                    6.552e04,
                    65519.99999999999,
                    0.000061005353927612305,
                    0.0000610053539276123
                ] as *const [f64; 27] as *const f64,
                __size: 27
            })
        );
        let mut input = 0.0f64;
        let mut output = rt::room!([u16; 2]);
        for val in rt::each(VectorF64Allocator::begin(test_cases).__i, VectorF64Allocator::end(test_cases).__i) {
            input = *val;
            GeneratedCodeF64PtrU16::call(&raw mut f, &raw mut input, &raw mut output as *mut u16);
            let _cmp = cmp_eq_impl(output[0], double_to_float16(*val));
            rt::check!(_cmp, v8_fatal, c"output[0] == DoubleToFloat16(val)");
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_cvtpd2ph_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestCvtpd2phTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Cvtpd2ph".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2821,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2821,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2821,
            ),
            UniquePtrMacroAssemblerX64TestCvtpd2phTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestCvtpd2phTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestCvtpd2phTest>::new_macro_assembler_x64_test_cvtpd2ph_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestCvtpd2phTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_CVTPD2PH_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestCvtpd2phTestVtable {
        destroy: MacroAssemblerX64TestCvtpd2phTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestCvtpd2phTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestCvtpd2phTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for i64x2_shr_s with shift count 63:
        //   - x64: 2-instruction sequence: pshufd/vpshufd + psrad/vpsrad
        let size_63: i32;
        {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            rt::object!(
                masm = MacroAssembler::construct(
                    isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM0, {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
                *v
            });
            SharedMacroAssemblerBase::i64x2_shr_s_pre_avx10(
                masm as *mut SharedMacroAssemblerBase,
                XMM0,
                XMM0,
                63,
                XMM1,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                    *v
                },
                XMM0,
            );
            Assembler::ret(masm as *mut Assembler, 0);
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
            size_63 = desc.instr_size;
            // Run and assert correctness
            TestingAssemblerBuffer::make_executable(buffer.arrow());
            let mut f = GeneratedCodeIsizePtr::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            });
            let mut input: [isize; 2] = [1, -2];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCodeIsizePtr::call(&raw mut f, &raw mut input as *mut isize, &raw mut output as *mut isize);
            let _cmp = cmp_eq_impl_isize_isize(output[0], 1 >> 63);
            rt::check!(_cmp, v8_fatal, c"output[0] == static_cast<int64_t>(1) >> 63");
            let _cmp = cmp_eq_impl_isize_isize(output[1], -2 >> 63);
            rt::check!(_cmp, v8_fatal, c"output[1] == static_cast<int64_t>(-2) >> 63");
        }
        let size_other: i32;
        {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            rt::object!(
                masm = MacroAssembler::construct(
                    isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM0, {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
                *v
            });
            SharedMacroAssemblerBase::i64x2_shr_s_pre_avx10(
                masm as *mut SharedMacroAssemblerBase,
                XMM0,
                XMM0,
                13,
                XMM1,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                    *v
                },
                XMM0,
            );
            Assembler::ret(masm as *mut Assembler, 0);
            let mut desc = CodeDesc::new();
            Assembler::get_code_isolate(masm as *mut Assembler, isolate, &raw mut desc);
            size_other = desc.instr_size;
            // Run and assert correctness
            TestingAssemblerBuffer::make_executable(buffer.arrow());
            let mut f = GeneratedCodeIsizePtr::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
                let object = buffer.arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(object)
            });
            let mut input: [isize; 2] = [isize::MAX, isize::MIN];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCodeIsizePtr::call(&raw mut f, &raw mut input as *mut isize, &raw mut output as *mut isize);
            let _cmp = cmp_eq_impl_isize_isize(output[0], isize::MAX >> 13);
            rt::check!(_cmp, v8_fatal, c"output[0] == std::numeric_limits<int64_t>::max() >> 13");
            let _cmp = cmp_eq_impl_isize_isize(output[1], isize::MIN >> 13);
            rt::check!(_cmp, v8_fatal, c"output[1] == std::numeric_limits<int64_t>::min() >> 13");
        }
        check_lt!(size_63, size_other, c"size_63 < size_other");
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION_63_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i64x2_shr_s_sign_replication_63_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION_63_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI64x2ShrSSignReplication63Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I64x2ShrS_SignReplication_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2916,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2916,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2916,
            ),
            UniquePtrMacroAssemblerX64TestI64x2ShrSSignReplication63Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI64x2ShrSSignReplication63Test>>(TestFactoryImplVtable::<MacroAssemblerX64TestI64x2ShrSSignReplication63Test>::new_macro_assembler_x64_test_i64x2_shr_s_sign_replication_63_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestI64x2ShrSSignReplication63Test {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I64X2_SHR_S_SIGN_REPLICATION63_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI64x2ShrSSignReplication63TestVtable {
        destroy: MacroAssemblerX64TestI64x2ShrSSignReplication63Test::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI64x2ShrSSignReplication63Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI64x2ShrSSignReplication63Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for i8x16_shr_s with shift count 7:
        //   - x64: instruction sequence: pxor/vpxor + pcmpgtb/vpcmpgtb +
        //   (if necessary based on register choices) movaps/vmovaps
        let run_test = MacroAssemblerX64TestI8x16ShrSSignReplication7TestTestBodyClosure { this_: this, isolate };
        check_lt!(
            MacroAssemblerX64TestI8x16ShrSSignReplication7TestTestBodyClosure::call(&raw const run_test, 7),
            MacroAssemblerX64TestI8x16ShrSSignReplication7TestTestBodyClosure::call(&raw const run_test, 3),
            c"run_test(7) < run_test(3)"
        );
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION_7_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_i8x16_shr_s_sign_replication_7_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION_7_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestI8x16ShrSSignReplication7Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"I8x16ShrS_SignReplication_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    2976,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2976,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2976,
            ),
            UniquePtrMacroAssemblerX64TestI8x16ShrSSignReplication7Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestI8x16ShrSSignReplication7Test>>(TestFactoryImplVtable::<MacroAssemblerX64TestI8x16ShrSSignReplication7Test>::new_macro_assembler_x64_test_i8x16_shr_s_sign_replication_7_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestI8x16ShrSSignReplication7TestTestBodyClosure {
    pub this_: *mut MacroAssemblerX64TestI8x16ShrSSignReplication7Test,
    pub isolate: *mut Isolate,
}

impl MacroAssemblerX64TestI8x16ShrSSignReplication7TestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, shift: u8) -> i32 {
        rt::scoped!(
            UniquePtrTestingAssemblerBuffer,
            buffer = allocate_assembler_buffer(
                AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                std::ptr::null_mut::<rt::c_void>(),
                JitPermission::MapAsJittable
            )
        );
        rt::object!(
            masm = MacroAssembler::construct(
                (*this).isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::from_move(true),
                TestingAssemblerBuffer::create_view(buffer.arrow())
            )
        );
        Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM0, {
            rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
            *v
        });
        SharedMacroAssemblerBase::i8x16_shr_s(masm as *mut SharedMacroAssemblerBase, XMM0, XMM0, shift, XMM1);
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                *v
            },
            XMM0,
        );
        Assembler::ret(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::get_code_isolate(masm as *mut Assembler, (*this).isolate, &raw mut desc);
        // Run and assert correctness
        TestingAssemblerBuffer::make_executable(buffer.arrow());
        let mut f = GeneratedCodeI8PtrI8::from_buffer(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate((*this).this_ as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), {
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            TestingAssemblerBuffer::start(object)
        });
        let mut input: [i8; 16] = [1, -2, 127, -128, 0, -1, 42, -42, 10, -20, 30, -40, 50, -60, 70, -80];
        let mut output: [i8; 16] = [0; 16];
        GeneratedCodeI8PtrI8::call(&raw mut f, &raw mut input as *mut i8, &raw mut output as *mut i8);
        for i in 0..16i32 {
            let _cmp = cmp_eq_impl_i8_i8(
                *(&raw mut output as *mut i8).offset(i as isize),
                (*(&raw mut input as *mut i8).offset(i as isize) as i32).wrapping_shr(shift as u32) as i8,
            );
            rt::check!(_cmp, v8_fatal, c"output[i] == static_cast<int8_t>(input[i] >> shift)");
        }
        desc.instr_size
    }
}

impl MacroAssemblerX64TestI8x16ShrSSignReplication7Test {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_I8X16_SHR_S_SIGN_REPLICATION7_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestI8x16ShrSSignReplication7TestVtable {
        destroy: MacroAssemblerX64TestI8x16ShrSSignReplication7Test::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestI8x16ShrSSignReplication7Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestI8x16ShrSSignReplication7Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64TestPshufdOptimizationTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl MacroAssemblerX64TestPshufdOptimizationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let _handles = rt::scoped(HandleScope::new(isolate));
        let xmm_regs: [XMMRegister; 16] =
            [XMM0, XMM1, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMM10, XMM11, XMM12, XMM13, XMM14, XMM15];
        for dst in rt::values_in(&raw const xmm_regs) {
            for src in rt::values_in(&raw const xmm_regs) {
                rt::scoped!(
                    UniquePtrTestingAssemblerBuffer,
                    buffer = allocate_assembler_buffer(
                        AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                        std::ptr::null_mut::<rt::c_void>(),
                        JitPermission::MapAsJittable
                    )
                );
                rt::object!(
                    masm = MacroAssembler::construct(
                        isolate,
                        StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
                        TestingAssemblerBuffer::create_view(buffer.arrow())
                    )
                );
                let size_before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
                SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, dst, src, 0);
                let size = AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(size_before);
                let code = AssemblerBase::buffer_start(masm as *const AssemblerBase).offset(size_before as isize);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"size".as_ptr(),
                        c"5".as_ptr(),
                        &raw const size,
                        &5,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                3035,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                if src.base.code() > 7 {
                    // When src is in xmm8-xmm15, VPBROADCASTD is 5 bytes:
                    // 3-byte VEX prefix (0xC4) + opcode 0x58 + ModR/M
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC4".as_ptr(),
                            code.add(0),
                            &0xC4,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3040,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[3]".as_ptr(),
                            c"0x58".as_ptr(),
                            code.add(3),
                            &0x58,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3041,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else {
                    // When src is in xmm0-xmm7, VPSHUFD is 5 bytes:
                    // 2-byte VEX prefix (0xC5) + opcode 0x70 + ModR/M + imm8(0x00)
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC5".as_ptr(),
                            code.add(0),
                            &0xC5,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3045,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[2]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(2),
                            &0x70,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3046,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[4]".as_ptr(),
                            c"0x00".as_ptr(),
                            code.add(4),
                            &0,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3047,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
            }
        }
        // Non-zero shuffle should always emit VPSHUFD
        for dst in rt::values_in(&raw const xmm_regs) {
            for src in rt::values_in(&raw const xmm_regs) {
                rt::scoped!(
                    UniquePtrTestingAssemblerBuffer,
                    buffer = allocate_assembler_buffer(
                        AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                        std::ptr::null_mut::<rt::c_void>(),
                        JitPermission::MapAsJittable
                    )
                );
                rt::object!(
                    masm = MacroAssembler::construct(
                        isolate,
                        StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
                        TestingAssemblerBuffer::create_view(buffer.arrow())
                    )
                );
                let size_before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
                SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, dst, src, 0x55);
                let size = AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(size_before);
                let code = AssemblerBase::buffer_start(masm as *const AssemblerBase).offset(size_before as isize);
                if src.base.code() > 7 {
                    // 3-byte VEX (0xC4) + opcode 0x70 + ModR/M + imm8
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"size".as_ptr(),
                            c"6".as_ptr(),
                            &raw const size,
                            &6,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3068,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC4".as_ptr(),
                            code.add(0),
                            &0xC4,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3069,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[3]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(3),
                            &0x70,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3070,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[5]".as_ptr(),
                            c"0x55".as_ptr(),
                            code.add(5),
                            &0x55,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3071,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                } else {
                    // 2-byte VEX (0xC5) + opcode 0x70 + ModR/M + imm8
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"size".as_ptr(),
                            c"5".as_ptr(),
                            &raw const size,
                            &5,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3074,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC5".as_ptr(),
                            code.add(0),
                            &0xC5,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3075,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[2]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(2),
                            &0x70,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3076,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<u8, i32>(
                            &raw mut gtest_ar,
                            c"code[4]".as_ptr(),
                            c"0x55".as_ptr(),
                            code.add(4),
                            &0x55,
                        );
                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct(
                                    t_2.p(),
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3077,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                }
            }
        }
        // Verify functional execution correctness of pshufd(dst, src, 0)
        {
            rt::scoped!(
                UniquePtrTestingAssemblerBuffer,
                buffer = allocate_assembler_buffer(
                    AssemblerBase::DEFAULT_BUFFER_SIZE as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    JitPermission::MapAsJittable
                )
            );
            rt::object!(
                masm = MacroAssembler::construct(
                    isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::from_move(false),
                    TestingAssemblerBuffer::create_view(buffer.arrow())
                )
            );
            // Save callee-saved registers on Windows x64 (xmm6-xmm15 are non-volatile).
            MacroAssembler::allocate_stack_space_i32(masm, 3 * SIMD128_SIZE);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 0 * SIMD128_SIZE));
                    *v
                },
                XMM8,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 1 * SIMD128_SIZE));
                    *v
                },
                XMM9,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct(RSP, 2 * SIMD128_SIZE));
                    *v
                },
                XMM10,
            );
            // Test combinations: high-high, high-low, low-high, low-low
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM8, {
                rt::local!(v = Operand::construct((*C_ARG_REGS.p())[0], 0));
                *v
            });
            SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, XMM9, XMM8, 0); // src > 7: vpbroadcastd
            SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, XMM0, XMM8, 0); // src > 7: vpbroadcastd
            SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, XMM10, XMM0, 0); // src <= 7: vpshufd
            SharedMacroAssemblerBase::pshufd(masm as *mut SharedMacroAssemblerBase, XMM1, XMM0, 0); // src <= 7: vpshufd
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 0));
                    *v
                },
                XMM9,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 16));
                    *v
                },
                XMM0,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 32));
                    *v
                },
                XMM10,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v = Operand::construct((*C_ARG_REGS.p())[1], 48));
                    *v
                },
                XMM1,
            );
            // Restore callee-saved registers.
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM8, {
                rt::local!(v = Operand::construct(RSP, 0 * SIMD128_SIZE));
                *v
            });
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM9, {
                rt::local!(v = Operand::construct(RSP, 1 * SIMD128_SIZE));
                *v
            });
            Assembler::movdqu_xmm_register(masm as *mut Assembler, XMM10, {
                rt::local!(v = Operand::construct(RSP, 2 * SIMD128_SIZE));
                *v
            });
            Assembler::addq::<Register, Immediate>(masm as *mut Assembler, RSP, Immediate::new(3 * SIMD128_SIZE));
            Assembler::ret(masm as *mut Assembler, 0);
            TestingAssemblerBuffer::make_executable(buffer.arrow());
            let object = buffer.arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCodeU32Ptr::from_buffer(isolate, TestingAssemblerBuffer::start(object));
            let mut input: [u32; 4] = [0x12345678, 0x9ABCDEF0, 0x13579BDF, 0x2468ACE0];
            let mut output: [u32; 16] = [0; 16];
            GeneratedCodeU32Ptr::call(&raw mut f, &raw mut input as *const u32, &raw mut output as *mut u32);
            for i in 0..16i32 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare_u32(
                        &raw mut gtest_ar,
                        c"output[i]".as_ptr(),
                        c"input[0]".as_ptr(),
                        (&raw mut output as *mut u32).offset(i as isize),
                        &raw const input[0],
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                3122,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_macro_assembler_x64_test_pshufd_optimization_test_test_info() {
    *MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrMacroAssemblerX64TestPshufdOptimizationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PshufdOptimization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    3012,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                3012,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                3012,
            ),
            UniquePtrMacroAssemblerX64TestPshufdOptimizationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<MacroAssemblerX64TestPshufdOptimizationTest>>(TestFactoryImplVtable::<MacroAssemblerX64TestPshufdOptimizationTest>::new_macro_assembler_x64_test_pshufd_optimization_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64TestPshufdOptimizationTest {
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
            &raw const MACRO_ASSEMBLER_X64_TEST_PSHUFD_OPTIMIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64TestPshufdOptimizationTestVtable {
        destroy: MacroAssemblerX64TestPshufdOptimizationTest::destroy,
        delete: |p0| unsafe {
            MacroAssemblerX64TestPshufdOptimizationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MacroAssemblerX64TestPshufdOptimizationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
