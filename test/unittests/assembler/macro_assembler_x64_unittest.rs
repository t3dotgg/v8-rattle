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

use crate::include::v8_internal::kSmiTagMask;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1bca_31bca, __Cr_unique_ptr_3b15_f4e3004397463b15, __Cr_unique_ptr_6a87_36a87,
    __Cr_unique_ptr_9d19_09d19, __Cr_unique_ptr_ca6b_0ca6b, __Cr_unique_ptr_da90_fda90, __Cr_unique_ptr_e6b1_6e6b1,
    __Cr_unique_ptr_e90d_be90d, make_unique_T_712, unique_ptr_0524, unique_ptr_07f2, unique_ptr_10a3, unique_ptr_1f42,
    unique_ptr_24bf, unique_ptr_33f1, unique_ptr_37ad, unique_ptr_3df0, unique_ptr_47ff, unique_ptr_49c2,
    unique_ptr_4f0e, unique_ptr_56ad, unique_ptr_5f09, unique_ptr_5fa9, unique_ptr_6649, unique_ptr_673a,
    unique_ptr_6bf8, unique_ptr_726b, unique_ptr_757b, unique_ptr_7970, unique_ptr_7a3f, unique_ptr_88f6,
    unique_ptr_9fa8, unique_ptr_DeathTest, unique_ptr_a313, unique_ptr_acd6, unique_ptr_bfbb, unique_ptr_c351,
    unique_ptr_c418, unique_ptr_c750, unique_ptr_c932, unique_ptr_c9b0, unique_ptr_d0e4, unique_ptr_d72a,
    unique_ptr_e577, unique_ptr_ebaa, unique_ptr_f0e0,
};
use crate::lib::__vector::vector::{
    vector_array_f32_16, vector_array_f32_8, vector_array_f64_8, vector_array_i16_16, vector_array_i8_32,
    vector_array_u16_16, vector_array_u8_32, vector_array_usize_12, vector_array_usize_4, vector_array_usize_8,
    vector_f64,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::{
    initializer_list, initializer_list_array_f32_16, initializer_list_array_f32_8, initializer_list_array_f64_8,
    initializer_list_array_i16_16, initializer_list_array_i8_32, initializer_list_array_u16_16,
    initializer_list_array_u8_32, initializer_list_array_usize_12, initializer_list_array_usize_4,
    initializer_list_array_usize_8,
};
use crate::lib::string::string;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_d0d1d, base_CmpEQImpl_T_T_424_eb435,
};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, builtin_call_jump_mode};
use crate::src::codegen::bailout_reason::abort_reason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{AVX, AVX2, CpuFeatures, F16C};
use crate::src::codegen::label::Label;
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::reloc_info::{RelocInfo, RelocIterator, RelocIteratorBase};
use crate::src::codegen::shared_ia32_x64::macro_assembler_shared_ia32_x64::{
    SharedMacroAssemblerBase, SharedMacroAssembler_MacroAssembler,
};
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Immediate, NegateCondition, Operand, greater_equal, less_equal, not_equal, times_system_pointer_size,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    Register, XMMRegister, kCArgRegs, kPtrComprCageBaseRegister, kRootRegister, kScratchRegister, kScratchSimd256Reg,
    r10, r13, r14, r8, r9, rax, rbp, rbx, rcx, rdx, rsp, xmm0, xmm1, xmm10, xmm11, xmm12, xmm13, xmm14, xmm15, xmm2,
    xmm3, xmm4, xmm5, xmm6, xmm7, xmm8, xmm9, ymm0, ymm1, ymm2, ymm3, ymm4,
};
use crate::src::common::globals::{
    AllocationHint, DeoptimizeKind, allocation_type, deoptimize_kind, kDeoptimizeKindCount, kDoubleSize, kFloat16Size,
    kFloatSize, kIntSize, kMaxInt, kMaxInt16, kMaxUInt16, kMinInt, kMinInt16, kSimd128Size, kSimd256Size,
    kSystemPointerSize,
};
use crate::src::copies::base::logging::{CmpEQImpl_isize_isize, CmpNEImpl_Register_ref_Register_ref};
use crate::src::deoptimizer::deoptimizer::Deoptimizer;
use crate::src::deoptimizer::x64::deoptimizer_x64::{Deoptimizer_kEagerDeoptExitSize, Deoptimizer_kLazyDeoptExitSize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCode_i32_f32_ptr_f32_ptr, GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr, GeneratedCode_i32_f32_ptr_i32_ptr,
    GeneratedCode_i32_f64_ptr_f64_ptr, GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr, GeneratedCode_i32_f64_ptr_u16_ptr,
    GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr, GeneratedCode_i32_i16_ptr_i32_ptr,
    GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr, GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr,
    GeneratedCode_i32_i8_ptr_i16_ptr, GeneratedCode_i32_i8_ptr_i8_ptr, GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr,
    GeneratedCode_i32_isize_4703, GeneratedCode_i32_isize_ptr_isize_ptr, GeneratedCode_i32_u16_ptr_i16_ptr,
    GeneratedCode_i32_u16_ptr_u16_ptr, GeneratedCode_i32_u16_ptr_u32_ptr, GeneratedCode_i32_u8_ptr_u16_ptr,
    GeneratedCode_i32_usize_ptr_37c0, GeneratedCode_i32_usize_ptr_d7e2, GeneratedCode_void_const_u32_ptr_u32_ptr,
    GeneratedCode_void_i32, internal_GeneratedCode_f6563,
};
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::{Factory, Factory_CodeBuilder};
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::DoubleToFloat16;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::utils::allocation::jit_permission;
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, TestingAssemblerBuffer};
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref;
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_b471, CmpEQImpl_i16_i16};
use crate::test_::unittests::copies::src::utils::utils::{
    MultiplyLong_i16_i8, MultiplyLong_i32_i16, MultiplyLong_isize_i32, MultiplyLong_u16_u8, MultiplyLong_u32_u16,
    MultiplyLong_usize_u32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::fp16::src::include::fp16::fp16::{fp16_ieee_from_fp32_value, fp16_ieee_to_fp32_value};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn PrintCode(isolate: *mut Isolate, desc: CodeDesc) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_TestHardAbort_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_TestHardAbort_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_TestHardAbort_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_TestHardAbort_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_TestHardAbort_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_TestHardAbort_Test_vtable {
        destroy: MacroAssemblerX64Test_TestHardAbort_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_TestHardAbort_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_TestHardAbort_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_TestHardAbort_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_TestHardAbort_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        MacroAssemblerBase::set_abort_hard(masm as *mut MacroAssemblerBase, true);
        MacroAssembler::Abort(masm, abort_reason::kNoReason);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_FromBuffer_Isolate_ptr_u8_ptr_e492f(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ f.Call(); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_2.p(),
                                if FlagValues::debug_code.to_bool() {
                                    c"abort: no reason".as_ptr()
                                } else {
                                    rt::EMPTY.as_ptr()
                                },
                            );
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_Call_b2755(&raw mut f);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        86,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static MacroAssemblerX64Test_TestHardAbort_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_TestHardAbort_Test_test_info_() {
    *MacroAssemblerX64Test_TestHardAbort_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ebaa);
            string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestHardAbort".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    71,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    71,
                ),
                unique_ptr_ebaa::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_TestHardAbort_Test>>(
                        TestFactoryImpl::<MacroAssemblerX64Test_TestHardAbort_Test>::internal_new_dbcfb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MacroAssemblerX64Test_TestHardAbort_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_TestCheck_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_TestCheck_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_TestCheck_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_TestCheck_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_TestCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_TestCheck_Test_vtable {
        destroy: MacroAssemblerX64Test_TestCheck_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_TestCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_TestCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_TestCheck_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_TestCheck_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor_AssemblerOptions_ref(
            masm,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        MacroAssemblerBase::set_abort_hard(masm as *mut MacroAssemblerBase, true);
        // Fail if the first parameter is 17.
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(17));
        Assembler::cmpl_Register_Register(masm as *mut Assembler, rax, (*kCArgRegs.p())[0]);
        MacroAssembler::Check(masm, not_equal, abort_reason::kNoReason);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_void_i32::internal_FromBuffer_Isolate_ptr_u8_ptr_4453e(
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        GeneratedCode_void_i32::internal_Call_i32_fa254(&raw mut f, 0);
        GeneratedCode_void_i32::internal_Call_i32_fa254(&raw mut f, 18);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ f.Call(17); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(
                                t_2.p(),
                                if FlagValues::debug_code.to_bool() {
                                    c"abort: no reason".as_ptr()
                                } else {
                                    rt::EMPTY.as_ptr()
                                },
                            );
                            t_2.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                GeneratedCode_void_i32::internal_Call_i32_fa254(&raw mut f, 17);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                        110,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static MacroAssemblerX64Test_TestCheck_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_TestCheck_Test_test_info_() {
    *MacroAssemblerX64Test_TestCheck_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_da90_fda90);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_da90_fda90::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_TestCheck_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_TestCheck_Test,
                    >::internal_new_bba3d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_TestCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn EntryCode(masm: *mut MacroAssembler) {
    // Smi constant register is callee save.
    Assembler::pushq_Register(masm as *mut Assembler, kRootRegister);
    Assembler::pushq_Register(masm as *mut Assembler, kPtrComprCageBaseRegister);
    MacroAssembler::InitializeRootRegister(masm);
}

pub unsafe fn ExitCode(masm: *mut MacroAssembler) {
    Assembler::popq_Register(masm as *mut Assembler, kPtrComprCageBaseRegister);
    Assembler::popq_Register(masm as *mut Assembler, kRootRegister);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_Smi_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_Smi_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_Smi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_Smi_Test_VTABLE: rt::Const<(rt::VTable<MacroAssemblerX64Test_Smi_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MacroAssemblerX64Test_Smi_Test_vtable {
            destroy: MacroAssemblerX64Test_Smi_Test::dtor,
            delete: |p0| unsafe {
                MacroAssemblerX64Test_Smi_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: MacroAssemblerX64Test_Smi_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl MacroAssemblerX64Test_Smi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_Smi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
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
            Smi::kMaxValue as isize,
            Smi::kMaxValue as isize + 1,
            Smi::kMinValue as isize,
            Smi::kMinValue as isize - 1,
        ];
        // clang-format on
        let test_number_count: i32 = 15;
        for i in 0..test_number_count {
            let number = *(&raw mut test_numbers as *mut isize).offset(i as isize);
            let is_valid = Smi::IsValid_isize(number);
            let is_in_range = number >= Smi::kMinValue as isize && number <= Smi::kMaxValue as isize;
            let _cmp = CmpEQImpl_bool_bool(is_in_range, is_valid);
            rt::check!(_cmp, V8_Fatal, c"is_in_range == is_valid");
            if is_valid {
                let smi_from_intptr = Smi::FromIntptr(number);
                if number as i32 as isize == number {
                    // Is a 32-bit int.
                    let smi_from_int = Smi::FromInt(number as i32);
                    let _cmp = CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(smi_from_int, smi_from_intptr);
                    rt::check!(_cmp, V8_Fatal, c"smi_from_int == smi_from_intptr");
                }
                let smi_value = smi_from_intptr.value() as isize;
                let _cmp = CmpEQImpl_isize_isize(number, smi_value);
                rt::check!(_cmp, V8_Fatal, c"number == smi_value");
            }
        }
    }
}

pub static MacroAssemblerX64Test_Smi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_Smi_Test_test_info_() {
    *MacroAssemblerX64Test_Smi_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f09);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Smi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                163,
            ),
            unique_ptr_5f09::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_Smi_Test>>(TestFactoryImpl::<
                    MacroAssemblerX64Test_Smi_Test,
                >::internal_new_1ecf0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_Smi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn TestMoveSmi(masm: *mut MacroAssembler, exit: *mut Label, id: i32, value: Tagged_Smi) {
    Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id));
    MacroAssembler::Move_Register_Tagged_Smi(masm, rcx, value);
    MacroAssembler::Move_Register_isize(masm, rdx, value.base.ptr() as isize);
    Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
}

/// Test that we can move a Smi value literally into a register.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiMove_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiMove_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SmiMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SmiMove_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_SmiMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SmiMove_Test_vtable {
        destroy: MacroAssemblerX64Test_SmiMove_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SmiMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SmiMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SmiMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SmiMove_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that we can move a Smi value literally into a register.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler; // Create a pointer for the __ macro.
        EntryCode(masm);
        let mut exit = Label::new();
        TestMoveSmi(masm, &raw mut exit, 1, Smi::zero());
        TestMoveSmi(masm, &raw mut exit, 2, Smi::FromInt(127));
        TestMoveSmi(masm, &raw mut exit, 3, Smi::FromInt(128));
        TestMoveSmi(masm, &raw mut exit, 4, Smi::FromInt(255));
        TestMoveSmi(masm, &raw mut exit, 5, Smi::FromInt(256));
        TestMoveSmi(masm, &raw mut exit, 6, Smi::FromInt(0xFFFF - 1));
        TestMoveSmi(masm, &raw mut exit, 7, Smi::FromInt(0xFFFF));
        TestMoveSmi(masm, &raw mut exit, 8, Smi::FromInt(0xFFFF + 1));
        TestMoveSmi(masm, &raw mut exit, 9, Smi::FromInt(Smi::kMaxValue));
        TestMoveSmi(masm, &raw mut exit, 10, Smi::FromInt(-1));
        TestMoveSmi(masm, &raw mut exit, 11, Smi::FromInt(-128));
        TestMoveSmi(masm, &raw mut exit, 12, Smi::FromInt(-129));
        TestMoveSmi(masm, &raw mut exit, 13, Smi::FromInt(-256));
        TestMoveSmi(masm, &raw mut exit, 14, Smi::FromInt(-257));
        TestMoveSmi(masm, &raw mut exit, 15, Smi::FromInt(-0xFFFF + 1));
        TestMoveSmi(masm, &raw mut exit, 16, Smi::FromInt(0xFFFFi32.wrapping_neg()));
        TestMoveSmi(masm, &raw mut exit, 17, Smi::FromInt(-0xFFFF - 1));
        TestMoveSmi(masm, &raw mut exit, 18, Smi::FromInt(Smi::kMinValue));
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SmiMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SmiMove_Test_test_info_() {
    *MacroAssemblerX64Test_SmiMove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f42);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                200,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                200,
            ),
            unique_ptr_1f42::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SmiMove_Test>>(TestFactoryImpl::<
                    MacroAssemblerX64Test_SmiMove_Test,
                >::internal_new_1e31e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SmiMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn TestSmiCompare(masm: *mut MacroAssembler, exit: *mut Label, id: i32, x: i32, y: i32) {
    MacroAssembler::Move_Register_Tagged_Smi(masm, rcx, Smi::FromInt(x));
    Assembler::movq_Register_Register(masm as *mut Assembler, r8, rcx);
    MacroAssembler::Move_Register_Tagged_Smi(masm, rdx, Smi::FromInt(y));
    Assembler::movq_Register_Register(masm as *mut Assembler, r9, rdx);
    MacroAssembler::SmiCompare_Register_Register(masm, rcx, rdx);
    if x < y {
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(1)));
        Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, exit, Label::kFar);
    } else if x > y {
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(2)));
        Assembler::j_Label_ptr(masm as *mut Assembler, less_equal, exit, Label::kFar);
    } else {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(x, y);
        rt::check!(_cmp, V8_Fatal, c"x == y");
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(3)));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    }
    // In this build config we clobber SMIs to stress test consumers, thus
    // SmiCompare can actually change unused bits.

    Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(4)));
    Assembler::cmpq_Register_Register(masm as *mut Assembler, rcx, r8);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::cmpq_Register_Register(masm as *mut Assembler, rdx, r9);
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    if x != y {
        MacroAssembler::SmiCompare_Register_Register(masm, rdx, rcx);
        if y < x {
            Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(9)));
            Assembler::j_Label_ptr(masm as *mut Assembler, greater_equal, exit, Label::kFar);
        } else {
            rt::check!(y > x, V8_Fatal, c"y > x");
            Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(10)));
            Assembler::j_Label_ptr(masm as *mut Assembler, less_equal, exit, Label::kFar);
        }
    } else {
        Assembler::cmpq_Register_Register(masm as *mut Assembler, rcx, rcx);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id.wrapping_add(11)));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::cmpq_Register_Register(masm as *mut Assembler, rcx, r8);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    }
}

/// Test that we can compare smis for equality (and more).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiCompare_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiCompare_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SmiCompare_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SmiCompare_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_SmiCompare_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SmiCompare_Test_vtable {
        destroy: MacroAssemblerX64Test_SmiCompare_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SmiCompare_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SmiCompare_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SmiCompare_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SmiCompare_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that we can compare smis for equality (and more).
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            (2 * AssemblerBase::kDefaultBufferSize) as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        TestSmiCompare(masm, &raw mut exit, 0x10, 0, 0);
        TestSmiCompare(masm, &raw mut exit, 0x20, 0, 1);
        TestSmiCompare(masm, &raw mut exit, 0x30, 1, 0);
        TestSmiCompare(masm, &raw mut exit, 0x40, 1, 1);
        TestSmiCompare(masm, &raw mut exit, 0x50, 0, -1);
        TestSmiCompare(masm, &raw mut exit, 0x60, -1, 0);
        TestSmiCompare(masm, &raw mut exit, 0x70, -1, -1);
        TestSmiCompare(masm, &raw mut exit, 0x80, 0, Smi::kMinValue);
        TestSmiCompare(masm, &raw mut exit, 0x90, Smi::kMinValue, 0);
        TestSmiCompare(masm, &raw mut exit, 0xA0, 0, Smi::kMaxValue);
        TestSmiCompare(masm, &raw mut exit, 0xB0, Smi::kMaxValue, 0);
        TestSmiCompare(masm, &raw mut exit, 0xC0, -1, Smi::kMinValue);
        TestSmiCompare(masm, &raw mut exit, 0xD0, Smi::kMinValue, -1);
        TestSmiCompare(masm, &raw mut exit, 0xE0, -1, Smi::kMaxValue);
        TestSmiCompare(masm, &raw mut exit, 0xF0, Smi::kMaxValue, -1);
        TestSmiCompare(masm, &raw mut exit, 0x100, Smi::kMinValue, Smi::kMinValue);
        TestSmiCompare(masm, &raw mut exit, 0x110, Smi::kMinValue, Smi::kMaxValue);
        TestSmiCompare(masm, &raw mut exit, 0x120, Smi::kMaxValue, Smi::kMinValue);
        TestSmiCompare(masm, &raw mut exit, 0x130, Smi::kMaxValue, Smi::kMaxValue);
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SmiCompare_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SmiCompare_Test_test_info_() {
    *MacroAssemblerX64Test_SmiCompare_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e577);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiCompare".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                295,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                295,
            ),
            unique_ptr_e577::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SmiCompare_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_SmiCompare_Test,
                    >::internal_new_c3ed4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SmiCompare_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiTag_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiTag_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SmiTag_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SmiTag_Test_VTABLE: rt::Const<
    (rt::VTable<MacroAssemblerX64Test_SmiTag_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SmiTag_Test_vtable {
        destroy: MacroAssemblerX64Test_SmiTag_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SmiTag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SmiTag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SmiTag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SmiTag_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number.
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(0));
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Move_Register_isize(masm, rdx, Smi::zero().base.ptr() as isize);
        Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(2)); // Test number.
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(1024));
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(1024).base.ptr() as isize);
        Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(3)); // Test number.
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(-1));
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(-1).base.ptr() as isize);
        Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(4)); // Test number.
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMaxValue));
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(Smi::kMaxValue).base.ptr() as isize);
        Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(5)); // Test number.
        Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMinValue));
        MacroAssembler::SmiTag(masm, rcx);
        MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(Smi::kMinValue).base.ptr() as isize);
        Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, rcx, rdx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // Different target registers. Make sure to check that using register rcx
        // is okay even though that is also the src register in the calls to SmiTag.
        let mut targets: [Register; 2] = [r8, rcx];
        let mut i: usize = 0;
        while i < rt::len(&raw const targets) {
            let target = *(&raw mut targets as *mut Register).add(i);
            let _cmp = CmpNEImpl_Register_ref_Register_ref(rax, target);
            rt::check!(_cmp, V8_Fatal, c"rax != target");
            let _cmp = CmpNEImpl_Register_ref_Register_ref(rdx, target);
            rt::check!(_cmp, V8_Fatal, c"rdx != target");
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(6)); // Test number.
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(0));
            MacroAssembler::SmiTag_Register(masm, target, rcx);
            MacroAssembler::Move_Register_isize(masm, rdx, Smi::zero().base.ptr() as isize);
            Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, target, rdx);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(7)); // Test number.
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(1024));
            MacroAssembler::SmiTag_Register(masm, target, rcx);
            MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(1024).base.ptr() as isize);
            Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, target, rdx);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(8)); // Test number.
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(-1));
            MacroAssembler::SmiTag_Register(masm, target, rcx);
            MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(-1).base.ptr() as isize);
            Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, target, rdx);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(9)); // Test number.
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMaxValue));
            MacroAssembler::SmiTag_Register(masm, target, rcx);
            MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(Smi::kMaxValue).base.ptr() as isize);
            Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, target, rdx);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(10)); // Test number.
            Assembler::movq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMinValue));
            MacroAssembler::SmiTag_Register(masm, target, rcx);
            MacroAssembler::Move_Register_isize(masm, rdx, Smi::FromInt(Smi::kMinValue).base.ptr() as isize);
            Assembler::cmp_tagged_Register_Register(masm as *mut Assembler, target, rdx);
            Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
            i = i.wrapping_add(1);
        }
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SmiTag_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SmiTag_Test_test_info_() {
    *MacroAssemblerX64Test_SmiTag_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0524);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiTag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                340,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                340,
            ),
            unique_ptr_0524::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SmiTag_Test>>(TestFactoryImpl::<
                    MacroAssemblerX64Test_SmiTag_Test,
                >::internal_new_48b59(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SmiTag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiCheck_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiCheck_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SmiCheck_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SmiCheck_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_SmiCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SmiCheck_Test_vtable {
        destroy: MacroAssemblerX64Test_SmiCheck_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SmiCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SmiCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SmiCheck_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SmiCheck_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number.
        // CheckSmi

        Assembler::movl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(0));
        MacroAssembler::SmiTag(masm, rcx);
        let mut cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, NegateCondition(cond), &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::xorq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(kSmiTagMask as i32));
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, cond, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(-1));
        MacroAssembler::SmiTag(masm, rcx);
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, NegateCondition(cond), &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::xorq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(kSmiTagMask as i32));
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, cond, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMaxValue));
        MacroAssembler::SmiTag(masm, rcx);
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, NegateCondition(cond), &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::xorq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(kSmiTagMask as i32));
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, cond, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(Smi::kMinValue));
        MacroAssembler::SmiTag(masm, rcx);
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, NegateCondition(cond), &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::xorq_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(kSmiTagMask as i32));
        cond = MacroAssembler::CheckSmi_Register(masm, rcx);
        Assembler::j_Label_ptr(masm as *mut Assembler, cond, &raw mut exit, Label::kFar);
        // Success
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SmiCheck_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SmiCheck_Test_test_info_() {
    *MacroAssemblerX64Test_SmiCheck_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9fa8);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                444,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                444,
            ),
            unique_ptr_9fa8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SmiCheck_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_SmiCheck_Test,
                    >::internal_new_7fcb9(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SmiCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn TestSmiIndex(masm: *mut MacroAssembler, exit: *mut Label, id: i32, x: i32) {
    Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(id));
    for i in 0..8i32 {
        MacroAssembler::Move_Register_Tagged_Smi(masm, rcx, Smi::FromInt(x));
        let mut index = MacroAssembler::SmiToIndex(masm, rdx, rcx, i);
        rt::check!(
            index.reg.base.op_eq(rcx.base) || index.reg.base.op_eq(rdx.base),
            V8_Fatal,
            c"index.reg == rcx || index.reg == rdx"
        );
        Assembler::shlq_Register(masm as *mut Assembler, index.reg, Immediate::new(index.scale as i32));
        MacroAssembler::Move_Register_isize(masm, r8, (x as isize).wrapping_shl(i as u32));
        Assembler::cmpq_Register_Register(masm as *mut Assembler, index.reg, r8);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        MacroAssembler::Move_Register_Tagged_Smi(masm, rcx, Smi::FromInt(x));
        index = MacroAssembler::SmiToIndex(masm, rcx, rcx, i);
        rt::check!(index.reg.base.op_eq(rcx.base), V8_Fatal, c"index.reg == rcx");
        Assembler::shlq_Register(masm as *mut Assembler, rcx, Immediate::new(index.scale as i32));
        MacroAssembler::Move_Register_isize(masm, r8, (x as isize).wrapping_shl(i as u32));
        Assembler::cmpq_Register_Register(masm as *mut Assembler, rcx, r8);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_EmbeddedObj_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_EmbeddedObj_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_EmbeddedObj_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_EmbeddedObj_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_EmbeddedObj_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_EmbeddedObj_Test_vtable {
        destroy: MacroAssemblerX64Test_EmbeddedObj_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_EmbeddedObj_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_EmbeddedObj_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_EmbeddedObj_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_EmbeddedObj_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).compact_on_every_full_gc, true);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        let old_array = Handle::<HeapObject>::new_T_172::<FixedArray>(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                2000,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        let my_array = Handle::<HeapObject>::new_T_172::<FixedArray>(
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                1000,
                allocation_type::kYoung,
                AllocationHint::new(),
            ),
        );
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(
            masm,
            rcx,
            my_array,
            RelocInfo::COMPRESSED_EMBEDDED_OBJECT,
        );
        MacroAssembler::Move_Register_Handle_HeapObject_Mode(masm, rax, old_array, RelocInfo::FULL_EMBEDDED_OBJECT);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f =
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_FromAddress_Isolate_ptr_usize_42632(
                isolate,
                Code::instruction_start(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        let result = Tagged_Object::new_usize(
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_Call_259a8(&raw mut f),
        );
        let _cmp = CmpEQImpl_usize_usize(
            HeapObject::ptr(old_array.internal_op_arrow_const_3ce6b().op_arrow()),
            result.base.ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"old_array->ptr() == result.ptr()");
        // Collect garbage to ensure reloc info can be walked by the heap.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::InvokeMajorGC(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            std::ptr::null_mut::<Isolate>(),
        );
        // Test the user-facing reloc interface.
        let mode_mask = RelocInfo::EmbeddedObjectModeMask();
        {
            rt::local!(it, RelocIterator);
            RelocIterator::ctor_Tagged_Code(it, code.internal_op_deref_const_6bcd5(), mode_mask);
            while !RelocIteratorBase::<RelocInfo>::done(it as *const RelocIteratorBase<RelocInfo>) {
                let mode =
                    RelocInfo::rmode(RelocIteratorBase::<RelocInfo>::rinfo(it as *mut RelocIteratorBase<RelocInfo>));
                if RelocInfo::IsCompressedEmbeddedObject(mode) {
                    let _cmp = CmpEQImpl_b471(
                        my_array.internal_op_deref_const_34859(),
                        RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )),
                    );
                    rt::check!(_cmp, V8_Fatal, c"*my_array == it.rinfo()->target_object()");
                } else {
                    rt::check!(
                        RelocInfo::IsFullEmbeddedObject(mode),
                        V8_Fatal,
                        c"RelocInfo::IsFullEmbeddedObject(mode)"
                    );
                    let _cmp = CmpEQImpl_b471(
                        old_array.internal_op_deref_const_34859(),
                        RelocInfo::target_object(RelocIteratorBase::<RelocInfo>::rinfo(
                            it as *mut RelocIteratorBase<RelocInfo>,
                        )),
                    );
                    rt::check!(_cmp, V8_Fatal, c"*old_array == it.rinfo()->target_object()");
                }
                RelocIteratorBase::<RelocInfo>::internal_next_e2fc6(it as *mut RelocIteratorBase<RelocInfo>);
            }
        }
    }
}

pub static MacroAssemblerX64Test_EmbeddedObj_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_EmbeddedObj_Test_test_info_() {
    *MacroAssemblerX64Test_EmbeddedObj_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7970);
            string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"EmbeddedObj".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    542,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    542,
                ),
                unique_ptr_7970::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_EmbeddedObj_Test>>(
                        TestFactoryImpl::<MacroAssemblerX64Test_EmbeddedObj_Test>::internal_new_97b2e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MacroAssemblerX64Test_EmbeddedObj_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiIndex_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SmiIndex_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SmiIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SmiIndex_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_SmiIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SmiIndex_Test_vtable {
        destroy: MacroAssemblerX64Test_SmiIndex_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SmiIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SmiIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SmiIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SmiIndex_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            (2 * AssemblerBase::kDefaultBufferSize) as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        TestSmiIndex(masm, &raw mut exit, 0x10, 0);
        TestSmiIndex(masm, &raw mut exit, 0x20, 1);
        TestSmiIndex(masm, &raw mut exit, 0x30, 100);
        TestSmiIndex(masm, &raw mut exit, 0x40, 1000);
        TestSmiIndex(masm, &raw mut exit, 0x50, Smi::kMaxValue);
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SmiIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SmiIndex_Test_test_info_() {
    *MacroAssemblerX64Test_SmiIndex_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24bf);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SmiIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                595,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                595,
            ),
            unique_ptr_24bf::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SmiIndex_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_SmiIndex_Test,
                    >::internal_new_fe7ab(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SmiIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_OperandOffset_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_OperandOffset_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_OperandOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_OperandOffset_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_OperandOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_OperandOffset_Test_vtable {
        destroy: MacroAssemblerX64Test_OperandOffset_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_OperandOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_OperandOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_OperandOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_OperandOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(data, [u32; 256]);
        for i in 0..256u32 {
            *(data as *mut u32).offset(i as isize) = i.wrapping_mul(0x01010101);
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let mut exit = Label::new();
        EntryCode(masm);
        Assembler::pushq_Register(masm as *mut Assembler, r13);
        Assembler::pushq_Register(masm as *mut Assembler, r14);
        Assembler::pushq_Register(masm as *mut Assembler, rbx);
        Assembler::pushq_Register(masm as *mut Assembler, rbp);
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x100)); // <-- rbp
        Assembler::movq_Register_Register(masm as *mut Assembler, rbp, rsp);
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x101));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x102));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x103));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x104));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x105)); // <-- rbx
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x106));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x107));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x108));
        Assembler::pushq_Immediate(masm as *mut Assembler, Immediate::new(0x109)); // <-- rsp
        // rbp = rsp[9]
        // r15 = rsp[3]
        // rbx = rsp[5]
        // r13 = rsp[7]
        Assembler::leaq_Register_Operand(masm as *mut Assembler, r14, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 3 * kSystemPointerSize);
            *v_1
        });
        Assembler::leaq_Register_Operand(masm as *mut Assembler, r13, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rbp, -3 * kSystemPointerSize);
            *v_2
        });
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rbx, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rbp, -5 * kSystemPointerSize);
            *v_3
        });
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rcx, Immediate::new(2));
        MacroAssembler::Move_Register_usize_Mode(masm, r8, &raw mut (*data)[128] as usize, RelocInfo::NO_INFO);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1));
        rt::local!(sp0, Operand);
        Operand::ctor_Register_i32(sp0, rsp, 0);
        // Test 1.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *sp0); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x109));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Test 2.
        // Zero to non-zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_4, Operand);
            Operand::ctor(v_4, *sp0, 2 * kSystemPointerSize);
            *v_4
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x107));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(sp2, Operand);
        Operand::ctor_Register_i32(sp2, rsp, 2 * kSystemPointerSize);
        // Test 3.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *sp2); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x107));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_5, Operand);
            Operand::ctor(v_5, *sp2, 2 * kSystemPointerSize);
            *v_5
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x105));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Non-zero to zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_6, Operand);
            Operand::ctor(v_6, *sp2, -2 * kSystemPointerSize);
            *v_6
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x109));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(sp2c2, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            sp2c2,
            rsp,
            rcx,
            times_system_pointer_size,
            2 * kSystemPointerSize,
        );
        // Test 6.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *sp2c2); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x105));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_7, Operand);
            Operand::ctor(v_7, *sp2c2, 2 * kSystemPointerSize);
            *v_7
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x103));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Non-zero to zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_8, Operand);
            Operand::ctor(v_8, *sp2c2, -2 * kSystemPointerSize);
            *v_8
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x107));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bp0, Operand);
        Operand::ctor_Register_i32(bp0, rbp, 0);
        // Test 9.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bp0); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x100));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Zero to non-zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_9, Operand);
            Operand::ctor(v_9, *bp0, -2 * kSystemPointerSize);
            *v_9
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x102));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bp2, Operand);
        Operand::ctor_Register_i32(bp2, rbp, -2 * kSystemPointerSize);
        // Test 11.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bp2); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x102));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Non-zero to zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_10, Operand);
            Operand::ctor(v_10, *bp2, 2 * kSystemPointerSize);
            *v_10
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x100));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_11, Operand);
            Operand::ctor(v_11, *bp2, -2 * kSystemPointerSize);
            *v_11
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x104));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bp2c4, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            bp2c4,
            rbp,
            rcx,
            times_system_pointer_size,
            -4 * kSystemPointerSize,
        );
        // Test 14:
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bp2c4); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x102));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_12, Operand);
            Operand::ctor(v_12, *bp2c4, 2 * kSystemPointerSize);
            *v_12
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x100));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_13, Operand);
            Operand::ctor(v_13, *bp2c4, -2 * kSystemPointerSize);
            *v_13
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x104));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bx0, Operand);
        Operand::ctor_Register_i32(bx0, rbx, 0);
        // Test 17.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bx0); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x105));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_14, Operand);
            Operand::ctor(v_14, *bx0, 5 * kSystemPointerSize);
            *v_14
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x100));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_15, Operand);
            Operand::ctor(v_15, *bx0, -4 * kSystemPointerSize);
            *v_15
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x109));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bx2, Operand);
        Operand::ctor_Register_i32(bx2, rbx, 2 * kSystemPointerSize);
        // Test 20.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bx2); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x103));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_16, Operand);
            Operand::ctor(v_16, *bx2, 2 * kSystemPointerSize);
            *v_16
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x101));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Non-zero to zero displacement.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_17, Operand);
            Operand::ctor(v_17, *bx2, -2 * kSystemPointerSize);
            *v_17
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x105));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(bx2c2, Operand);
        Operand::ctor_Register_Register_ScaleFactor_i32(
            bx2c2,
            rbx,
            rcx,
            times_system_pointer_size,
            -2 * kSystemPointerSize,
        );
        // Test 23.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *bx2c2); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x105));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_18, Operand);
            Operand::ctor(v_18, *bx2c2, 2 * kSystemPointerSize);
            *v_18
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x103));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_19, Operand);
            Operand::ctor(v_19, *bx2c2, -2 * kSystemPointerSize);
            *v_19
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x107));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(r80, Operand);
        Operand::ctor_Register_i32(r80, r8, 0);
        // Test 26.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *r80); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2139062144));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_20, Operand);
            Operand::ctor(v_20, *r80, -8 * kIntSize);
            *v_20
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x78787878));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_21, Operand);
            Operand::ctor(v_21, *r80, 8 * kIntSize);
            *v_21
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2004318072));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_22, Operand);
            Operand::ctor(v_22, *r80, -64 * kIntSize);
            *v_22
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x40404040));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_23, Operand);
            Operand::ctor(v_23, *r80, 64 * kIntSize);
            *v_23
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1061109568));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(r88, Operand);
        Operand::ctor_Register_i32(r88, r8, 8 * kIntSize);
        // Test 31.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *r88); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2004318072));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_24, Operand);
            Operand::ctor(v_24, *r88, -8 * kIntSize);
            *v_24
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2139062144));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_25, Operand);
            Operand::ctor(v_25, *r88, 8 * kIntSize);
            *v_25
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1869574000));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_26, Operand);
            Operand::ctor(v_26, *r88, -64 * kIntSize);
            *v_26
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x48484848));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_27, Operand);
            Operand::ctor(v_27, *r88, 64 * kIntSize);
            *v_27
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-926365496));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        rt::local!(r864, Operand);
        Operand::ctor_Register_i32(r864, r8, 64 * kIntSize);
        // Test 36.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, *r864); // Sanity check.
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1061109568));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_28, Operand);
            Operand::ctor(v_28, *r864, -8 * kIntSize);
            *v_28
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1195853640));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_29, Operand);
            Operand::ctor(v_29, *r864, 8 * kIntSize);
            *v_29
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-926365496));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_30, Operand);
            Operand::ctor(v_30, *r864, -64 * kIntSize);
            *v_30
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2139062144));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_31, Operand);
            Operand::ctor(v_31, *r864, 32 * kIntSize);
            *v_31
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-522133280));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // 32-bit offset to 8-bit offset.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_32, Operand);
            Operand::ctor(v_32, *r864, -60 * kIntSize);
            *v_32
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2071690108));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_33, Operand);
            Operand::ctor(v_33, *r864, 60 * kIntSize);
            *v_33
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-50529028));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Test unaligned offsets.

        // Test 43.
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_34, Operand);
            Operand::ctor(v_34, *r80, 2);
            *v_34
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2122219392));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_35, Operand);
            Operand::ctor(v_35, *r80, -2);
            *v_35
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-2139062401));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_36, Operand);
            Operand::ctor(v_36, *r80, 126);
            *v_36
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1600086113));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_37, Operand);
            Operand::ctor(v_37, *r80, -126);
            *v_37
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x61616060));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_38, Operand);
            Operand::ctor(v_38, *r80, 254);
            *v_38
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(-1061109825));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movl_Register_Operand(masm as *mut Assembler, rdx, {
            rt::local!(v_39, Operand);
            Operand::ctor(v_39, *r80, -254);
            *v_39
        });
        Assembler::cmpl_Register_Immediate(masm as *mut Assembler, rdx, Immediate::new(0x41414040));
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        // Success.

        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(0));
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::leaq_Register_Operand(masm as *mut Assembler, rsp, {
            rt::local!(v_40, Operand);
            Operand::ctor_Register_i32(v_40, rbp, kSystemPointerSize);
            *v_40
        });
        Assembler::popq_Register(masm as *mut Assembler, rbp);
        Assembler::popq_Register(masm as *mut Assembler, rbx);
        Assembler::popq_Register(masm as *mut Assembler, r14);
        Assembler::popq_Register(masm as *mut Assembler, r13);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_41 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_41)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_OperandOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_OperandOffset_Test_test_info_() {
    *MacroAssemblerX64Test_OperandOffset_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5fa9);
            string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OperandOffset".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    626,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    626,
                ),
                unique_ptr_5fa9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_OperandOffset_Test>>(
                        TestFactoryImpl::<MacroAssemblerX64Test_OperandOffset_Test>::internal_new_13fbf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MacroAssemblerX64Test_OperandOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn TestFloat16x8Abs(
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
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloat16Size);
            *v_1
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloat16Size);
            *v_2
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloat16Size);
            *v_3
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloat16Size);
            *v_4
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 4 * kFloat16Size);
            *v_5
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 5 * kFloat16Size);
            *v_6
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 6 * kFloat16Size);
            *v_7
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 7 * kFloat16Size);
            *v_8
        },
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm0, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 0);
        *v_9
    });
    SharedMacroAssembler_MacroAssembler::Absph(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(x)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(v_11, rsp, 0 * kFloat16Size);
        *v_11
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(y)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, rsp, 1 * kFloat16Size);
        *v_12
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(z)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, rsp, 2 * kFloat16Size);
        *v_13
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(w)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_14, Operand);
        Operand::ctor_Register_i32(v_14, rsp, 3 * kFloat16Size);
        *v_14
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(a)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_15, Operand);
        Operand::ctor_Register_i32(v_15, rsp, 4 * kFloat16Size);
        *v_15
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(b)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_i32(v_16, rsp, 5 * kFloat16Size);
        *v_16
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(c)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_17, Operand);
        Operand::ctor_Register_i32(v_17, rsp, 6 * kFloat16Size);
        *v_17
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(rt::math::fabsf(d)) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_18, Operand);
        Operand::ctor_Register_i32(v_18, rsp, 7 * kFloat16Size);
        *v_18
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat16x8Neg(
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
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(x) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloat16Size);
            *v_1
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(y) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloat16Size);
            *v_2
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(z) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloat16Size);
            *v_3
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(w) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloat16Size);
            *v_4
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(a) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 4 * kFloat16Size);
            *v_5
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(b) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 5 * kFloat16Size);
            *v_6
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(c) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 6 * kFloat16Size);
            *v_7
        },
        kScratchRegister,
    );
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(d) as i32),
    );
    Assembler::movw(
        masm as *mut Assembler,
        {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 7 * kFloat16Size);
            *v_8
        },
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm0, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 0);
        *v_9
    });
    SharedMacroAssembler_MacroAssembler::Negph(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-x) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(v_11, rsp, 0 * kFloat16Size);
        *v_11
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-y) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, rsp, 1 * kFloat16Size);
        *v_12
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-z) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, rsp, 2 * kFloat16Size);
        *v_13
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-w) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_14, Operand);
        Operand::ctor_Register_i32(v_14, rsp, 3 * kFloat16Size);
        *v_14
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-a) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_15, Operand);
        Operand::ctor_Register_i32(v_15, rsp, 4 * kFloat16Size);
        *v_15
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-b) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_i32(v_16, rsp, 5 * kFloat16Size);
        *v_16
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-c) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_17, Operand);
        Operand::ctor_Register_i32(v_17, rsp, 6 * kFloat16Size);
        *v_17
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    Assembler::movq_Register_Immediate(
        masm as *mut Assembler,
        kScratchRegister,
        Immediate::new(fp16_ieee_from_fp32_value(-d) as i32),
    );
    Assembler::cmpw_Register_Operand(masm as *mut Assembler, kScratchRegister, {
        rt::local!(v_18, Operand);
        Operand::ctor_Register_i32(v_18, rsp, 7 * kFloat16Size);
        *v_18
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat32x4Abs(masm: *mut MacroAssembler, exit: *mut Label, x: f32, y: f32, z: f32, w: f32) {
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, x);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloatSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, y);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloatSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, z);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloatSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, w);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloatSize);
            *v_4
        },
        xmm4,
    );
    SharedMacroAssemblerBase::Movups_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm0, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0);
        *v_5
    });
    SharedMacroAssembler_MacroAssembler::Absps(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, rt::math::fabsf(x));
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_7, Operand);
        Operand::ctor_Register_i32(v_7, rsp, 0 * kFloatSize);
        *v_7
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, rt::math::fabsf(y));
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_8, Operand);
        Operand::ctor_Register_i32(v_8, rsp, 1 * kFloatSize);
        *v_8
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, rt::math::fabsf(z));
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm3, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 2 * kFloatSize);
        *v_9
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, rt::math::fabsf(w));
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm4, {
        rt::local!(v_10, Operand);
        Operand::ctor_Register_i32(v_10, rsp, 3 * kFloatSize);
        *v_10
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat32x4Neg(masm: *mut MacroAssembler, exit: *mut Label, x: f32, y: f32, z: f32, w: f32) {
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, x);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloatSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, y);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloatSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, z);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloatSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, w);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloatSize);
            *v_4
        },
        xmm4,
    );
    SharedMacroAssemblerBase::Movups_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm0, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0);
        *v_5
    });
    SharedMacroAssembler_MacroAssembler::Negps(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    SharedMacroAssemblerBase::Movups_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_7, Operand);
        Operand::ctor_Register_i32(v_7, rsp, 0 * kFloatSize);
        *v_7
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_8, Operand);
        Operand::ctor_Register_i32(v_8, rsp, 1 * kFloatSize);
        *v_8
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, -z);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm3, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 2 * kFloatSize);
        *v_9
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, -w);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm4, {
        rt::local!(v_10, Operand);
        Operand::ctor_Register_i32(v_10, rsp, 3 * kFloatSize);
        *v_10
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat64x2Abs(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64) {
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, x);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kDoubleSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, y);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kDoubleSize);
            *v_2
        },
        xmm2,
    );
    Assembler::movupd_XMMRegister(masm as *mut Assembler, xmm0, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rsp, 0);
        *v_3
    });
    SharedMacroAssembler_MacroAssembler::Abspd(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    Assembler::movupd(
        masm as *mut Assembler,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, rt::math::fabs(x));
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0 * kDoubleSize);
        *v_5
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, rt::math::fabs(y));
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_6, Operand);
        Operand::ctor_Register_i32(v_6, rsp, 1 * kDoubleSize);
        *v_6
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat64x2Neg(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64) {
    MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, x);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kDoubleSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, y);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kDoubleSize);
            *v_2
        },
        xmm2,
    );
    Assembler::movupd_XMMRegister(masm as *mut Assembler, xmm0, {
        rt::local!(v_3, Operand);
        Operand::ctor_Register_i32(v_3, rsp, 0);
        *v_3
    });
    SharedMacroAssembler_MacroAssembler::Negpd(
        masm as *mut SharedMacroAssembler_MacroAssembler,
        xmm0,
        xmm0,
        kScratchRegister,
    );
    Assembler::movupd(
        masm as *mut Assembler,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        },
        xmm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0 * kDoubleSize);
        *v_5
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_6, Operand);
        Operand::ctor_Register_i32(v_6, rsp, 1 * kDoubleSize);
        *v_6
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
}

pub unsafe fn TestFloat64x4Neg_0(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64, z: f64, w: f64) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    MacroAssembler::AllocateStackSpace(masm, kSimd256Size);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, x);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kDoubleSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, y);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kDoubleSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm3, z);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kDoubleSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm4, w);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kDoubleSize);
            *v_4
        },
        xmm4,
    );
    Assembler::vmovupd_YMMRegister_Operand(masm as *mut Assembler, ymm0, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0);
        *v_5
    });
    MacroAssembler::Negpd(masm, ymm1, ymm0, kScratchSimd256Reg);
    Assembler::vmovupd_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        },
        ymm1,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_7, Operand);
        Operand::ctor_Register_i32(v_7, rsp, 0 * kDoubleSize);
        *v_7
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_8, Operand);
        Operand::ctor_Register_i32(v_8, rsp, 1 * kDoubleSize);
        *v_8
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -z);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 2 * kDoubleSize);
        *v_9
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -w);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_10, Operand);
        Operand::ctor_Register_i32(v_10, rsp, 3 * kDoubleSize);
        *v_10
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd256Size));
}

pub unsafe fn TestFloat64x4Neg_1(masm: *mut MacroAssembler, exit: *mut Label, x: f64, y: f64, z: f64, w: f64) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    MacroAssembler::AllocateStackSpace(masm, kSimd256Size);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, x);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kDoubleSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, y);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kDoubleSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm3, z);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kDoubleSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f64(masm, xmm4, w);
    SharedMacroAssemblerBase::Movsd_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kDoubleSize);
            *v_4
        },
        xmm4,
    );
    Assembler::vmovupd_YMMRegister_Operand(masm as *mut Assembler, ymm0, {
        rt::local!(v_5, Operand);
        Operand::ctor_Register_i32(v_5, rsp, 0);
        *v_5
    });
    MacroAssembler::Negpd(masm, ymm0, ymm0, kScratchSimd256Reg);
    Assembler::vmovupd_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        },
        ymm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_7, Operand);
        Operand::ctor_Register_i32(v_7, rsp, 0 * kDoubleSize);
        *v_7
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_8, Operand);
        Operand::ctor_Register_i32(v_8, rsp, 1 * kDoubleSize);
        *v_8
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -z);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 2 * kDoubleSize);
        *v_9
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f64(masm, xmm2, -w);
    SharedMacroAssemblerBase::Ucomisd_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_10, Operand);
        Operand::ctor_Register_i32(v_10, rsp, 3 * kDoubleSize);
        *v_10
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd256Size));
}

pub unsafe fn TestFloat32x8Neg_0(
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
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    MacroAssembler::AllocateStackSpace(masm, kSimd256Size);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, x);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloatSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, y);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloatSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, z);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloatSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, w);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloatSize);
            *v_4
        },
        xmm4,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm5, a);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 4 * kFloatSize);
            *v_5
        },
        xmm5,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm6, b);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 5 * kFloatSize);
            *v_6
        },
        xmm6,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm7, c);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 6 * kFloatSize);
            *v_7
        },
        xmm7,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm8, d);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 7 * kFloatSize);
            *v_8
        },
        xmm8,
    );
    Assembler::vmovups_YMMRegister_Operand(masm as *mut Assembler, ymm0, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 0);
        *v_9
    });
    MacroAssembler::Negps(masm, ymm1, ymm0, kScratchSimd256Reg);
    Assembler::vmovups_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        },
        ymm1,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(v_11, rsp, 0 * kFloatSize);
        *v_11
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, rsp, 1 * kFloatSize);
        *v_12
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, -z);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm3, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, rsp, 2 * kFloatSize);
        *v_13
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, -w);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm4, {
        rt::local!(v_14, Operand);
        Operand::ctor_Register_i32(v_14, rsp, 3 * kFloatSize);
        *v_14
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm5, -a);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm5, {
        rt::local!(v_15, Operand);
        Operand::ctor_Register_i32(v_15, rsp, 4 * kFloatSize);
        *v_15
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm6, -b);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm6, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_i32(v_16, rsp, 5 * kFloatSize);
        *v_16
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm7, -c);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm7, {
        rt::local!(v_17, Operand);
        Operand::ctor_Register_i32(v_17, rsp, 6 * kFloatSize);
        *v_17
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm8, -d);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm8, {
        rt::local!(v_18, Operand);
        Operand::ctor_Register_i32(v_18, rsp, 7 * kFloatSize);
        *v_18
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd256Size));
}

pub unsafe fn TestFloat32x8Neg_1(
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
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    MacroAssembler::AllocateStackSpace(masm, kSimd256Size);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, x);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0 * kFloatSize);
            *v_1
        },
        xmm1,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, y);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 1 * kFloatSize);
            *v_2
        },
        xmm2,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, z);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 2 * kFloatSize);
            *v_3
        },
        xmm3,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, w);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 3 * kFloatSize);
            *v_4
        },
        xmm4,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm5, a);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 4 * kFloatSize);
            *v_5
        },
        xmm5,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm6, b);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 5 * kFloatSize);
            *v_6
        },
        xmm6,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm7, c);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 6 * kFloatSize);
            *v_7
        },
        xmm7,
    );
    MacroAssembler::Move_XMMRegister_f32(masm, xmm8, d);
    SharedMacroAssemblerBase::Movss_Operand_XMMRegister(
        masm as *mut SharedMacroAssemblerBase,
        {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 7 * kFloatSize);
            *v_8
        },
        xmm8,
    );
    Assembler::vmovups_YMMRegister_Operand(masm as *mut Assembler, ymm0, {
        rt::local!(v_9, Operand);
        Operand::ctor_Register_i32(v_9, rsp, 0);
        *v_9
    });
    MacroAssembler::Negps(masm, ymm0, ymm0, kScratchSimd256Reg);
    Assembler::vmovups_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        },
        ymm0,
    );
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm1, -x);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm1, {
        rt::local!(v_11, Operand);
        Operand::ctor_Register_i32(v_11, rsp, 0 * kFloatSize);
        *v_11
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm2, -y);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm2, {
        rt::local!(v_12, Operand);
        Operand::ctor_Register_i32(v_12, rsp, 1 * kFloatSize);
        *v_12
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm3, -z);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm3, {
        rt::local!(v_13, Operand);
        Operand::ctor_Register_i32(v_13, rsp, 2 * kFloatSize);
        *v_13
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm4, -w);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm4, {
        rt::local!(v_14, Operand);
        Operand::ctor_Register_i32(v_14, rsp, 3 * kFloatSize);
        *v_14
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm5, -a);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm5, {
        rt::local!(v_15, Operand);
        Operand::ctor_Register_i32(v_15, rsp, 4 * kFloatSize);
        *v_15
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm6, -b);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm6, {
        rt::local!(v_16, Operand);
        Operand::ctor_Register_i32(v_16, rsp, 5 * kFloatSize);
        *v_16
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm7, -c);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm7, {
        rt::local!(v_17, Operand);
        Operand::ctor_Register_i32(v_17, rsp, 6 * kFloatSize);
        *v_17
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::incq_Register(masm as *mut Assembler, rax);
    MacroAssembler::Move_XMMRegister_f32(masm, xmm8, -d);
    SharedMacroAssemblerBase::Ucomiss_XMMRegister_Operand(masm as *mut SharedMacroAssemblerBase, xmm8, {
        rt::local!(v_18, Operand);
        Operand::ctor_Register_i32(v_18, rsp, 7 * kFloatSize);
        *v_18
    });
    Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, exit, Label::kFar);
    Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd256Size));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SIMDMacros_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_SIMDMacros_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_SIMDMacros_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_SIMDMacros_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_SIMDMacros_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_SIMDMacros_Test_vtable {
        destroy: MacroAssemblerX64Test_SIMDMacros_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_SIMDMacros_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_SIMDMacros_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_SIMDMacros_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_SIMDMacros_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        EntryCode(masm);
        let mut exit = Label::new();
        let NaN: f32 = f32::NAN;
        let inf: f32 = f32::INFINITY;
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax);
        TestFloat16x8Abs(
            masm,
            &raw mut exit,
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            NaN,
            -NaN,
            inf,
            -inf,
        );
        TestFloat16x8Neg(
            masm,
            &raw mut exit,
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            NaN,
            -NaN,
            inf,
            -inf,
        );
        TestFloat32x4Abs(masm, &raw mut exit, 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        TestFloat32x4Neg(masm, &raw mut exit, 1.5f64 as f32, -1.5f64 as f32, 0.5f64 as f32, -0.5f64 as f32);
        TestFloat64x2Abs(masm, &raw mut exit, 1.75, -1.75);
        TestFloat64x2Neg(masm, &raw mut exit, 1.75, -1.75);
        // There are two different paths in codegen, depend on the equality of dst and
        // src register.
        TestFloat64x4Neg_1(masm, &raw mut exit, 1.75, -1.75, 0.5, -0.5);
        TestFloat64x4Neg_0(masm, &raw mut exit, 1.75, -1.75, 0.5, -0.5);
        TestFloat32x8Neg_1(
            masm,
            &raw mut exit,
            1.75f64 as f32,
            -1.75f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            NaN,
            -NaN,
            inf,
            -inf,
        );
        TestFloat32x8Neg_0(
            masm,
            &raw mut exit,
            1.5f64 as f32,
            -1.5f64 as f32,
            0.5f64 as f32,
            -0.5f64 as f32,
            NaN,
            -NaN,
            inf,
            -inf,
        );
        Assembler::xorq_Register_Register(masm as *mut Assembler, rax, rax); // Success.
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        ExitCode(masm);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_1)
                },
            );
        let result = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static MacroAssemblerX64Test_SIMDMacros_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_SIMDMacros_Test_test_info_() {
    *MacroAssemblerX64Test_SIMDMacros_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acd6);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SIMDMacros".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1288,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1288,
            ),
            unique_ptr_acd6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_SIMDMacros_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_SIMDMacros_Test,
                    >::internal_new_a5aa1(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_SIMDMacros_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_S256Select_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_S256Select_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_S256Select_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_S256Select_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_S256Select_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_S256Select_Test_vtable {
        destroy: MacroAssemblerX64Test_S256Select_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_S256Select_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_S256Select_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_S256Select_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_S256Select_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let mask = ymm1;
        let src1 = ymm2;
        let src2 = ymm3;
        let tmp = ymm4;
        // Load src1, src2, mask
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src1, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src2, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, mask, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        });
        // Bitselect
        MacroAssembler::S256Select(masm, dst, mask, src1, src2, tmp);
        // Store result
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, (*kCArgRegs.p())[3], 0);
                *v_4
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_usize_ptr_d7e2::internal_FromBuffer_Isolate_ptr_u8_ptr_1c80b(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_5)
            },
        );
        rt::local!(test_cases, vector_array_usize_12);
        vector_array_usize_12::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_usize_12 {
                __begin_: &[
                    __Cr_array_b7f31::<usize, 12> {
                        __elems_: [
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
                            0,
                        ],
                    },
                    __Cr_array_b7f31::<usize, 12> {
                        __elems_: [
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
                            0xFEDCBA9876543210,
                        ],
                    },
                    __Cr_array_b7f31::<usize, 12> {
                        __elems_: [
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
                            0x00000000FFFFFFFF,
                        ],
                    },
                    __Cr_array_b7f31::<usize, 12> {
                        __elems_: [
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
                            0xCDEFCDEFCDEFCDEF,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<usize, 12>; 4]
                    as *const __Cr_array_b7f31<usize, 12>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut v1 = rt::room!([usize; 4]);
        let mut v2 = rt::room!([usize; 4]);
        let mut c = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in rt::each(vector_array_usize_12::begin(test_cases).__i_, vector_array_usize_12::end(test_cases).__i_)
        {
            v1[0] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 0);
            v1[1] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 1);
            v1[2] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 2);
            v1[3] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 3);
            v2[0] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 4);
            v2[1] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 5);
            v2[2] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 6);
            v2[3] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 7);
            c[0] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 8);
            c[1] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 9);
            c[2] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 10);
            c[3] = *__Cr_array_b7f31::<usize, 12>::op_index_const(arr, 11);
            GeneratedCode_i32_usize_ptr_d7e2::Call_usize_ptr(
                &raw mut f,
                &raw mut v1 as *mut usize,
                &raw mut v2 as *mut usize,
                &raw mut c as *mut usize,
                &raw mut output as *mut usize,
            );
            for i in 0..4i32 {
                let _cmp = CmpEQImpl_usize_usize(
                    *(&raw mut output as *mut usize).offset(i as isize),
                    (*(&raw mut v1 as *mut usize).offset(i as isize) & *(&raw mut c as *mut usize).offset(i as isize))
                        | (*(&raw mut v2 as *mut usize).offset(i as isize)
                            & !*(&raw mut c as *mut usize).offset(i as isize)),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == (v1[i] & c[i]) | (v2[i] & ~c[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_S256Select_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_S256Select_Test_test_info_() {
    *MacroAssemblerX64Test_S256Select_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56ad);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"S256Select".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1333,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1333,
            ),
            unique_ptr_56ad::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_S256Select_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_S256Select_Test,
                    >::internal_new_bb1ac(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_S256Select_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_AreAliased_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_AreAliased_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_AreAliased_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_AreAliased_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_AreAliased_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_AreAliased_Test_vtable {
        destroy: MacroAssemblerX64Test_AreAliased_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_AreAliased_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_AreAliased_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_AreAliased_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_AreAliased_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // no_regs are allowed in
    }
}

pub static MacroAssemblerX64Test_AreAliased_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_AreAliased_Test_test_info_() {
    *MacroAssemblerX64Test_AreAliased_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_10a3);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AreAliased".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1646,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1646,
            ),
            unique_ptr_10a3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_AreAliased_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_AreAliased_Test,
                    >::internal_new_92a82(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_AreAliased_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test),
    pub Setup:
        unsafe fn(*mut MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_vtable {
        destroy: MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        for i in 0..kDeoptimizeKindCount {
            let kind = i as DeoptimizeKind;
            let mut before_exit = Label::new();
            Assembler::bind(masm as *mut Assembler, &raw mut before_exit);
            if kind == deoptimize_kind::kLazy {
                MacroAssembler::CodeEntry(masm);
            }
            let target = Deoptimizer::GetDeoptimizationEntry(kind);
            MacroAssembler::CallForDeoptimization(
                masm,
                target,
                42,
                &raw mut before_exit,
                kind,
                &raw mut before_exit,
                std::ptr::null_mut::<Label>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                Assembler::SizeOfCodeGeneratedSince(masm as *mut Assembler, &raw mut before_exit),
                if kind == deoptimize_kind::kLazy {
                    *Deoptimizer_kLazyDeoptExitSize.p()
                } else {
                    *Deoptimizer_kEagerDeoptExitSize.p()
                },
            );
            rt::check!(_cmp, V8_Fatal, c"masm.SizeOfCodeGeneratedSince(&before_exit) == kind == DeoptimizeKind::kLazy ? Deoptimizer::kLazyDeoptExitSize : Deoptimizer::kEagerDeoptExitSize");
        }
    }
}

pub static MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_test_info_() {
    *MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e90d_be90d);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptExitSizeIsFixed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1662,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1662,
            ),
            __Cr_unique_ptr_e90d_be90d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test>::internal_new_320ab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_DeoptExitSizeIsFixed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x2Mul_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x2Mul_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I64x2Mul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x2Mul_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x2Mul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x2Mul_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x2Mul_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x2Mul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x2Mul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x2Mul_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x2Mul_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = xmm0;
        let lhs = xmm1;
        let rhs = xmm2;
        let tmp1 = xmm3;
        let tmp2 = xmm4;
        // Load array
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        SharedMacroAssemblerBase::I64x2MulPreAvx10(masm as *mut SharedMacroAssemblerBase, dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let uint64_max: usize = usize::MAX;
        rt::local!(test_cases, vector_array_usize_4);
        vector_array_usize_4::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_usize_4 {
                __begin_: &[
                    __Cr_array_b7f31::<usize, 4> { __elems_: [1, 2, 3, 4] },
                    __Cr_array_b7f31::<usize, 4> { __elems_: [324, 25, 124, 62346] },
                    __Cr_array_b7f31::<usize, 4> { __elems_: [345, 263, 2346, 3468] },
                    __Cr_array_b7f31::<usize, 4> { __elems_: [0, 0, 0, 0] },
                    __Cr_array_b7f31::<usize, 4> { __elems_: [uint64_max, uint64_max, uint64_max, uint64_max] },
                ] as *const [__Cr_array_b7f31<usize, 4>; 5]
                    as *const __Cr_array_b7f31<usize, 4>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut left = rt::room!([usize; 2]);
        let mut right = rt::room!([usize; 2]);
        let mut output = rt::room!([usize; 2]);
        for arr in rt::each(vector_array_usize_4::begin(test_cases).__i_, vector_array_usize_4::end(test_cases).__i_) {
            left[0] = *__Cr_array_b7f31::<usize, 4>::op_index_const(arr, 0);
            left[1] = *__Cr_array_b7f31::<usize, 4>::op_index_const(arr, 1);
            right[0] = *__Cr_array_b7f31::<usize, 4>::op_index_const(arr, 2);
            right[1] = *__Cr_array_b7f31::<usize, 4>::op_index_const(arr, 3);
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let _cmp = CmpEQImpl_usize_usize(output[0], left[0].wrapping_mul(right[0]));
            rt::check!(_cmp, V8_Fatal, c"output[0] == left[0] * right[0]");
            let _cmp = CmpEQImpl_usize_usize(output[1], left[1].wrapping_mul(right[1]));
            rt::check!(_cmp, V8_Fatal, c"output[1] == left[1] * right[1]");
        }
    }
}

pub static MacroAssemblerX64Test_I64x2Mul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x2Mul_Test_test_info_() {
    *MacroAssemblerX64Test_I64x2Mul_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c750);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x2Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1688,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1688,
            ),
            unique_ptr_c750::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x2Mul_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_I64x2Mul_Test,
                    >::internal_new_9b387(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x2Mul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

/// Test the pre-AVX10 path.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4Mul_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4Mul_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I64x4Mul_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x4Mul_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x4Mul_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x4Mul_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x4Mul_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x4Mul_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x4Mul_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x4Mul_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x4Mul_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test the pre-AVX10 path.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let lhs = ymm1;
        let rhs = ymm2;
        let tmp1 = ymm3;
        let tmp2 = ymm4;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        MacroAssembler::I64x4Mul(masm, dst, lhs, rhs, tmp1, tmp2);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let uint64_max: usize = usize::MAX;
        rt::local!(test_cases, vector_array_usize_8);
        vector_array_usize_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_usize_8 {
                __begin_: &[
                    __Cr_array_b7f31::<usize, 8> { __elems_: [1, 2, 3, 4, 5, 6, 7, 8] },
                    __Cr_array_b7f31::<usize, 8> { __elems_: [324, 25, 124, 62346, 2356, 236, 12534, 6346] },
                    __Cr_array_b7f31::<usize, 8> { __elems_: [345, 263, 2346, 3468, 2346, 1264, 236, 236] },
                    __Cr_array_b7f31::<usize, 8> { __elems_: [0, 0, 0, 0, 0, 0, 0, 0] },
                    __Cr_array_b7f31::<usize, 8> {
                        __elems_: [
                            uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max, uint64_max,
                            uint64_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<usize, 8>; 5]
                    as *const __Cr_array_b7f31<usize, 8>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut left = rt::room!([usize; 4]);
        let mut right = rt::room!([usize; 4]);
        let mut output = rt::room!([usize; 4]);
        for arr in rt::each(vector_array_usize_8::begin(test_cases).__i_, vector_array_usize_8::end(test_cases).__i_) {
            left[0] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 0);
            left[1] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 1);
            left[2] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 2);
            left[3] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 3);
            right[0] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 4);
            right[1] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 5);
            right[2] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 6);
            right[3] = *__Cr_array_b7f31::<usize, 8>::op_index_const(arr, 7);
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let _cmp = CmpEQImpl_usize_usize(output[0], left[0].wrapping_mul(right[0]));
            rt::check!(_cmp, V8_Fatal, c"output[0] == left[0] * right[0]");
            let _cmp = CmpEQImpl_usize_usize(output[1], left[1].wrapping_mul(right[1]));
            rt::check!(_cmp, V8_Fatal, c"output[1] == left[1] * right[1]");
            let _cmp = CmpEQImpl_usize_usize(output[2], left[2].wrapping_mul(right[2]));
            rt::check!(_cmp, V8_Fatal, c"output[2] == left[2] * right[2]");
            let _cmp = CmpEQImpl_usize_usize(output[3], left[3].wrapping_mul(right[3]));
            rt::check!(_cmp, V8_Fatal, c"output[3] == left[3] * right[3]");
        }
    }
}

pub static MacroAssemblerX64Test_I64x4Mul_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x4Mul_Test_test_info_() {
    *MacroAssemblerX64Test_I64x4Mul_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d0e4);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x4Mul".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1746,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1746,
            ),
            unique_ptr_d0e4::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x4Mul_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_I64x4Mul_Test,
                    >::internal_new_83234(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x4Mul_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I8x32Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I8x32Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I8x32Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I8x32Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I8x32Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I8x32Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_I8x32Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I8x32Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I8x32Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I8x32Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I8x32Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssembler::I8x32Splat_Register(masm, ymm0, (*kCArgRegs.p())[0]);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[2], 0);
                *v_1
            },
            ymm0,
        );
        MacroAssembler::I8x32Splat(masm, ymm0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[3], 0);
                *v_3
            },
            ymm0,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_ecd9d(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let range_1 = ValueHelper::int8_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i8; 32]);
            rt::local!(output2, [i8; 32]);
            GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr::Call_i8(
                &raw mut f,
                input,
                input_addr,
                output1 as *mut i8,
                output2 as *mut i8,
            );
            for i in 0..32i32 {
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(input, *(output1 as *mut i8).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output1[i]");
                let _cmp = base_CmpEQImpl_T_T_424_d0d1d(input, *(output2 as *mut i8).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I8x32Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I8x32Splat_Test_test_info_() {
    *MacroAssemblerX64Test_I8x32Splat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfbb);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I8x32Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1861,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1861,
            ),
            unique_ptr_bfbb::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I8x32Splat_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_I8x32Splat_Test,
                    >::internal_new_fb98d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I8x32Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I16x16Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x16Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x16Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x16Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x16Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x16Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x16Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x16Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x16Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssembler::I16x16Splat_Register(masm, ymm0, (*kCArgRegs.p())[0]);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[2], 0);
                *v_1
            },
            ymm0,
        );
        MacroAssembler::I16x16Splat(masm, ymm0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[3], 0);
                *v_3
            },
            ymm0,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_1638a(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let range_1 = ValueHelper::int16_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i16; 16]);
            rt::local!(output2, [i16; 16]);
            GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr::Call_i16(
                &raw mut f,
                input,
                input_addr,
                output1 as *mut i16,
                output2 as *mut i16,
            );
            for i in 0..16i32 {
                let _cmp = CmpEQImpl_i16_i16(input, *(output1 as *mut i16).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output1[i]");
                let _cmp = CmpEQImpl_i16_i16(input, *(output2 as *mut i16).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x16Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x16Splat_Test_test_info_() {
    *MacroAssemblerX64Test_I16x16Splat_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_726b);
            string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"I16x16Splat".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    1862,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                    1862,
                ),
                unique_ptr_726b::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x16Splat_Test>>(
                        TestFactoryImpl::<MacroAssemblerX64Test_I16x16Splat_Test>::internal_new_bc2cc(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MacroAssemblerX64Test_I16x16Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I32x8Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssembler::I32x8Splat_Register(masm, ymm0, (*kCArgRegs.p())[0]);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[2], 0);
                *v_1
            },
            ymm0,
        );
        MacroAssembler::I32x8Splat(masm, ymm0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[3], 0);
                *v_3
            },
            ymm0,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_375d1(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let range_1 = ValueHelper::int32_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            let input_addr = &raw mut input;
            rt::local!(output1, [i32; 8]);
            rt::local!(output2, [i32; 8]);
            GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr::Call_i32(
                &raw mut f,
                input,
                input_addr,
                output1 as *mut i32,
                output2 as *mut i32,
            );
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(input, *(output1 as *mut i32).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output1[i]");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(input, *(output2 as *mut i32).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I32x8Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8Splat_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8Splat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d72a);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1863,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1863,
            ),
            unique_ptr_d72a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8Splat_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_I32x8Splat_Test,
                    >::internal_new_6812e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I64x4Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x4Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x4Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x4Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x4Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x4Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x4Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x4Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x4Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssembler::I64x4Splat_Register(masm, ymm0, (*kCArgRegs.p())[0]);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[2], 0);
                *v_1
            },
            ymm0,
        );
        MacroAssembler::I64x4Splat(masm, ymm0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[3], 0);
                *v_3
            },
            ymm0,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_isize_4703::internal_FromBuffer_Isolate_ptr_u8_ptr_a8795(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let range_1 = ValueHelper::int64_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            let input_addr = &raw mut input;
            let mut output1 = rt::room!([isize; 4]);
            let mut output2 = rt::room!([isize; 4]);
            GeneratedCode_i32_isize_4703::Call_isize(
                &raw mut f,
                input,
                input_addr,
                &raw mut output1 as *mut isize,
                &raw mut output2 as *mut isize,
            );
            for i in 0..4i32 {
                let _cmp = CmpEQImpl_isize_isize(input, *(&raw mut output1 as *mut isize).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output1[i]");
                let _cmp = CmpEQImpl_isize_isize(input, *(&raw mut output2 as *mut isize).offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"input == output2[i]");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I64x4Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x4Splat_Test_test_info_() {
    *MacroAssemblerX64Test_I64x4Splat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_ca6b_0ca6b);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x4Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1864,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1864,
            ),
            __Cr_unique_ptr_ca6b_0ca6b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x4Splat_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_I64x4Splat_Test,
                    >::internal_new_37ad3(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x4Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Min_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Min_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F64x4Min_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F64x4Min_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F64x4Min_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F64x4Min_Test_vtable {
        destroy: MacroAssemblerX64Test_F64x4Min_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F64x4Min_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F64x4Min_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F64x4Min_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F64x4Min_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let lhs = ymm1;
        let rhs = ymm2;
        let tmp = ymm3;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        MacroAssembler::F64x4Min(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_28c6a(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::local!(test_cases, vector_array_f64_8);
        vector_array_f64_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f64_8 {
                __begin_: &[
                    __Cr_array_b7f31::<f64, 8> { __elems_: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                    __Cr_array_b7f31::<f64, 8> {
                        __elems_: [
                            double_min, double_min, double_max, double_max, double_max, double_max, double_min,
                            double_min,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f64, 8>; 5] as *const __Cr_array_b7f31<f64, 8>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in rt::each(vector_array_f64_8::begin(test_cases).__i_, vector_array_f64_8::end(test_cases).__i_) {
            for i in 0..4i32 {
                *(&raw mut left as *mut f64).offset(i as isize) =
                    *__Cr_array_b7f31::<f64, 8>::op_index_const(arr, i as usize);
                *(&raw mut right as *mut f64).offset(i as isize) =
                    *__Cr_array_b7f31::<f64, 8>::op_index_const(arr, i.wrapping_add(4) as usize);
            }
            GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr::Call_f64_ptr(
                &raw mut f,
                &raw mut left as *mut f64,
                &raw mut right as *mut f64,
                &raw mut output as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = CmpEQImpl_f64_f64(
                    *(&raw mut output as *mut f64).offset(i as isize),
                    rt::min(
                        *(&raw mut left as *mut f64).offset(i as isize),
                        *(&raw mut right as *mut f64).offset(i as isize),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F64x4Min_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F64x4Min_Test_test_info_() {
    *MacroAssemblerX64Test_F64x4Min_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c9b0);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F64x4Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1868,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1868,
            ),
            unique_ptr_c9b0::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F64x4Min_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F64x4Min_Test,
                    >::internal_new_4103b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F64x4Min_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Max_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Max_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F64x4Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F64x4Max_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F64x4Max_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F64x4Max_Test_vtable {
        destroy: MacroAssemblerX64Test_F64x4Max_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F64x4Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F64x4Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F64x4Max_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F64x4Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let lhs = ymm1;
        let rhs = ymm2;
        let tmp = ymm3;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        MacroAssembler::F64x4Max(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_28c6a(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let double_max: f64 = f64::MAX;
        let double_min: f64 = f64::MIN_POSITIVE;
        rt::local!(test_cases, vector_array_f64_8);
        vector_array_f64_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f64_8 {
                __begin_: &[
                    __Cr_array_b7f31::<f64, 8> { __elems_: [1.0, 2.0, 7.0, 8.0, 5.0, 6.0, 3.0, 4.0] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [32.4, 2.5, 12.4, 62.346, 235.6, 2.36, 1253.4, 63.46] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [34.5, 2.63, 234.6, 34.68, 234.6, 1.264, 23.6, 2.36] },
                    __Cr_array_b7f31::<f64, 8> { __elems_: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0] },
                    __Cr_array_b7f31::<f64, 8> {
                        __elems_: [
                            double_min, double_min, double_max, double_max, double_max, double_max, double_min,
                            double_min,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f64, 8>; 5] as *const __Cr_array_b7f31<f64, 8>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut left = rt::room!([f64; 4]);
        let mut right = rt::room!([f64; 4]);
        let mut output = rt::room!([f64; 4]);
        for arr in rt::each(vector_array_f64_8::begin(test_cases).__i_, vector_array_f64_8::end(test_cases).__i_) {
            for i in 0..4i32 {
                *(&raw mut left as *mut f64).offset(i as isize) =
                    *__Cr_array_b7f31::<f64, 8>::op_index_const(arr, i as usize);
                *(&raw mut right as *mut f64).offset(i as isize) =
                    *__Cr_array_b7f31::<f64, 8>::op_index_const(arr, i.wrapping_add(4) as usize);
            }
            GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr::Call_f64_ptr(
                &raw mut f,
                &raw mut left as *mut f64,
                &raw mut right as *mut f64,
                &raw mut output as *mut f64,
            );
            for i in 0..4i32 {
                let _cmp = CmpEQImpl_f64_f64(
                    *(&raw mut output as *mut f64).offset(i as isize),
                    rt::max(
                        *(&raw mut left as *mut f64).offset(i as isize),
                        *(&raw mut right as *mut f64).offset(i as isize),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F64x4Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F64x4Max_Test_test_info_() {
    *MacroAssemblerX64Test_F64x4Max_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9d19_09d19);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F64x4Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1935,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                1935,
            ),
            __Cr_unique_ptr_9d19_09d19::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F64x4Max_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F64x4Max_Test,
                    >::internal_new_9f155(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F64x4Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Min_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Min_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F32x8Min_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F32x8Min_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F32x8Min_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F32x8Min_Test_vtable {
        destroy: MacroAssemblerX64Test_F32x8Min_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F32x8Min_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F32x8Min_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F32x8Min_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F32x8Min_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let lhs = ymm1;
        let rhs = ymm2;
        let tmp = ymm3;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        MacroAssembler::F32x8Min(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_fafb3(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::local!(test_cases, vector_array_f32_16);
        vector_array_f32_16::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f32_16 {
                __begin_: &[
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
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
                            62.346f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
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
                            34.68f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
                            float_min, float_min, float_max, float_max, float_max, float_max, float_min, float_min,
                            float_max, float_max, float_min, float_min, float_min, float_min, float_max, float_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f32, 16>; 5]
                    as *const __Cr_array_b7f31<f32, 16>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in rt::each(vector_array_f32_16::begin(test_cases).__i_, vector_array_f32_16::end(test_cases).__i_) {
            for i in 0..8i32 {
                *(left as *mut f32).offset(i as isize) = *__Cr_array_b7f31::<f32, 16>::op_index_const(arr, i as usize);
                *(right as *mut f32).offset(i as isize) =
                    *__Cr_array_b7f31::<f32, 16>::op_index_const(arr, i.wrapping_add(8) as usize);
            }
            GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr::Call_f32_ptr(
                &raw mut f,
                left as *mut f32,
                right as *mut f32,
                output as *mut f32,
            );
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_f32_f32(
                    *(output as *mut f32).offset(i as isize),
                    rt::min(*(left as *mut f32).offset(i as isize), *(right as *mut f32).offset(i as isize)),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == std::min(left[i], right[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F32x8Min_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F32x8Min_Test_test_info_() {
    *MacroAssemblerX64Test_F32x8Min_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1bca_31bca);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F32x8Min".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2002,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2002,
            ),
            __Cr_unique_ptr_1bca_31bca::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F32x8Min_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F32x8Min_Test,
                    >::internal_new_b167f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F32x8Min_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Max_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Max_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F32x8Max_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F32x8Max_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F32x8Max_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F32x8Max_Test_vtable {
        destroy: MacroAssemblerX64Test_F32x8Max_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F32x8Max_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F32x8Max_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F32x8Max_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F32x8Max_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let lhs = ymm1;
        let rhs = ymm2;
        let tmp = ymm3;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, rhs, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        // Calculation
        MacroAssembler::F32x8Max(masm, dst, lhs, rhs, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_fafb3(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        rt::local!(test_cases, vector_array_f32_16);
        vector_array_f32_16::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f32_16 {
                __begin_: &[
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 5.0, 6.0, 7.0, 8.0, 1.0, 2.0, 3.0, 4.0],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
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
                            62.346f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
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
                            34.68f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                    },
                    __Cr_array_b7f31::<f32, 16> {
                        __elems_: [
                            float_min, float_min, float_max, float_max, float_max, float_max, float_min, float_min,
                            float_max, float_max, float_min, float_min, float_min, float_min, float_max, float_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f32, 16>; 5]
                    as *const __Cr_array_b7f31<f32, 16>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(left, [f32; 8]);
        rt::local!(right, [f32; 8]);
        rt::local!(output, [f32; 8]);
        for arr in rt::each(vector_array_f32_16::begin(test_cases).__i_, vector_array_f32_16::end(test_cases).__i_) {
            for i in 0..8i32 {
                *(left as *mut f32).offset(i as isize) = *__Cr_array_b7f31::<f32, 16>::op_index_const(arr, i as usize);
                *(right as *mut f32).offset(i as isize) =
                    *__Cr_array_b7f31::<f32, 16>::op_index_const(arr, i.wrapping_add(8) as usize);
            }
            GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr::Call_f32_ptr(
                &raw mut f,
                left as *mut f32,
                right as *mut f32,
                output as *mut f32,
            );
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_f32_f32(
                    *(output as *mut f32).offset(i as isize),
                    rt::max(*(left as *mut f32).offset(i as isize), *(right as *mut f32).offset(i as isize)),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == std::max(left[i], right[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F32x8Max_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F32x8Max_Test_test_info_() {
    *MacroAssemblerX64Test_F32x8Max_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6bf8);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F32x8Max".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2072,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2072,
            ),
            unique_ptr_6bf8::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F32x8Max_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F32x8Max_Test,
                    >::internal_new_9333e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F32x8Max_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = xmm0;
        let lhs = xmm1;
        let tmp = xmm2;
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, dst, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
            *v_2
        });
        SharedMacroAssemblerBase::I16x8ExtMulHighS(masm as *mut SharedMacroAssemblerBase, dst, lhs, dst, tmp);
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
                *v_3
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_17a8a(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_4)
            },
        );
        rt::local!(test_cases, vector_array_i8_32);
        vector_array_i8_32::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_i8_32 {
                __begin_: &[
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, -1, -2, -3, -4, -5, -6, -7, -8, 9,
                            10, 11, -12, -13, 14, 15, -16,
                        ],
                    },
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            1, 1, 1, 1, 1, 1, 1, 1, 127, 126, -128, -1, 64, -64, 3, -3, 2, -2, 4, -4, 5, -5, 6, -6, 7,
                            -7, 8, -8, 9, -9, 10, -10,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<i8, 32>; 2] as *const __Cr_array_b7f31<i8, 32>,
                __size_: 2,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(left, [i8; 16]);
        rt::local!(right, [i8; 16]);
        rt::local!(output, [i16; 8]);
        for arr in rt::each(vector_array_i8_32::begin(test_cases).__i_, vector_array_i8_32::end(test_cases).__i_) {
            for i in 0..16i32 {
                *(left as *mut i8).offset(i as isize) = *__Cr_array_b7f31::<i8, 32>::op_index_const(arr, i as usize);
                *(right as *mut i8).offset(i as isize) =
                    *__Cr_array_b7f31::<i8, 32>::op_index_const(arr, i.wrapping_add(16) as usize);
            }
            GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr::Call_i8_ptr(
                &raw mut f,
                left as *mut i8,
                right as *mut i8,
                output as *mut i16,
            );
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_i16_i16(
                    (*(left as *mut i8).offset(i.wrapping_add(8) as isize) as i16)
                        .wrapping_mul(*(right as *mut i8).offset(i.wrapping_add(8) as isize) as i16),
                    *(output as *mut i16).offset(i as isize),
                );
                rt::check!(_cmp, V8_Fatal, c"static_cast<int16_t>(left[i + 8] * right[i + 8]) == output[i]");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_test_info_() {
    *MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c418);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x8ExtMulHighI8x16SWithDstAliasingSrc2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2142,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2142,
            ),
            unique_ptr_c418::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test>,
                >(TestFactoryImpl::<
                    MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test,
                >::internal_new_7cf86());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x8ExtMulHighI8x16SWithDstAliasingSrc2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn RunExtMulTest_i32_isize_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(i32, i32) -> isize>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = true;
    // Calculation
    match size_of::<isize>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<i32>()) as i32;
    let g = &raw mut output as *mut isize;
    let range_1 = ValueHelper::GetVector_i32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i32>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<i32>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i32>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i32>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: isize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = CmpEQImpl_isize_isize(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn RunExtMulTest_i16_i32_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(i16, i16) -> i32>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = true;
    // Calculation
    match size_of::<i32>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<i16>()) as i32;
    let g = &raw mut output as *mut i32;
    let range_1 = ValueHelper::GetVector_i16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i16>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<i16>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i16>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i16>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: i32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn RunExtMulTest_i8_i16_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(i8, i8) -> i16>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = true;
    // Calculation
    match size_of::<i16>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<i8>()) as i32;
    let g = &raw mut output as *mut i16;
    let range_1 = ValueHelper::GetVector_i8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_i8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<i8>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<i8>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<i8>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<i8>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: i16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = CmpEQImpl_i16_i16(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn RunExtMulTest_u8_u16_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(u8, u8) -> u16>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = false;
    // Calculation
    match size_of::<u16>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<u8>()) as i32;
    let g = &raw mut output as *mut u16;
    let range_1 = ValueHelper::GetVector_u8();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u8();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u8>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<u8>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u8>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u8>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: u16 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn RunExtMulTest_u32_usize_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(u32, u32) -> usize>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = false;
    // Calculation
    match size_of::<usize>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<u32>()) as i32;
    let g = &raw mut output as *mut usize;
    let range_1 = ValueHelper::GetVector_u32();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u32();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u32>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<u32>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u32>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u32>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: usize = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = CmpEQImpl_usize_usize(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

pub unsafe fn RunExtMulTest_u16_u32_fn(isolate: *mut Isolate, expected_op: Option<unsafe fn(u16, u16) -> u32>) {
    if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
        return;
    }
    let _handles = rt::scoped(HandleScope::new(isolate));
    let mut buffer = AllocateAssemblerBuffer(
        AssemblerBase::kDefaultBufferSize as usize,
        std::ptr::null_mut::<rt::c_void>(),
        jit_permission::kMapAsJittable,
    );
    let _buffer = rt::guard(&raw mut buffer);
    rt::local!(assembler, MacroAssembler);
    MacroAssembler::ctor(
        assembler,
        isolate,
        StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
        TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
    );
    let _assembler = rt::guard(assembler);
    let masm = assembler;
    let dst = ymm0;
    let lhs = xmm1;
    let rhs = xmm2;
    let tmp = ymm3;
    // Load array
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, lhs, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
        *v_1
    });
    Assembler::vmovdqu_XMMRegister_Operand(masm as *mut Assembler, rhs, {
        rt::local!(v_2, Operand);
        Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
        *v_2
    });
    let is_signed = false;
    // Calculation
    match size_of::<u32>() {
        8 => {
            MacroAssembler::I64x4ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        4 => {
            MacroAssembler::I32x8ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        2 => {
            MacroAssembler::I16x16ExtMul(masm, dst, lhs, rhs, tmp, is_signed);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
    // Store result array
    Assembler::vmovdqu_Operand_YMMRegister(
        masm as *mut Assembler,
        {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, (*kCArgRegs.p())[2], 0);
            *v_3
        },
        dst,
    );
    Assembler::ret_(masm as *mut Assembler, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
    PrintCode(isolate, desc);
    TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
    // Call the function from C++.
    let this_4 = buffer.op_arrow() as *const TestingAssemblerBuffer;
    let mut f = GeneratedCode_i32_usize_ptr_37c0::internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(
        isolate,
        TestingAssemblerBuffer::start(this_4),
    );
    let mut left = rt::room!([usize; 2]);
    let mut right = rt::room!([usize; 2]);
    let mut output = rt::room!([usize; 4]);
    let lanes = (kSimd128Size as usize / size_of::<u16>()) as i32;
    let g = &raw mut output as *mut u32;
    let range_1 = ValueHelper::GetVector_u16();
    for x in rt::values(range_1.begin(), range_1.end()) {
        let range_2 = ValueHelper::GetVector_u16();
        for y in rt::values(range_2.begin(), range_2.end()) {
            left[0] = 0;
            right[0] = 0;
            let mask: usize = (1 << (size_of::<u16>() * 8)) - 1;
            let lane_x = x as usize & mask;
            let lane_y = y as usize & mask;
            for i in 0..(kSimd128Size as usize / size_of::<u16>()) as i32 / 2 {
                left[0] = left[0] | lane_x.wrapping_shl((8 * size_of::<u16>()).wrapping_mul(i as usize) as u32);
                right[0] = right[0] | lane_y.wrapping_shl((8 * size_of::<u16>()).wrapping_mul(i as usize) as u32);
            }
            left[1] = left[0];
            right[1] = right[0];
            GeneratedCode_i32_usize_ptr_37c0::Call_usize_ptr(
                &raw mut f,
                &raw mut left as *mut usize,
                &raw mut right as *mut usize,
                &raw mut output as *mut usize,
            );
            let expected: u32 = rt::known(expected_op)(x, y);
            for i in 0..lanes {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(expected, *g.offset(i as isize));
                rt::check!(_cmp, V8_Fatal, c"expected == g[i]");
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_i8_i16_fn(isolate, Some(MultiplyLong_i16_i8));
    }
}

pub static MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_test_info_() {
    *MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47ff);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x16ExtMulI8x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2274,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2274,
            ),
            unique_ptr_47ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test>::internal_new_4edab(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x16ExtMulI8x16S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_u8_u16_fn(isolate, Some(MultiplyLong_u16_u8));
    }
}

pub static MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_test_info_() {
    *MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0e0);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x16ExtMulI8x16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2279,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2279,
            ),
            unique_ptr_f0e0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test>::internal_new_94c9a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x16ExtMulI8x16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_i16_i32_fn(isolate, Some(MultiplyLong_i32_i16));
    }
}

pub static MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4f0e);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8ExtMulI16x8S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2284,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2284,
            ),
            unique_ptr_4f0e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test>::internal_new_c9706(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8ExtMulI16x8S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_u16_u32_fn(isolate, Some(MultiplyLong_u32_u16));
    }
}

pub static MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_673a);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8ExtMulI16x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2289,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2289,
            ),
            unique_ptr_673a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test>::internal_new_ef56f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8ExtMulI16x8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_i32_isize_fn(isolate, Some(MultiplyLong_isize_i32));
    }
}

pub static MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_test_info_() {
    *MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33f1);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x4ExtMulI32x4S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2294,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2294,
            ),
            unique_ptr_33f1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test>::internal_new_b0f08(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x4ExtMulI32x4S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        RunExtMulTest_u32_usize_fn(isolate, Some(MultiplyLong_usize_u32));
    }
}

pub static MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_test_info_() {
    *MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c932);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x4ExtMulI32x4U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2299,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2299,
            ),
            unique_ptr_c932::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test>::internal_new_fa8cf(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x4ExtMulI32x4U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        // Calculation
        MacroAssembler::I32x8ExtAddPairwiseI16x16S(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_i16_ptr_i32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_5beac(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let int16_max: i16 = i16::MAX;
        rt::local!(test_cases, vector_array_i16_16);
        vector_array_i16_16::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_i16_16 {
                __begin_: &[
                    __Cr_array_b7f31::<i16, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                    __Cr_array_b7f31::<i16, 16> {
                        __elems_: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115],
                    },
                    __Cr_array_b7f31::<i16, 16> { __elems_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    __Cr_array_b7f31::<i16, 16> {
                        __elems_: [-1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16],
                    },
                    __Cr_array_b7f31::<i16, 16> {
                        __elems_: [
                            int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max,
                            int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max, int16_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<i16, 16>; 5]
                    as *const __Cr_array_b7f31<i16, 16>,
                __size_: 5,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [i16; 16]);
        rt::local!(output, [i32; 8]);
        for arr in rt::each(vector_array_i16_16::begin(test_cases).__i_, vector_array_i16_16::end(test_cases).__i_) {
            for i in 0..16i32 {
                *(input as *mut i16).offset(i as isize) = *__Cr_array_b7f31::<i16, 16>::op_index_const(arr, i as usize);
            }
            GeneratedCode_i32_i16_ptr_i32_ptr::Call_i16_ptr(&raw mut f, input as *mut i16, output as *mut i32);
            for i in 0..8i32 {
                let _cmp =
                    base_CmpEQImpl_T_T_424_52daf(
                        *(output as *mut i32).offset(i as isize),
                        (*(input as *mut i16).offset(2i32.wrapping_mul(i) as isize) as i32).wrapping_add(
                            *(input as *mut i16).offset(2i32.wrapping_mul(i).wrapping_add(1) as isize) as i32,
                        ),
                    );
                rt::check!(_cmp, V8_Fatal, c"output[i] == (int32_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6a87_36a87);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8ExtAddPairwiseI16x16S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2304,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2304,
            ),
            __Cr_unique_ptr_6a87_36a87::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test>::internal_new_2ec20(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        // Calculation
        MacroAssembler::I16x16ExtAddPairwiseI8x32S(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_i8_ptr_i16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_358f6(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let int8_max: i8 = i8::MAX;
        rt::local!(test_cases, vector_array_i8_32);
        vector_array_i8_32::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_i8_32 {
                __begin_: &[
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
                            25, 26, 27, 28, 29, 30, 31,
                        ],
                    },
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0, 0,
                        ],
                    },
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            -1, 2, 3, -4, -5, 6, 7, -8, -9, 10, 11, -12, -13, 14, 15, -16, -17, 18, 19, -20, -21, 22,
                            23, -24, -25, 26, 27, -28, -29, 30, 31, 0,
                        ],
                    },
                    __Cr_array_b7f31::<i8, 32> {
                        __elems_: [
                            int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                            int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                            int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max, int8_max,
                            int8_max, int8_max, int8_max, int8_max, int8_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<i8, 32>; 4] as *const __Cr_array_b7f31<i8, 32>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [i8; 32]);
        rt::local!(output, [i16; 16]);
        for arr in rt::each(vector_array_i8_32::begin(test_cases).__i_, vector_array_i8_32::end(test_cases).__i_) {
            for i in 0..32i32 {
                *(input as *mut i8).offset(i as isize) = *__Cr_array_b7f31::<i8, 32>::op_index_const(arr, i as usize);
            }
            GeneratedCode_i32_i8_ptr_i16_ptr::Call_i8_ptr_i16_ptr(&raw mut f, input as *mut i8, output as *mut i16);
            for i in 0..16i32 {
                let _cmp = CmpEQImpl_i16_i16(
                    *(output as *mut i16).offset(i as isize),
                    (*(input as *mut i8).offset(2i32.wrapping_mul(i) as isize) as i16)
                        .wrapping_add(*(input as *mut i8).offset(2i32.wrapping_mul(i).wrapping_add(1) as isize) as i16),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == (int16_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_test_info_() {
    *MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6649);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x16ExtAddPairwiseI8x32S".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2362,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2362,
            ),
            unique_ptr_6649::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test>::internal_new_f6d8d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32S_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        // Calculation
        MacroAssembler::I32x8ExtAddPairwiseI16x16U(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_u16_ptr_u32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_e19ab(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let uint16_max: u16 = u16::MAX;
        rt::local!(test_cases, vector_array_u16_16);
        vector_array_u16_16::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_u16_16 {
                __begin_: &[
                    __Cr_array_b7f31::<u16, 16> { __elems_: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15] },
                    __Cr_array_b7f31::<u16, 16> {
                        __elems_: [10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 110, 111, 112, 113, 114, 115],
                    },
                    __Cr_array_b7f31::<u16, 16> { __elems_: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
                    __Cr_array_b7f31::<u16, 16> {
                        __elems_: [
                            uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max,
                            uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max, uint16_max,
                            uint16_max, uint16_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<u16, 16>; 4]
                    as *const __Cr_array_b7f31<u16, 16>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u32; 8]);
        for arr in rt::each(vector_array_u16_16::begin(test_cases).__i_, vector_array_u16_16::end(test_cases).__i_) {
            for i in 0..16i32 {
                *(input as *mut u16).offset(i as isize) = *__Cr_array_b7f31::<u16, 16>::op_index_const(arr, i as usize);
            }
            GeneratedCode_i32_u16_ptr_u32_ptr::Call_u16_ptr_u32_ptr(&raw mut f, input as *mut u16, output as *mut u32);
            for i in 0..8i32 {
                let _cmp =
                    base_CmpEQImpl_T_T_424_88ed3(
                        *(output as *mut u32).offset(i as isize),
                        (*(input as *mut u16).offset(2i32.wrapping_mul(i) as isize) as u32).wrapping_add(
                            *(input as *mut u16).offset(2i32.wrapping_mul(i).wrapping_add(1) as isize) as u32,
                        ),
                    );
                rt::check!(_cmp, V8_Fatal, c"output[i] == (uint32_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3df0);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8ExtAddPairwiseI16x16U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2424,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2424,
            ),
            unique_ptr_3df0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test>::internal_new_81314(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8ExtAddPairwiseI16x16U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        // Calculation
        MacroAssembler::I16x16ExtAddPairwiseI8x32U(masm, dst, src, tmp);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_u8_ptr_u16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_65940(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let uint8_max: u8 = u8::MAX;
        rt::local!(test_cases, vector_array_u8_32);
        vector_array_u8_32::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_u8_32 {
                __begin_: &[
                    __Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
                            25, 26, 27, 28, 29, 30, 31,
                        ],
                    },
                    __Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
                            0, 0,
                        ],
                    },
                    __Cr_array_b7f31::<u8, 32> {
                        __elems_: [
                            uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                            uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                            uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                            uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max, uint8_max,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<u8, 32>; 3] as *const __Cr_array_b7f31<u8, 32>,
                __size_: 3,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [u8; 32]);
        rt::local!(output, [u16; 16]);
        for arr in rt::each(vector_array_u8_32::begin(test_cases).__i_, vector_array_u8_32::end(test_cases).__i_) {
            for i in 0..32i32 {
                *(input as *mut u8).offset(i as isize) = *__Cr_array_b7f31::<u8, 32>::op_index_const(arr, i as usize);
            }
            GeneratedCode_i32_u8_ptr_u16_ptr::Call_u8_ptr(&raw mut f, input as *mut u8, output as *mut u16);
            for i in 0..16i32 {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    *(output as *mut u16).offset(i as isize),
                    (*(input as *mut u8).offset(2i32.wrapping_mul(i) as isize) as u16)
                        .wrapping_add(*(input as *mut u8).offset(2i32.wrapping_mul(i).wrapping_add(1) as isize) as u16),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == (uint16_t)(input[2 * i] + input[2 * i + 1])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_test_info_() {
    *MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a313);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x16ExtAddPairwiseI8x32U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2481,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2481,
            ),
            unique_ptr_a313::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test>::internal_new_8f0a3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x16ExtAddPairwiseI8x32U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F64x4Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F64x4Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F64x4Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F64x4Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F64x4Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_F64x4Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F64x4Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F64x4Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F64x4Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F64x4Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        Assembler::vmovsd_XMMRegister_Operand(masm as *mut Assembler, xmm1, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        MacroAssembler::F64x4Splat(masm, ymm2, xmm1);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            ymm2,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f64_ptr_f64_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_dcd6b(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let kLaneNum: i32 = 4;
        let mut output = rt::room!([f64; 4]);
        let range_1 = ValueHelper::float64_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            GeneratedCode_i32_f64_ptr_f64_ptr::Call_f64_ptr_f64_ptr(
                &raw mut f,
                &raw mut input,
                &raw mut output as *mut f64,
            );
            for i in 0..kLaneNum {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    0,
                    rt::memcmp(
                        &raw mut input as *const rt::c_void,
                        (&raw mut output as *mut f64).offset(i as isize) as *const rt::c_void,
                        size_of::<f64>(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(&input, &output[i], sizeof(double))");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F64x4Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F64x4Splat_Test_test_info_() {
    *MacroAssemblerX64Test_F64x4Splat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a3f);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F64x4Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2542,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2542,
            ),
            unique_ptr_7a3f::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F64x4Splat_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F64x4Splat_Test,
                    >::internal_new_8f02e(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F64x4Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Splat_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_F32x8Splat_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_F32x8Splat_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_F32x8Splat_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_F32x8Splat_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_F32x8Splat_Test_vtable {
        destroy: MacroAssemblerX64Test_F32x8Splat_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_F32x8Splat_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_F32x8Splat_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_F32x8Splat_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_F32x8Splat_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        Assembler::vmovss_XMMRegister_Operand(masm as *mut Assembler, xmm1, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        MacroAssembler::F32x8Splat(masm, ymm2, xmm1);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            ymm2,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f32_ptr_f32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_fa831(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let kLaneNum: i32 = 8;
        rt::local!(output, [f32; 8]);
        let range_1 = ValueHelper::float32_vector();
        for mut input in rt::values(range_1.begin(), range_1.end()) {
            GeneratedCode_i32_f32_ptr_f32_ptr::Call_f32_ptr_f32_ptr(&raw mut f, &raw mut input, output as *mut f32);
            for i in 0..kLaneNum {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    0,
                    rt::memcmp(
                        &raw mut input as *const rt::c_void,
                        (output as *mut f32).offset(i as isize) as *const rt::c_void,
                        size_of::<f32>(),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(&input, &output[i], sizeof(float))");
            }
        }
    }
}

pub static MacroAssemblerX64Test_F32x8Splat_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_F32x8Splat_Test_test_info_() {
    *MacroAssemblerX64Test_F32x8Splat_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_757b);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F32x8Splat".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2576,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2576,
            ),
            unique_ptr_757b::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_F32x8Splat_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_F32x8Splat_Test,
                    >::internal_new_3bde4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_F32x8Splat_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8SConvertF32x8_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8SConvertF32x8_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I32x8SConvertF32x8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I32x8SConvertF32x8_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I32x8SConvertF32x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I32x8SConvertF32x8_Test_vtable {
        destroy: MacroAssemblerX64Test_I32x8SConvertF32x8_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I32x8SConvertF32x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I32x8SConvertF32x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I32x8SConvertF32x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I32x8SConvertF32x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        let scratch = r10;
        // Load array
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        // Calculation
        MacroAssembler::I32x8SConvertF32x8(masm, dst, src, tmp, scratch);
        // Store result array
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_f32_ptr_i32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_5949b(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let convert_to_int = MacroAssemblerX64Test_I32x8SConvertF32x8_Test_TestBody_Lambda { _empty: 0 };
        let float_max: f32 = f32::MAX;
        let float_min: f32 = f32::MIN_POSITIVE;
        let NaN: f32 = f32::NAN;
        rt::local!(test_cases, vector_array_f32_8);
        vector_array_f32_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f32_8 {
                __begin_: &[
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            32.4f64 as f32,
                            2.5f64 as f32,
                            12.4f64 as f32,
                            62.346f64 as f32,
                            235.6f64 as f32,
                            2.36f64 as f32,
                            1253.4f64 as f32,
                            63.46f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            34.5f64 as f32,
                            2.63f64 as f32,
                            234.6f64 as f32,
                            34.68f64 as f32,
                            -234.6f64 as f32,
                            -1.264f64 as f32,
                            -23.6f64 as f32,
                            -2.36f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> { __elems_: [NaN, 0.0, 0.0, 0.0, NaN, -NaN, 0.0, 0.0] },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            float_max,
                            float_max,
                            float_min,
                            float_min,
                            float_max + 1.0,
                            float_max + 1.0,
                            float_min - 1.0,
                            float_min - 1.0,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f32, 8>; 4] as *const __Cr_array_b7f31<f32, 8>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [f32; 8]);
        rt::local!(output, [i32; 8]);
        for arr in rt::each(vector_array_f32_8::begin(test_cases).__i_, vector_array_f32_8::end(test_cases).__i_) {
            for i in 0..8i32 {
                *(input as *mut f32).offset(i as isize) = *__Cr_array_b7f31::<f32, 8>::op_index_const(arr, i as usize);
            }
            GeneratedCode_i32_f32_ptr_i32_ptr::Call_f32_ptr_i32_ptr(&raw mut f, input as *mut f32, output as *mut i32);
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(
                    *(output as *mut i32).offset(i as isize),
                    MacroAssemblerX64Test_I32x8SConvertF32x8_Test_TestBody_Lambda::call(
                        &raw const convert_to_int,
                        *(input as *mut f32).offset(i as isize) as f64,
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == convert_to_int(input[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I32x8SConvertF32x8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I32x8SConvertF32x8_Test_test_info_() {
    *MacroAssemblerX64Test_I32x8SConvertF32x8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3b15_f4e3004397463b15);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I32x8SConvertF32x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2610,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2610,
            ),
            __Cr_unique_ptr_3b15_f4e3004397463b15::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I32x8SConvertF32x8_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I32x8SConvertF32x8_Test>::internal_new_88662(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I32x8SConvertF32x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I32x8SConvertF32x8_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MacroAssemblerX64Test_I32x8SConvertF32x8_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f64) -> i32 {
        if isnan_f64(val) {
            return 0;
        }
        if val < kMinInt as f64 {
            return kMinInt;
        }
        if val > kMaxInt as f64 {
            return kMaxInt;
        }
        rt::f64_to_i32(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8SConvertF16x8_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8SConvertF16x8_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I16x8SConvertF16x8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x8SConvertF16x8_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x8SConvertF16x8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x8SConvertF16x8_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x8SConvertF16x8_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x8SConvertF16x8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x8SConvertF16x8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x8SConvertF16x8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x8SConvertF16x8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        let scratch = r10;
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        MacroAssembler::I16x8SConvertF16x8(masm, dst, src.base, tmp, scratch);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_u16_ptr_i16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_e7ef3(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let convert_to_int = MacroAssemblerX64Test_I16x8SConvertF16x8_Test_TestBody_Lambda { _empty: 0 };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let NaN: f32 = f32::NAN;
        let neg_zero = base_bit_cast_T_144_2b5b3::<u32, f32>(&0x80000000);
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::local!(test_cases, vector_array_f32_8);
        vector_array_f32_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f32_8 {
                __begin_: &[
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            32.4f64 as f32,
                            2.5f64 as f32,
                            12.4f64 as f32,
                            62.346f64 as f32,
                            235.6f64 as f32,
                            2.36f64 as f32,
                            1253.4f64 as f32,
                            63.46f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            34.5f64 as f32,
                            2.63f64 as f32,
                            234.6f64 as f32,
                            34.68f64 as f32,
                            -234.6f64 as f32,
                            -1.264f64 as f32,
                            -23.6f64 as f32,
                            -2.36f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> { __elems_: [NaN, 0.0, 0.0, neg_zero, NaN, -NaN, neg_zero, neg_zero] },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            fp16_max,
                            fp16_max,
                            fp16_min,
                            fp16_min,
                            fp16_max + 1.0,
                            inf,
                            fp16_min - 1.0,
                            neg_inf,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f32, 8>; 4] as *const __Cr_array_b7f31<f32, 8>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [u16; 16]);
        rt::local!(output, [i16; 16]);
        for arr in rt::each(vector_array_f32_8::begin(test_cases).__i_, vector_array_f32_8::end(test_cases).__i_) {
            for i in 0..8i32 {
                *(input as *mut u16).offset(i as isize) =
                    fp16_ieee_from_fp32_value(*__Cr_array_b7f31::<f32, 8>::op_index_const(arr, i as usize));
            }
            GeneratedCode_i32_u16_ptr_i16_ptr::Call_u16_ptr_i16_ptr(&raw mut f, input as *mut u16, output as *mut i16);
            for i in 0..8i32 {
                let _cmp = CmpEQImpl_i16_i16(
                    *(output as *mut i16).offset(i as isize),
                    MacroAssemblerX64Test_I16x8SConvertF16x8_Test_TestBody_Lambda::call(
                        &raw const convert_to_int,
                        *__Cr_array_b7f31::<f32, 8>::op_index_const(arr, i as usize),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == convert_to_int(arr[i])");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x8SConvertF16x8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x8SConvertF16x8_Test_test_info_() {
    *MacroAssemblerX64Test_I16x8SConvertF16x8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_49c2);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x8SConvertF16x8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2678,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2678,
            ),
            unique_ptr_49c2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x8SConvertF16x8_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x8SConvertF16x8_Test>::internal_new_1cb3b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x8SConvertF16x8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8SConvertF16x8_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MacroAssemblerX64Test_I16x8SConvertF16x8_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f32) -> i16 {
        if isnan(val) {
            return 0;
        }
        if val < kMinInt16 as f32 {
            return kMinInt16 as i16;
        }
        if val > kMaxInt16 as f32 {
            return kMaxInt16 as i16;
        }
        rt::f32_to_i16(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8TruncF16x8U_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8TruncF16x8U_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_I16x8TruncF16x8U_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I16x8TruncF16x8U_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I16x8TruncF16x8U_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I16x8TruncF16x8U_Test_vtable {
        destroy: MacroAssemblerX64Test_I16x8TruncF16x8U_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I16x8TruncF16x8U_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I16x8TruncF16x8U_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I16x8TruncF16x8U_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I16x8TruncF16x8U_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = ymm0;
        let src = ymm1;
        let tmp = ymm2;
        Assembler::vmovdqu_YMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        MacroAssembler::I16x8TruncF16x8U(masm, dst, src.base, tmp);
        Assembler::vmovdqu_Operand_YMMRegister(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_u16_ptr_u16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_e09ab(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let convert_to_uint = MacroAssemblerX64Test_I16x8TruncF16x8U_Test_TestBody_Lambda { _empty: 0 };
        let fp16_max: f32 = 65504.0;
        let fp16_min = -fp16_max;
        let NaN: f32 = f32::NAN;
        let neg_zero = base_bit_cast_T_144_2b5b3::<u32, f32>(&0x80000000);
        let inf: f32 = f32::INFINITY;
        let neg_inf: f32 = -f32::INFINITY;
        rt::local!(test_cases, vector_array_f32_8);
        vector_array_f32_8::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list_array_f32_8 {
                __begin_: &[
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            32.4f64 as f32,
                            2.5f64 as f32,
                            12.4f64 as f32,
                            62.346f64 as f32,
                            235.6f64 as f32,
                            2.36f64 as f32,
                            1253.4f64 as f32,
                            63.46f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            34.5f64 as f32,
                            2.63f64 as f32,
                            234.6f64 as f32,
                            34.68f64 as f32,
                            -234.6f64 as f32,
                            -1.264f64 as f32,
                            -23.6f64 as f32,
                            -2.36f64 as f32,
                        ],
                    },
                    __Cr_array_b7f31::<f32, 8> { __elems_: [NaN, 0.0, 0.0, neg_zero, NaN, -NaN, neg_zero, neg_zero] },
                    __Cr_array_b7f31::<f32, 8> {
                        __elems_: [
                            fp16_max,
                            fp16_max,
                            fp16_min,
                            fp16_min,
                            fp16_max + 1.0,
                            inf,
                            fp16_min - 1.0,
                            neg_inf,
                        ],
                    },
                ] as *const [__Cr_array_b7f31<f32, 8>; 4] as *const __Cr_array_b7f31<f32, 8>,
                __size_: 4,
            },
        );
        let _test_cases = rt::guard(test_cases);
        rt::local!(input, [u16; 16]);
        rt::local!(output, [u16; 16]);
        for arr in rt::each(vector_array_f32_8::begin(test_cases).__i_, vector_array_f32_8::end(test_cases).__i_) {
            for i in 0..8i32 {
                *(input as *mut u16).offset(i as isize) =
                    fp16_ieee_from_fp32_value(*__Cr_array_b7f31::<f32, 8>::op_index_const(arr, i as usize));
            }
            GeneratedCode_i32_u16_ptr_u16_ptr::Call_u16_ptr_u16_ptr(&raw mut f, input as *mut u16, output as *mut u16);
            for i in 0..8i32 {
                let _cmp = base_CmpEQImpl_T_T_424_eb435(
                    *(output as *mut u16).offset(i as isize),
                    MacroAssemblerX64Test_I16x8TruncF16x8U_Test_TestBody_Lambda::call(
                        &raw const convert_to_uint,
                        fp16_ieee_to_fp32_value(*(input as *mut u16).offset(i as isize)),
                    ),
                );
                rt::check!(_cmp, V8_Fatal, c"output[i] == convert_to_uint(fp16_ieee_to_fp32_value(input[i]))");
            }
        }
    }
}

pub static MacroAssemblerX64Test_I16x8TruncF16x8U_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I16x8TruncF16x8U_Test_test_info_() {
    *MacroAssemblerX64Test_I16x8TruncF16x8U_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_07f2);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I16x8TruncF16x8U".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2750,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2750,
            ),
            unique_ptr_07f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I16x8TruncF16x8U_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I16x8TruncF16x8U_Test>::internal_new_8a6ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I16x8TruncF16x8U_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I16x8TruncF16x8U_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl MacroAssemblerX64Test_I16x8TruncF16x8U_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, val: f32) -> u16 {
        if isnan(val) {
            return 0;
        }
        if val < 0.0 {
            return 0;
        }
        if val > kMaxUInt16 as f32 {
            return kMaxUInt16 as u16;
        }
        rt::f32_to_u16(val)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_Cvtpd2ph_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_Cvtpd2ph_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_Cvtpd2ph_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_Cvtpd2ph_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_Cvtpd2ph_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_Cvtpd2ph_Test_vtable {
        destroy: MacroAssemblerX64Test_Cvtpd2ph_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_Cvtpd2ph_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_Cvtpd2ph_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_Cvtpd2ph_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_Cvtpd2ph_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(F16C) || !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(assembler, MacroAssembler);
        MacroAssembler::ctor(
            assembler,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _assembler = rt::guard(assembler);
        let masm = assembler;
        MacroAssemblerBase::set_root_array_available(masm as *mut MacroAssemblerBase, false);
        let dst = xmm0;
        let src = xmm1;
        let tmp = r8;
        Assembler::vmovsd_XMMRegister_Operand(masm as *mut Assembler, src, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        MacroAssembler::Cvtpd2ph(masm, dst, src, tmp);
        Assembler::vmovss(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            dst,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm as *mut Assembler,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        PrintCode(isolate, desc);
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_f64_ptr_u16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_3d2a1(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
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
        rt::local!(test_cases, vector_f64);
        vector_f64::__Cr_ctor_T_494ed(
            test_cases,
            initializer_list::<f64> {
                __begin_: &[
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
                    0.0000610053539276123,
                ] as *const [f64; 27] as *const f64,
                __size_: 27,
            },
        );
        let _test_cases = rt::guard(test_cases);
        let mut input = 0.0f64;
        let mut output = rt::room!([u16; 2]);
        for val in rt::each(vector_f64::begin(test_cases).__i_, vector_f64::end(test_cases).__i_) {
            input = *val;
            GeneratedCode_i32_f64_ptr_u16_ptr::Call_f64_ptr_u16_ptr(
                &raw mut f,
                &raw mut input,
                &raw mut output as *mut u16,
            );
            let _cmp = base_CmpEQImpl_T_T_424_eb435(output[0], DoubleToFloat16(*val));
            rt::check!(_cmp, V8_Fatal, c"output[0] == DoubleToFloat16(val)");
        }
    }
}

pub static MacroAssemblerX64Test_Cvtpd2ph_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_Cvtpd2ph_Test_test_info_() {
    *MacroAssemblerX64Test_Cvtpd2ph_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e6b1_6e6b1);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Cvtpd2ph".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2821,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2821,
            ),
            __Cr_unique_ptr_e6b1_6e6b1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_Cvtpd2ph_Test>>(TestFactoryImpl::<
                        MacroAssemblerX64Test_Cvtpd2ph_Test,
                    >::internal_new_74045(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_Cvtpd2ph_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_vtable {
        destroy: MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for I64x2ShrS with shift count 63:
        //   - x64: 2-instruction sequence: pshufd/vpshufd + psrad/vpsrad
        let size_63: i32;
        {
            let mut buffer = AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            rt::local!(masm, MacroAssembler);
            MacroAssembler::ctor(
                masm,
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
                TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
            );
            let _masm = rt::guard(masm);
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm0, {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
                *v_1
            });
            SharedMacroAssemblerBase::I64x2ShrSPreAvx10(masm as *mut SharedMacroAssemblerBase, xmm0, xmm0, 63, xmm1);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_2, Operand);
                    Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                    *v_2
                },
                xmm0,
            );
            Assembler::ret_(masm as *mut Assembler, 0);
            let mut desc = CodeDesc::new();
            Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
            size_63 = desc.instr_size;
            // Run and assert correctness
            TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
            let mut f = GeneratedCode_i32_isize_ptr_isize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_3e054(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_3)
                },
            );
            let mut input: [isize; 2] = [1, -2];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCode_i32_isize_ptr_isize_ptr::Call_isize_ptr(
                &raw mut f,
                &raw mut input as *mut isize,
                &raw mut output as *mut isize,
            );
            let _cmp = CmpEQImpl_isize_isize(output[0], 1 >> 63);
            rt::check!(_cmp, V8_Fatal, c"output[0] == static_cast<int64_t>(1) >> 63");
            let _cmp = CmpEQImpl_isize_isize(output[1], -2 >> 63);
            rt::check!(_cmp, V8_Fatal, c"output[1] == static_cast<int64_t>(-2) >> 63");
        }
        let size_other: i32;
        {
            let mut buffer = AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer_2 = rt::guard(&raw mut buffer);
            rt::local!(masm, MacroAssembler);
            MacroAssembler::ctor(
                masm,
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
                TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
            );
            let _masm_2 = rt::guard(masm);
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm0, {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, (*kCArgRegs.p())[0], 0);
                *v_4
            });
            SharedMacroAssemblerBase::I64x2ShrSPreAvx10(masm as *mut SharedMacroAssemblerBase, xmm0, xmm0, 13, xmm1);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_5, Operand);
                    Operand::ctor_Register_i32(v_5, (*kCArgRegs.p())[1], 0);
                    *v_5
                },
                xmm0,
            );
            Assembler::ret_(masm as *mut Assembler, 0);
            let mut desc = CodeDesc::new();
            Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
            size_other = desc.instr_size;
            // Run and assert correctness
            TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
            let mut f = GeneratedCode_i32_isize_ptr_isize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_3e054(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                {
                    let this_6 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                    TestingAssemblerBuffer::start(this_6)
                },
            );
            let mut input: [isize; 2] = [isize::MAX, isize::MIN];
            let mut output: [isize; 2] = [0, 0];
            GeneratedCode_i32_isize_ptr_isize_ptr::Call_isize_ptr(
                &raw mut f,
                &raw mut input as *mut isize,
                &raw mut output as *mut isize,
            );
            let _cmp = CmpEQImpl_isize_isize(output[0], isize::MAX >> 13);
            rt::check!(_cmp, V8_Fatal, c"output[0] == std::numeric_limits<int64_t>::max() >> 13");
            let _cmp = CmpEQImpl_isize_isize(output[1], isize::MIN >> 13);
            rt::check!(_cmp, V8_Fatal, c"output[1] == std::numeric_limits<int64_t>::min() >> 13");
        }
        let _cmp = CmpLTImpl_i32_i32(size_63, size_other);
        rt::check!(_cmp, V8_Fatal, c"size_63 < size_other");
    }
}

pub static MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_test_info_() {
    *MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88f6);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I64x2ShrS_SignReplication_63".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2916,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2916,
            ),
            unique_ptr_88f6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test>::internal_new_bbe53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I64x2ShrS_SignReplication_63_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test),
    pub Setup: unsafe fn(
        *mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_vtable {
        destroy: MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        // Expected Optimal Codegen for I8x16ShrS with shift count 7:
        //   - x64: instruction sequence: pxor/vpxor + pcmpgtb/vpcmpgtb +
        //   (if necessary based on register choices) movaps/vmovaps
        let run_test = MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_TestBody_Lambda { this_: this, isolate };
        let _cmp = CmpLTImpl_i32_i32(
            MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_TestBody_Lambda::call(&raw const run_test, 7),
            MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_TestBody_Lambda::call(&raw const run_test, 3),
        );
        rt::check!(_cmp, V8_Fatal, c"run_test(7) < run_test(3)");
    }
}

pub static MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_test_info_() {
    *MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c351);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"I8x16ShrS_SignReplication_7".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2976,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                2976,
            ),
            unique_ptr_c351::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test>::internal_new_87b99(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_TestBody_Lambda {
    pub this_: *mut MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test,
    pub isolate: *mut Isolate,
}

impl MacroAssemblerX64Test_I8x16ShrS_SignReplication_7_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, shift: u8) -> i32 {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            (*this).isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm0, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, (*kCArgRegs.p())[0], 0);
            *v_1
        });
        SharedMacroAssemblerBase::I8x16ShrS(masm as *mut SharedMacroAssemblerBase, xmm0, xmm0, shift, xmm1);
        Assembler::movdqu(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, (*kCArgRegs.p())[1], 0);
                *v_2
            },
            xmm0,
        );
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, (*this).isolate, &raw mut desc);
        // Run and assert correctness
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_i32_i8_ptr_i8_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_e91fa(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                (*this).this_ as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let mut input: [i8; 16] = [1, -2, 127, -128, 0, -1, 42, -42, 10, -20, 30, -40, 50, -60, 70, -80];
        let mut output: [i8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        GeneratedCode_i32_i8_ptr_i8_ptr::Call_i8_ptr_i8_ptr(
            &raw mut f,
            &raw mut input as *mut i8,
            &raw mut output as *mut i8,
        );
        for i in 0..16i32 {
            let _cmp = base_CmpEQImpl_T_T_424_d0d1d(
                *(&raw mut output as *mut i8).offset(i as isize),
                (*(&raw mut input as *mut i8).offset(i as isize) as i32).wrapping_shr(shift as u32) as i8,
            );
            rt::check!(_cmp, V8_Fatal, c"output[i] == static_cast<int8_t>(input[i] >> shift)");
        }
        desc.instr_size
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_PshufdOptimization_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MacroAssemblerX64Test_PshufdOptimization_Test_vtable {
    pub destroy: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test),
    pub delete: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test),
    pub SetUp: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test),
    pub TearDown: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test),
    pub TestBody: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test),
    pub Setup: unsafe fn(*mut MacroAssemblerX64Test_PshufdOptimization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MacroAssemblerX64Test_PshufdOptimization_Test_VTABLE: rt::Const<(
    rt::VTable<MacroAssemblerX64Test_PshufdOptimization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MacroAssemblerX64Test_PshufdOptimization_Test_vtable {
        destroy: MacroAssemblerX64Test_PshufdOptimization_Test::dtor,
        delete: |p0| unsafe {
            MacroAssemblerX64Test_PshufdOptimization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MacroAssemblerX64Test_PshufdOptimization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MacroAssemblerX64Test_PshufdOptimization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MacroAssemblerX64Test_PshufdOptimization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _handles = rt::scoped(HandleScope::new(isolate));
        let xmm_regs: [XMMRegister; 16] =
            [xmm0, xmm1, xmm2, xmm3, xmm4, xmm5, xmm6, xmm7, xmm8, xmm9, xmm10, xmm11, xmm12, xmm13, xmm14, xmm15];
        for dst in rt::values_in(&raw const xmm_regs) {
            for src in rt::values_in(&raw const xmm_regs) {
                let mut buffer = AllocateAssemblerBuffer(
                    AssemblerBase::kDefaultBufferSize as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    jit_permission::kMapAsJittable,
                );
                let _buffer = rt::guard(&raw mut buffer);
                rt::local!(masm, MacroAssembler);
                MacroAssembler::ctor(
                    masm,
                    isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
                    TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
                );
                let _masm = rt::guard(masm);
                let size_before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
                SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, dst, src, 0);
                let size = AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(size_before);
                let code = AssemblerBase::buffer_start(masm as *const AssemblerBase).offset(size_before as isize);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"size".as_ptr(), c"5".as_ptr(), &raw const size, &5);
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_1, Message);
                            rt::temp!(t_3, AssertHelper);
                            Message::ctor(t_1.p());
                            let a_2 = t_1.live() as *const Message;
                            AssertHelper::ctor(
                                t_3.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                3035,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                if src.base.code() > 7 {
                    // When src is in xmm8-xmm15, VPBROADCASTD is 5 bytes:
                    // 3-byte VEX prefix (0xC4) + opcode 0x58 + ModR/M
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC4".as_ptr(),
                            code.add(0),
                            &0xC4,
                        );
                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_4, Message);
                                rt::temp!(t_6, AssertHelper);
                                Message::ctor(t_4.p());
                                let a_5 = t_4.live() as *const Message;
                                AssertHelper::ctor(
                                    t_6.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3040,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_6.live(), a_5);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[3]".as_ptr(),
                            c"0x58".as_ptr(),
                            code.add(3),
                            &0x58,
                        );
                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_7, Message);
                                rt::temp!(t_9, AssertHelper);
                                Message::ctor(t_7.p());
                                let a_8 = t_7.live() as *const Message;
                                AssertHelper::ctor(
                                    t_9.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3041,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_9.live(), a_8);
                            }
                        }
                    }
                } else {
                    // When src is in xmm0-xmm7, VPSHUFD is 5 bytes:
                    // 2-byte VEX prefix (0xC5) + opcode 0x70 + ModR/M + imm8(0x00)
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC5".as_ptr(),
                            code.add(0),
                            &0xC5,
                        );
                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_10, Message);
                                rt::temp!(t_12, AssertHelper);
                                Message::ctor(t_10.p());
                                let a_11 = t_10.live() as *const Message;
                                AssertHelper::ctor(
                                    t_12.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3045,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_12.live(), a_11);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[2]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(2),
                            &0x70,
                        );
                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_13, Message);
                                rt::temp!(t_15, AssertHelper);
                                Message::ctor(t_13.p());
                                let a_14 = t_13.live() as *const Message;
                                AssertHelper::ctor(
                                    t_15.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3046,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_15.live(), a_14);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[4]".as_ptr(),
                            c"0x00".as_ptr(),
                            code.add(4),
                            &0,
                        );
                        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_16, Message);
                                rt::temp!(t_18, AssertHelper);
                                Message::ctor(t_16.p());
                                let a_17 = t_16.live() as *const Message;
                                AssertHelper::ctor(
                                    t_18.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3047,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_18.live(), a_17);
                            }
                        }
                    }
                }
            }
        }
        // Non-zero shuffle should always emit VPSHUFD
        for dst in rt::values_in(&raw const xmm_regs) {
            for src in rt::values_in(&raw const xmm_regs) {
                let mut buffer = AllocateAssemblerBuffer(
                    AssemblerBase::kDefaultBufferSize as usize,
                    std::ptr::null_mut::<rt::c_void>(),
                    jit_permission::kMapAsJittable,
                );
                let _buffer_2 = rt::guard(&raw mut buffer);
                rt::local!(masm, MacroAssembler);
                MacroAssembler::ctor(
                    masm,
                    isolate,
                    StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
                    TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
                );
                let _masm_2 = rt::guard(masm);
                let size_before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
                SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, dst, src, 0x55);
                let size = AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(size_before);
                let code = AssemblerBase::buffer_start(masm as *const AssemblerBase).offset(size_before as isize);
                if src.base.code() > 7 {
                    // 3-byte VEX (0xC4) + opcode 0x70 + ModR/M + imm8
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"size".as_ptr(),
                            c"6".as_ptr(),
                            &raw const size,
                            &6,
                        );
                        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_19, Message);
                                rt::temp!(t_21, AssertHelper);
                                Message::ctor(t_19.p());
                                let a_20 = t_19.live() as *const Message;
                                AssertHelper::ctor(
                                    t_21.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3068,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_21.live(), a_20);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC4".as_ptr(),
                            code.add(0),
                            &0xC4,
                        );
                        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_22, Message);
                                rt::temp!(t_24, AssertHelper);
                                Message::ctor(t_22.p());
                                let a_23 = t_22.live() as *const Message;
                                AssertHelper::ctor(
                                    t_24.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3069,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_24.live(), a_23);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[3]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(3),
                            &0x70,
                        );
                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_25, Message);
                                rt::temp!(t_27, AssertHelper);
                                Message::ctor(t_25.p());
                                let a_26 = t_25.live() as *const Message;
                                AssertHelper::ctor(
                                    t_27.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3070,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_27.live(), a_26);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[5]".as_ptr(),
                            c"0x55".as_ptr(),
                            code.add(5),
                            &0x55,
                        );
                        let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_28, Message);
                                rt::temp!(t_30, AssertHelper);
                                Message::ctor(t_28.p());
                                let a_29 = t_28.live() as *const Message;
                                AssertHelper::ctor(
                                    t_30.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3071,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_30.live(), a_29);
                            }
                        }
                    }
                } else {
                    // 2-byte VEX (0xC5) + opcode 0x70 + ModR/M + imm8
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_i32_i32(
                            &raw mut gtest_ar,
                            c"size".as_ptr(),
                            c"5".as_ptr(),
                            &raw const size,
                            &5,
                        );
                        let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_31, Message);
                                rt::temp!(t_33, AssertHelper);
                                Message::ctor(t_31.p());
                                let a_32 = t_31.live() as *const Message;
                                AssertHelper::ctor(
                                    t_33.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3074,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_33.live(), a_32);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[0]".as_ptr(),
                            c"0xC5".as_ptr(),
                            code.add(0),
                            &0xC5,
                        );
                        let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_34, Message);
                                rt::temp!(t_36, AssertHelper);
                                Message::ctor(t_34.p());
                                let a_35 = t_34.live() as *const Message;
                                AssertHelper::ctor(
                                    t_36.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3075,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_36.live(), a_35);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[2]".as_ptr(),
                            c"0x70".as_ptr(),
                            code.add(2),
                            &0x70,
                        );
                        let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_37, Message);
                                rt::temp!(t_39, AssertHelper);
                                Message::ctor(t_37.p());
                                let a_38 = t_37.live() as *const Message;
                                AssertHelper::ctor(
                                    t_39.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3076,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_39.live(), a_38);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::Compare_u8_i32(
                            &raw mut gtest_ar,
                            c"code[4]".as_ptr(),
                            c"0x55".as_ptr(),
                            code.add(4),
                            &0x55,
                        );
                        let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                            {
                                rt::temp!(t_40, Message);
                                rt::temp!(t_42, AssertHelper);
                                Message::ctor(t_40.p());
                                let a_41 = t_40.live() as *const Message;
                                AssertHelper::ctor(
                                    t_42.p(),
                                    TestPartResult::kNonFatalFailure,
                                    c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                    3077,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::op_assign(t_42.live(), a_41);
                            }
                        }
                    }
                }
            }
        }
        // Verify functional execution correctness of Pshufd(dst, src, 0)
        {
            let mut buffer = AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer_3 = rt::guard(&raw mut buffer);
            rt::local!(masm, MacroAssembler);
            MacroAssembler::ctor(
                masm,
                isolate,
                StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(false),
                TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
            );
            let _masm_3 = rt::guard(masm);
            // Save callee-saved registers on Windows x64 (xmm6-xmm15 are non-volatile).
            MacroAssembler::AllocateStackSpace(masm, 3 * kSimd128Size);
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_43, Operand);
                    Operand::ctor_Register_i32(v_43, rsp, 0 * kSimd128Size);
                    *v_43
                },
                xmm8,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_44, Operand);
                    Operand::ctor_Register_i32(v_44, rsp, 1 * kSimd128Size);
                    *v_44
                },
                xmm9,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_45, Operand);
                    Operand::ctor_Register_i32(v_45, rsp, 2 * kSimd128Size);
                    *v_45
                },
                xmm10,
            );
            // Test combinations: high-high, high-low, low-high, low-low
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm8, {
                rt::local!(v_46, Operand);
                Operand::ctor_Register_i32(v_46, (*kCArgRegs.p())[0], 0);
                *v_46
            });
            SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, xmm9, xmm8, 0); // src > 7: vpbroadcastd
            SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, xmm0, xmm8, 0); // src > 7: vpbroadcastd
            SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, xmm10, xmm0, 0); // src <= 7: vpshufd
            SharedMacroAssemblerBase::Pshufd_XMMRegister(masm as *mut SharedMacroAssemblerBase, xmm1, xmm0, 0); // src <= 7: vpshufd
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_47, Operand);
                    Operand::ctor_Register_i32(v_47, (*kCArgRegs.p())[1], 0);
                    *v_47
                },
                xmm9,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_48, Operand);
                    Operand::ctor_Register_i32(v_48, (*kCArgRegs.p())[1], 16);
                    *v_48
                },
                xmm0,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_49, Operand);
                    Operand::ctor_Register_i32(v_49, (*kCArgRegs.p())[1], 32);
                    *v_49
                },
                xmm10,
            );
            Assembler::movdqu(
                masm as *mut Assembler,
                {
                    rt::local!(v_50, Operand);
                    Operand::ctor_Register_i32(v_50, (*kCArgRegs.p())[1], 48);
                    *v_50
                },
                xmm1,
            );
            // Restore callee-saved registers.
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm8, {
                rt::local!(v_51, Operand);
                Operand::ctor_Register_i32(v_51, rsp, 0 * kSimd128Size);
                *v_51
            });
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm9, {
                rt::local!(v_52, Operand);
                Operand::ctor_Register_i32(v_52, rsp, 1 * kSimd128Size);
                *v_52
            });
            Assembler::movdqu_XMMRegister_Operand(masm as *mut Assembler, xmm10, {
                rt::local!(v_53, Operand);
                Operand::ctor_Register_i32(v_53, rsp, 2 * kSimd128Size);
                *v_53
            });
            Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(3 * kSimd128Size));
            Assembler::ret_(masm as *mut Assembler, 0);
            TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
            let this_54 = buffer.op_arrow() as *const TestingAssemblerBuffer;
            let mut f = GeneratedCode_void_const_u32_ptr_u32_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_0e27c(
                isolate,
                TestingAssemblerBuffer::start(this_54),
            );
            let mut input: [u32; 4] = [0x12345678, 0x9ABCDEF0, 0x13579BDF, 0x2468ACE0];
            let mut output: [u32; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            GeneratedCode_void_const_u32_ptr_u32_ptr::Call_u32_ptr(
                &raw mut f,
                &raw mut input as *const u32,
                &raw mut output as *mut u32,
            );
            for i in 0..16i32 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u32_u32(
                        &raw mut gtest_ar,
                        c"output[i]".as_ptr(),
                        c"input[0]".as_ptr(),
                        (&raw mut output as *mut u32).offset(i as isize),
                        &raw const input[0],
                    );
                    let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_55, Message);
                            rt::temp!(t_57, AssertHelper);
                            Message::ctor(t_55.p());
                            let a_56 = t_55.live() as *const Message;
                            AssertHelper::ctor(
                                t_57.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                                3122,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_57.live(), a_56);
                        }
                    }
                }
            }
        }
    }
}

pub static MacroAssemblerX64Test_PshufdOptimization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MacroAssemblerX64Test_PshufdOptimization_Test_test_info_() {
    *MacroAssemblerX64Test_PshufdOptimization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_37ad);
        string::ctor_0(t_1.p(), c"MacroAssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PshufdOptimization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                3012,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/macro-assembler-x64-unittest.cc".as_ptr(),
                3012,
            ),
            unique_ptr_37ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MacroAssemblerX64Test_PshufdOptimization_Test>>(
                    TestFactoryImpl::<MacroAssemblerX64Test_PshufdOptimization_Test>::internal_new_24b54(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MacroAssemblerX64Test_PshufdOptimization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
