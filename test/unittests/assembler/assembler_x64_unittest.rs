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
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_primitive::{Integer, Number, String_};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_11d0_311d0, __Cr_unique_ptr_6a49_f6a49, __Cr_unique_ptr_c0e9_3c0e9, make_unique_T_712,
    unique_ptr_03a5, unique_ptr_0426, unique_ptr_0a34, unique_ptr_1139, unique_ptr_13b5, unique_ptr_16a2,
    unique_ptr_1ed1, unique_ptr_20d9, unique_ptr_254f, unique_ptr_28b8, unique_ptr_3aa7, unique_ptr_47bf,
    unique_ptr_4cd0, unique_ptr_5708, unique_ptr_5c3a, unique_ptr_5e3f, unique_ptr_783a, unique_ptr_7eb3,
    unique_ptr_814b, unique_ptr_88e5, unique_ptr_8fa1, unique_ptr_9038, unique_ptr_AssemblerBuffer, unique_ptr_a14e,
    unique_ptr_a2d9, unique_ptr_a883, unique_ptr_a8aa, unique_ptr_aa57, unique_ptr_ab03, unique_ptr_af9f,
    unique_ptr_b319, unique_ptr_b8ca, unique_ptr_bd3d, unique_ptr_c6a6, unique_ptr_ca6c, unique_ptr_cc20,
    unique_ptr_d3ea, unique_ptr_d484, unique_ptr_d54c, unique_ptr_d7ce, unique_ptr_db91, unique_ptr_e3eb,
    unique_ptr_e8f9, unique_ptr_ee83, unique_ptr_ef7c, unique_ptr_f778, unique_ptr_fb04,
};
use crate::lib::string::string;
use crate::opaque::CodeObjectRequiredTag;
use crate::src::api::api::ValidateCallbackInfo_Value;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, ExternalAssemblerBuffer, builtin_call_jump_mode};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{
    AVX, AVX2, AVX_VNNI, AVX_VNNI_INT8, BMI1, BMI2, CpuFeatures, F16C, FMA3, LZCNT, POPCNT, SSE3, SSE4_1, SSE4_2, SSSE3,
};
use crate::src::codegen::label::Label;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Immediate, Operand, Operand256, equal, greater, kRoundToNearest, kRoundUp, less_equal, not_equal,
    not_zero, parity_even, times_1, times_4, times_8, zero,
};
use crate::src::codegen::x64::macro_assembler_x64::MacroAssembler;
use crate::src::codegen::x64::register_x64::{
    Register, r10, r11, r12, r13, r14, r15, r8, r9, rax, rbp, rbx, rcx, rdi, rdx, rsi, rsp, xmm0, xmm1, xmm10, xmm11,
    xmm12, xmm13, xmm14, xmm15, xmm2, xmm3, xmm4, xmm5, xmm6, xmm7, xmm8, xmm9, ymm0, ymm1, ymm10, ymm11, ymm12, ymm13,
    ymm14, ymm15, ymm2, ymm3, ymm4, ymm5, ymm6, ymm7, ymm8, ymm9,
};
use crate::src::common::globals::{kDoubleSize, kSimd128Size};
use crate::src::execution::simulator::{
    GeneratedCode_f32_f32_f32, GeneratedCode_i32_f32_f32, GeneratedCode_i32_f32_f32_f32, GeneratedCode_i32_f64_f64_f64,
    GeneratedCode_i32_isize, GeneratedCode_i32_isize_isize, GeneratedCode_u16_u16_ptr, GeneratedCode_u32_f64,
    GeneratedCode_usize_usize, GeneratedCode_usize_usize_ptr_usize_ptr, internal_GeneratedCode_f6563,
};
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory_CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::utils::allocation::jit_permission;
use crate::src::utils::utils::PrintF;
use crate::test_::common::assembler_tester::{AllocateAssemblerBuffer, TestingAssemblerBuffer};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_f64_f32, CmpEQImpl_isize_usize, CmpEQImpl_u32_u16};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::internal_GetTypeId_TestWithIsolate_417_06a64;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolate, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub const arg1: Register = rdi;

pub const arg2: Register = rsi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ReturnOperation_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ReturnOperation_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64ReturnOperation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ReturnOperation_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ReturnOperation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ReturnOperation_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ReturnOperation_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ReturnOperation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ReturnOperation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ReturnOperation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ReturnOperation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that copies argument 2 and returns it.
        Assembler::movq_Register_Register(masm, rax, arg2);
        Assembler::nop(masm);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, result);
        rt::check!(_cmp, V8_Fatal, c"2 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64ReturnOperation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ReturnOperation_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ReturnOperation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88e5);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ReturnOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_88e5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ReturnOperation_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ReturnOperation_Test>::internal_new_cf24e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ReturnOperation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64StackOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64StackOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64StackOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64StackOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64StackOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64StackOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64StackOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64StackOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64StackOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64StackOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64StackOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that copies argument 2 and returns it.
        // We compile without stack frame pointers, so the gdb debugger shows
        // incorrect stack frames when debugging this function (which has them).
        Assembler::pushq_Register(masm, rbp);
        Assembler::movq_Register_Register(masm, rbp, rsp);
        Assembler::pushq_Register(masm, arg2); // Value at (rbp - 8)
        Assembler::pushq_Register(masm, arg2); // Value at (rbp - 16)
        Assembler::pushq_Register(masm, arg1); // Value at (rbp - 24)
        Assembler::popq_Register(masm, rax);
        Assembler::popq_Register(masm, rax);
        Assembler::popq_Register(masm, rax);
        Assembler::popq_Register(masm, rbp);
        Assembler::nop(masm);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, result);
        rt::check!(_cmp, V8_Fatal, c"2 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64StackOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64StackOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64StackOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_814b);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64StackOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_814b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64StackOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64StackOperations_Test>::internal_new_e30b5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64StackOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ArithmeticOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test),
    pub Setup: unsafe fn(
        *mut AssemblerX64Test_AssemblerX64ArithmeticOperations_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ArithmeticOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ArithmeticOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ArithmeticOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ArithmeticOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that adds arguments returning the sum.
        Assembler::movq_Register_Register(masm, rax, arg2);
        Assembler::addq_Register_Register(masm, rax, arg1);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(5, result);
        rt::check!(_cmp, V8_Fatal, c"5 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ArithmeticOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4cd0);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ArithmeticOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                123,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                123,
            ),
            unique_ptr_4cd0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ArithmeticOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ArithmeticOperations_Test>::internal_new_837bd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ArithmeticOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64CmpbOperation_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64CmpbOperation_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpbOperation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64CmpbOperation_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64CmpbOperation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64CmpbOperation_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64CmpbOperation_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64CmpbOperation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64CmpbOperation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64CmpbOperation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64CmpbOperation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a function that compare argument byte returing 1 if equal else 0.
        // On Windows, it compares rcx with rdx which does not require REX prefix;
        // on Linux, it compares rdi with rsi which requires REX prefix.

        let mut done = Label::new();
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::cmpb_Register_Register(masm, arg1, arg2);
        Assembler::j_Label_ptr(masm, equal, &raw mut done, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let mut result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 0x1002, 0x2002);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, result);
        rt::check!(_cmp, V8_Fatal, c"1 == result");
        result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 0x1002, 0x2003);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64CmpbOperation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64CmpbOperation_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64CmpbOperation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db91);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64CmpbOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_db91::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64CmpbOperation_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64CmpbOperation_Test>::internal_new_261fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64CmpbOperation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ImulOperation_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ImulOperation_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64ImulOperation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ImulOperation_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ImulOperation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ImulOperation_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ImulOperation_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ImulOperation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ImulOperation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ImulOperation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ImulOperation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that multiplies arguments returning the high
        // word.
        Assembler::movq_Register_Register(masm, rax, arg2);
        Assembler::imulq_Register(masm, arg1);
        Assembler::movq_Register_Register(masm, rax, rdx);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let mut result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, result);
        rt::check!(_cmp, V8_Fatal, c"0 == result");
        result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 0x100000000, 0x100000000);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, result);
        rt::check!(_cmp, V8_Fatal, c"1 == result");
        result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(
            &raw mut f,
            0x100000000isize.wrapping_neg(),
            0x100000000,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(-1, result);
        rt::check!(_cmp, V8_Fatal, c"-1 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64ImulOperation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ImulOperation_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ImulOperation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa57);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ImulOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_aa57::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ImulOperation_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ImulOperation_Test>::internal_new_3f06e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ImulOperation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64testbwqOperation_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64testbwqOperation_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64testbwqOperation_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64testbwqOperation_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64testbwqOperation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64testbwqOperation_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64testbwqOperation_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64testbwqOperation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64testbwqOperation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64testbwqOperation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64testbwqOperation_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::pushq_Register(masm, rbx);
        Assembler::pushq_Register(masm, rdi);
        Assembler::pushq_Register(masm, rsi);
        Assembler::pushq_Register(masm, r12);
        Assembler::pushq_Register(masm, r13);
        Assembler::pushq_Register(masm, r14);
        Assembler::pushq_Register(masm, r15);
        // Assemble a simple function that tests testb and testw
        let mut bad = Label::new();
        let mut done = Label::new();
        // Test immediate testb and testw
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(4));
        Assembler::movq_Register_Immediate(masm, rcx, Immediate::new(8));
        Assembler::movq_Register_Immediate(masm, rdx, Immediate::new(16));
        Assembler::movq_Register_Immediate(masm, rsi, Immediate::new(32));
        Assembler::movq_Register_Immediate(masm, rdi, Immediate::new(64));
        Assembler::movq_Register_Immediate(masm, r10, Immediate::new(128));
        Assembler::movq_Register_Immediate(masm, r11, Immediate::new(0));
        Assembler::movq_Register_Immediate(masm, r12, Immediate::new(0));
        Assembler::movq_Register_Immediate(masm, r13, Immediate::new(0));
        Assembler::testb_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, rbx, Immediate::new(4));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, rcx, Immediate::new(8));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, rdx, Immediate::new(16));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, rsi, Immediate::new(32));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, rdi, Immediate::new(64));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Immediate(masm, r10, Immediate::new(128));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rbx, Immediate::new(4));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rcx, Immediate::new(8));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rdx, Immediate::new(16));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rsi, Immediate::new(32));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, rdi, Immediate::new(64));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Immediate(masm, r10, Immediate::new(128));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        // Test reg, reg testb and testw
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(2));
        Assembler::testb_Register_Register(masm, rax, rbx);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(4));
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(4));
        Assembler::testb_Register_Register(masm, rbx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(8));
        Assembler::testb_Register_Register(masm, rcx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(16));
        Assembler::testb_Register_Register(masm, rdx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(32));
        Assembler::testb_Register_Register(masm, rsi, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(64));
        Assembler::testb_Register_Register(masm, rdi, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(128));
        Assembler::testb_Register_Register(masm, r10, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(2));
        Assembler::testw_Register_Register(masm, rax, rbx);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(4));
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(4));
        Assembler::testw_Register_Register(masm, rbx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(8));
        Assembler::testw_Register_Register(masm, rcx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(16));
        Assembler::testw_Register_Register(masm, rdx, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(32));
        Assembler::testw_Register_Register(masm, rsi, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(64));
        Assembler::testw_Register_Register(masm, rdi, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(128));
        Assembler::testw_Register_Register(masm, r10, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        // Test diffrrent extended register coding combinations.
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(5));
        Assembler::movq_Register_Immediate(masm, r11, Immediate::new(5));
        Assembler::testb_Register_Register(masm, r11, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Register(masm, rax, r11);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Register(masm, r11, rax);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Register(masm, rax, r11);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::movq_Register_Immediate(masm, r11, Immediate::new(3));
        Assembler::movq_Register_Immediate(masm, r12, Immediate::new(3));
        Assembler::movq_Register_Immediate(masm, rdi, Immediate::new(3));
        Assembler::testb_Register_Register(masm, r12, rdi);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Register(masm, rdi, r12);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Register(masm, r12, r11);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testb_Register_Register(masm, r11, r12);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Register(masm, r12, r11);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        Assembler::testw_Register_Register(masm, r11, r12);
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        // Test sign-extended imediate tests
        Assembler::movq_Register_Immediate(masm, r11, Immediate::new(2));
        Assembler::shlq_Register(masm, r11, Immediate::new(32));
        Assembler::testq_Register_Immediate(masm, r11, Immediate::new(-1));
        Assembler::j_Label_ptr(masm, zero, &raw mut bad, Label::kFar);
        // All tests passed
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::jmp_Label_ptr(masm, &raw mut done, Label::kFar);
        Assembler::bind(masm, &raw mut bad);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::popq_Register(masm, r15);
        Assembler::popq_Register(masm, r14);
        Assembler::popq_Register(masm, r13);
        Assembler::popq_Register(masm, r12);
        Assembler::popq_Register(masm, rsi);
        Assembler::popq_Register(masm, rdi);
        Assembler::popq_Register(masm, rbx);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 0, 0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, result);
        rt::check!(_cmp, V8_Fatal, c"1 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64testbwqOperation_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64testbwqOperation_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64testbwqOperation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_11d0_311d0);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64testbwqOperation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                192,
            ),
            __Cr_unique_ptr_11d0_311d0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64testbwqOperation_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64testbwqOperation_Test>::internal_new_4a200(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64testbwqOperation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64XchglOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64XchglOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64XchglOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64XchglOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64XchglOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64XchglOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64XchglOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64XchglOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64XchglOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64XchglOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64XchglOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_Register_Operand(masm, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, arg1, 0);
            *v_1
        });
        Assembler::movq_Register_Operand(masm, r11, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, arg2, 0);
            *v_2
        });
        Assembler::xchgl_Register_Register(masm, rax, r11);
        Assembler::movq_Operand_Register(
            masm,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, arg1, 0);
                *v_3
            },
            rax,
        );
        Assembler::movq_Operand_Register(
            masm,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, arg2, 0);
                *v_4
            },
            r11,
        );
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode_usize_usize_ptr_usize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_48740(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_5 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_5)
            },
        );
        GeneratedCode_usize_usize_ptr_usize_ptr::Call_usize_ptr(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = CmpEQImpl_i32_usize(0x0000_0000_4000_0000, left);
        rt::check!(_cmp, V8_Fatal, c"0x0000'0000'4000'0000 == left");
        let _cmp = CmpEQImpl_i32_usize(0x0000_0000_2000_0000, right);
        rt::check!(_cmp, V8_Fatal, c"0x0000'0000'2000'0000 == right");
    }
}

pub static AssemblerX64Test_AssemblerX64XchglOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64XchglOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64XchglOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ed1);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64XchglOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_1ed1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64XchglOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64XchglOperations_Test>::internal_new_f41c5(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64XchglOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64OrlOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64OrlOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64OrlOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64OrlOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64OrlOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64OrlOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64OrlOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64OrlOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64OrlOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64OrlOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64OrlOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_Register_Operand(masm, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, arg2, 0);
            *v_1
        });
        Assembler::orl_Operand_Register(
            masm,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, arg1, 0);
                *v_2
            },
            rax,
        );
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode_usize_usize_ptr_usize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_48740(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        GeneratedCode_usize_usize_ptr_usize_ptr::Call_usize_ptr(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = CmpEQImpl_isize_usize(0x1000_0000_6000_0000, left);
        rt::check!(_cmp, V8_Fatal, c"0x1000'0000'6000'0000 == left");
    }
}

pub static AssemblerX64Test_AssemblerX64OrlOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64OrlOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64OrlOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_28b8);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64OrlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                380,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                380,
            ),
            unique_ptr_28b8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64OrlOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64OrlOperations_Test>::internal_new_951e9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64OrlOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64RollOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64RollOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64RollOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64RollOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64RollOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64RollOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64RollOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64RollOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64RollOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64RollOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64RollOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_Register_Register(masm, rax, arg1);
        Assembler::roll_Register(masm, rax, Immediate::new(1));
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let src: usize = 0x1000_0000_C000_0000;
        let mut f = GeneratedCode_usize_usize::internal_FromBuffer_Isolate_ptr_u8_ptr_1f94f(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_usize_usize::internal_Call_usize_5756e(&raw mut f, src);
        let _cmp = CmpEQImpl_usize(0x0000_0000_8000_0001, result);
        rt::check!(_cmp, V8_Fatal, c"0x0000'0000'8000'0001 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64RollOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64RollOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64RollOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab03);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64RollOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                400,
            ),
            unique_ptr_ab03::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64RollOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64RollOperations_Test>::internal_new_9f8ee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64RollOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SublOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SublOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64SublOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64SublOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64SublOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64SublOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64SublOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64SublOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64SublOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64SublOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64SublOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_Register_Operand(masm, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, arg2, 0);
            *v_1
        });
        Assembler::subl_Operand_Register(
            masm,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, arg1, 0);
                *v_2
            },
            rax,
        );
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_4000_0000;
        let mut f = GeneratedCode_usize_usize_ptr_usize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_48740(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        GeneratedCode_usize_usize_ptr_usize_ptr::Call_usize_ptr(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = CmpEQImpl_isize_usize(0x1000_0000_E000_0000, left);
        rt::check!(_cmp, V8_Fatal, c"0x1000'0000'E000'0000 == left");
    }
}

pub static AssemblerX64Test_AssemblerX64SublOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64SublOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64SublOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a8aa);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64SublOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                418,
            ),
            unique_ptr_a8aa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64SublOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64SublOperations_Test>::internal_new_5ff5e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64SublOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64TestlOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64TestlOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64TestlOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64TestlOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64TestlOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64TestlOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64TestlOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64TestlOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64TestlOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64TestlOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64TestlOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::movq_Register_Operand(masm, r11, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, arg2, 0);
            *v_1
        });
        Assembler::testl_Operand_Register(
            masm,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, arg1, 0);
                *v_2
            },
            r11,
        );
        Assembler::j_Label_ptr(masm, zero, &raw mut done, Label::kNear);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_0000_0000;
        let mut f = GeneratedCode_usize_usize_ptr_usize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_48740(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        let result = GeneratedCode_usize_usize_ptr_usize_ptr::Call_usize_ptr(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = CmpEQImpl_usize(1, result);
        rt::check!(_cmp, V8_Fatal, c"1u == result");
    }
}

pub static AssemblerX64Test_AssemblerX64TestlOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64TestlOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64TestlOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3ea);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64TestlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                438,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                438,
            ),
            unique_ptr_d3ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64TestlOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64TestlOperations_Test>::internal_new_2ed9b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64TestlOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64TestwOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64TestwOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64TestwOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64TestwOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64TestwOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64TestwOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64TestwOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64TestwOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64TestwOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64TestwOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64TestwOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Set rax with the ZF flag of the testl instruction.
        let mut done = Label::new();
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::testw_Immediate(
            masm,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, arg1, 0);
                *v_1
            },
            Immediate::new(0xF0F0),
        );
        Assembler::j_Label_ptr(masm, not_zero, &raw mut done, Label::kNear);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::bind(masm, &raw mut done);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut operand: u16 = 0x8000;
        let mut f = GeneratedCode_u16_u16_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_2f361(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_2)
            },
        );
        let result = GeneratedCode_u16_u16_ptr::Call_u16_ptr(&raw mut f, &raw mut operand);
        let _cmp = CmpEQImpl_u32_u16(1, result);
        rt::check!(_cmp, V8_Fatal, c"1u == result");
    }
}

pub static AssemblerX64Test_AssemblerX64TestwOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64TestwOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64TestwOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3aa7);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64TestwOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                463,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                463,
            ),
            unique_ptr_3aa7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64TestwOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64TestwOperations_Test>::internal_new_8efd3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64TestwOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64XorlOperations_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64XorlOperations_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64XorlOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64XorlOperations_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64XorlOperations_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64XorlOperations_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64XorlOperations_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64XorlOperations_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64XorlOperations_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64XorlOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64XorlOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_Register_Operand(masm, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, arg2, 0);
            *v_1
        });
        Assembler::xorl_Operand_Register(
            masm,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, arg1, 0);
                *v_2
            },
            rax,
        );
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut left: usize = 0x1000_0000_2000_0000;
        let mut right: usize = 0x3000_0000_6000_0000;
        let mut f = GeneratedCode_usize_usize_ptr_usize_ptr::internal_FromBuffer_Isolate_ptr_u8_ptr_48740(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_3 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_3)
            },
        );
        GeneratedCode_usize_usize_ptr_usize_ptr::Call_usize_ptr(&raw mut f, &raw mut left, &raw mut right);
        let _cmp = CmpEQImpl_isize_usize(0x1000_0000_4000_0000, left);
        rt::check!(_cmp, V8_Fatal, c"0x1000'0000'4000'0000 == left");
    }
}

pub static AssemblerX64Test_AssemblerX64XorlOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64XorlOperations_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64XorlOperations_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1139);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64XorlOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                488,
            ),
            unique_ptr_1139::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64XorlOperations_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64XorlOperations_Test>::internal_new_ae39f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64XorlOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64MemoryOperands_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64MemoryOperands_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64MemoryOperands_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64MemoryOperands_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64MemoryOperands_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64MemoryOperands_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64MemoryOperands_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64MemoryOperands_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64MemoryOperands_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64MemoryOperands_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64MemoryOperands_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that copies argument 2 and returns it.
        Assembler::pushq_Register(masm, rbp);
        Assembler::movq_Register_Register(masm, rbp, rsp);
        Assembler::pushq_Register(masm, arg2); // Value at (rbp - 8)
        Assembler::pushq_Register(masm, arg2); // Value at (rbp - 16)
        Assembler::pushq_Register(masm, arg1); // Value at (rbp - 24)
        let kStackElementSize: i32 = 8;
        Assembler::movq_Register_Operand(masm, rax, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rbp, (-3i32).wrapping_mul(kStackElementSize));
            *v_1
        });
        Assembler::popq_Register(masm, arg2);
        Assembler::popq_Register(masm, arg2);
        Assembler::popq_Register(masm, arg2);
        Assembler::popq_Register(masm, rbp);
        Assembler::nop(masm);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_2 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_2)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, result);
        rt::check!(_cmp, V8_Fatal, c"3 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64MemoryOperands_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64MemoryOperands_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64MemoryOperands_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a2d9);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64MemoryOperands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                508,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                508,
            ),
            unique_ptr_a2d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64MemoryOperands_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64MemoryOperands_Test>::internal_new_26ad7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64MemoryOperands_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ControlFlow_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ControlFlow_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64ControlFlow_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ControlFlow_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ControlFlow_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ControlFlow_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ControlFlow_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ControlFlow_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ControlFlow_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ControlFlow_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ControlFlow_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble a simple function that copies argument 1 and returns it.
        Assembler::pushq_Register(masm, rbp);
        Assembler::movq_Register_Register(masm, rbp, rsp);
        Assembler::movq_Register_Register(masm, rax, arg1);
        let mut target = Label::new();
        Assembler::jmp_Label_ptr(masm, &raw mut target, Label::kFar);
        Assembler::movq_Register_Register(masm, rax, arg2);
        Assembler::bind(masm, &raw mut target);
        Assembler::popq_Register(masm, rbp);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        // Call the function from C++.
        let mut f = GeneratedCode_i32_isize_isize::internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_i32_isize_isize::internal_Call_isize_isize_f4acb(&raw mut f, 3, 2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(3, result);
        rt::check!(_cmp, V8_Fatal, c"3 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64ControlFlow_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ControlFlow_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ControlFlow_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_13b5);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ControlFlow".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                538,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                538,
            ),
            unique_ptr_13b5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ControlFlow_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ControlFlow_Test>::internal_new_95258(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ControlFlow_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LoopImmediates_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LoopImmediates_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64LoopImmediates_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64LoopImmediates_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64LoopImmediates_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64LoopImmediates_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64LoopImmediates_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64LoopImmediates_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64LoopImmediates_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64LoopImmediates_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64LoopImmediates_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // Assemble two loops using rax as counter, and verify the ending counts.
        let mut Fail = Label::new();
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(-3));
        let mut Loop1_test = Label::new();
        let mut Loop1_body = Label::new();
        Assembler::jmp_Label_ptr(masm, &raw mut Loop1_test, Label::kFar);
        Assembler::bind(masm, &raw mut Loop1_body);
        Assembler::addq_Register_Immediate(masm, rax, Immediate::new(7));
        Assembler::bind(masm, &raw mut Loop1_test);
        Assembler::cmpq_Register_Immediate(masm, rax, Immediate::new(20));
        Assembler::j_Label_ptr(masm, less_equal, &raw mut Loop1_body, Label::kFar);
        // Did the loop terminate with the expected value?
        Assembler::cmpq_Register_Immediate(masm, rax, Immediate::new(25));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut Fail, Label::kFar);
        let mut Loop2_test = Label::new();
        let mut Loop2_body = Label::new();
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0x11FEED00));
        Assembler::jmp_Label_ptr(masm, &raw mut Loop2_test, Label::kFar);
        Assembler::bind(masm, &raw mut Loop2_body);
        Assembler::addq_Register_Immediate(masm, rax, Immediate::new(0x1100i32.wrapping_neg()));
        Assembler::bind(masm, &raw mut Loop2_test);
        Assembler::cmpq_Register_Immediate(masm, rax, Immediate::new(0x11FE8000));
        Assembler::j_Label_ptr(masm, greater, &raw mut Loop2_body, Label::kFar);
        // Did the loop terminate with the expected value?
        Assembler::cmpq_Register_Immediate(masm, rax, Immediate::new(0x11FE7600));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut Fail, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::ret_(masm, 0);
        Assembler::bind(masm, &raw mut Fail);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, result);
        rt::check!(_cmp, V8_Fatal, c"1 == result");
    }
}

pub static AssemblerX64Test_AssemblerX64LoopImmediates_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64LoopImmediates_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64LoopImmediates_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_03a5);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64LoopImmediates".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                563,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                563,
            ),
            unique_ptr_03a5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64LoopImmediates_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64LoopImmediates_Test>::internal_new_f63a0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64LoopImmediates_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_OperandRegisterDependency_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_OperandRegisterDependency_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_OperandRegisterDependency_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_OperandRegisterDependency_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_OperandRegisterDependency_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_OperandRegisterDependency_Test_vtable {
        destroy: AssemblerX64Test_OperandRegisterDependency_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_OperandRegisterDependency_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_OperandRegisterDependency_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_OperandRegisterDependency_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_OperandRegisterDependency_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut offsets: [i32; 4] = [0, 1, 0xFED, 0xBEEFCAD];
        for i in 0..4i32 {
            let offset = *(&raw mut offsets as *mut i32).offset(i as isize);
            rt::check!(
                !{
                    rt::local!(t_1, Operand);
                    Operand::ctor_Register_i32(t_1, rax, offset);
                    !Operand::AddressUsesRegister(t_1, rax)
                },
                V8_Fatal,
                c"Operand(rax, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_2, Operand);
                    Operand::ctor_Register_i32(t_2, rax, offset);
                    Operand::AddressUsesRegister(t_2, r8)
                },
                V8_Fatal,
                c"!Operand(rax, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t_3, Operand);
                    Operand::ctor_Register_i32(t_3, rax, offset);
                    Operand::AddressUsesRegister(t_3, rcx)
                },
                V8_Fatal,
                c"!Operand(rax, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t_4, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_4, rax, rax, times_1, offset);
                    !Operand::AddressUsesRegister(t_4, rax)
                },
                V8_Fatal,
                c"Operand(rax, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_5, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_5, rax, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_5, r8)
                },
                V8_Fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t_6, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_6, rax, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_6, rcx)
                },
                V8_Fatal,
                c"!Operand(rax, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t_7, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_7, rax, rcx, times_1, offset);
                    !Operand::AddressUsesRegister(t_7, rax)
                },
                V8_Fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_8, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_8, rax, rcx, times_1, offset);
                    !Operand::AddressUsesRegister(t_8, rcx)
                },
                V8_Fatal,
                c"Operand(rax, rcx, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t_9, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_9, rax, rcx, times_1, offset);
                    Operand::AddressUsesRegister(t_9, r8)
                },
                V8_Fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t_10, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_10, rax, rcx, times_1, offset);
                    Operand::AddressUsesRegister(t_10, r9)
                },
                V8_Fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(r9)"
            );
            rt::check!(
                !{
                    rt::local!(t_11, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_11, rax, rcx, times_1, offset);
                    Operand::AddressUsesRegister(t_11, rdx)
                },
                V8_Fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rdx)"
            );
            rt::check!(
                !{
                    rt::local!(t_12, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_12, rax, rcx, times_1, offset);
                    Operand::AddressUsesRegister(t_12, rsp)
                },
                V8_Fatal,
                c"!Operand(rax, rcx, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t_13, Operand);
                    Operand::ctor_Register_i32(t_13, rsp, offset);
                    !Operand::AddressUsesRegister(t_13, rsp)
                },
                V8_Fatal,
                c"Operand(rsp, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t_14, Operand);
                    Operand::ctor_Register_i32(t_14, rsp, offset);
                    Operand::AddressUsesRegister(t_14, rax)
                },
                V8_Fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_15, Operand);
                    Operand::ctor_Register_i32(t_15, rsp, offset);
                    Operand::AddressUsesRegister(t_15, r15)
                },
                V8_Fatal,
                c"!Operand(rsp, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t_16, Operand);
                    Operand::ctor_Register_i32(t_16, rbp, offset);
                    !Operand::AddressUsesRegister(t_16, rbp)
                },
                V8_Fatal,
                c"Operand(rbp, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t_17, Operand);
                    Operand::ctor_Register_i32(t_17, rbp, offset);
                    Operand::AddressUsesRegister(t_17, rax)
                },
                V8_Fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_18, Operand);
                    Operand::ctor_Register_i32(t_18, rbp, offset);
                    Operand::AddressUsesRegister(t_18, r13)
                },
                V8_Fatal,
                c"!Operand(rbp, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t_19, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_19, rbp, rax, times_1, offset);
                    !Operand::AddressUsesRegister(t_19, rbp)
                },
                V8_Fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t_20, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_20, rbp, rax, times_1, offset);
                    !Operand::AddressUsesRegister(t_20, rax)
                },
                V8_Fatal,
                c"Operand(rbp, rax, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_21, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_21, rbp, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_21, rcx)
                },
                V8_Fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rcx)"
            );
            rt::check!(
                !{
                    rt::local!(t_22, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_22, rbp, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_22, r13)
                },
                V8_Fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r13)"
            );
            rt::check!(
                !{
                    rt::local!(t_23, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_23, rbp, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_23, r8)
                },
                V8_Fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(r8)"
            );
            rt::check!(
                !{
                    rt::local!(t_24, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_24, rbp, rax, times_1, offset);
                    Operand::AddressUsesRegister(t_24, rsp)
                },
                V8_Fatal,
                c"!Operand(rbp, rax, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t_25, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_25, rsp, rbp, times_1, offset);
                    !Operand::AddressUsesRegister(t_25, rsp)
                },
                V8_Fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rsp)"
            );
            rt::check!(
                !{
                    rt::local!(t_26, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_26, rsp, rbp, times_1, offset);
                    !Operand::AddressUsesRegister(t_26, rbp)
                },
                V8_Fatal,
                c"Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rbp)"
            );
            rt::check!(
                !{
                    rt::local!(t_27, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_27, rsp, rbp, times_1, offset);
                    Operand::AddressUsesRegister(t_27, rax)
                },
                V8_Fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(rax)"
            );
            rt::check!(
                !{
                    rt::local!(t_28, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_28, rsp, rbp, times_1, offset);
                    Operand::AddressUsesRegister(t_28, r15)
                },
                V8_Fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r15)"
            );
            rt::check!(
                !{
                    rt::local!(t_29, Operand);
                    Operand::ctor_Register_Register_ScaleFactor_i32(t_29, rsp, rbp, times_1, offset);
                    Operand::AddressUsesRegister(t_29, r13)
                },
                V8_Fatal,
                c"!Operand(rsp, rbp, times_1, offset).AddressUsesRegister(r13)"
            );
        }
    }
}

pub static AssemblerX64Test_OperandRegisterDependency_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_OperandRegisterDependency_Test_test_info_() {
    *AssemblerX64Test_OperandRegisterDependency_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b319);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OperandRegisterDependency".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                610,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                610,
            ),
            unique_ptr_b319::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_OperandRegisterDependency_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_OperandRegisterDependency_Test>::internal_new_9f7a9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_OperandRegisterDependency_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LabelChaining_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LabelChaining_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64LabelChaining_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64LabelChaining_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64LabelChaining_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64LabelChaining_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64LabelChaining_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64LabelChaining_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64LabelChaining_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64LabelChaining_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64LabelChaining_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test chaining of label usages within instructions (issue 1644).

        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _masm = rt::guard(masm);
        let mut target = Label::new();
        Assembler::j_Label_ptr(masm, equal, &raw mut target, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut target, Label::kFar);
        Assembler::bind(masm, &raw mut target);
        Assembler::nop(masm);
    }
}

pub static AssemblerX64Test_AssemblerX64LabelChaining_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64LabelChaining_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64LabelChaining_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47bf);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64LabelChaining".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                652,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                652,
            ),
            unique_ptr_47bf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64LabelChaining_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64LabelChaining_Test>::internal_new_26204(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64LabelChaining_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerMultiByteNop_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerMultiByteNop_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerMultiByteNop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerMultiByteNop_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerMultiByteNop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerMultiByteNop_Test_vtable {
        destroy: AssemblerX64Test_AssemblerMultiByteNop_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerMultiByteNop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerMultiByteNop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerMultiByteNop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerMultiByteNop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, [u8; 1024]);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        Assembler::pushq_Register(masm, rbx);
        Assembler::pushq_Register(masm, rcx);
        Assembler::pushq_Register(masm, rdx);
        Assembler::pushq_Register(masm, rdi);
        Assembler::pushq_Register(masm, rsi);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::movq_Register_Immediate(masm, rbx, Immediate::new(2));
        Assembler::movq_Register_Immediate(masm, rcx, Immediate::new(3));
        Assembler::movq_Register_Immediate(masm, rdx, Immediate::new(4));
        Assembler::movq_Register_Immediate(masm, rdi, Immediate::new(5));
        Assembler::movq_Register_Immediate(masm, rsi, Immediate::new(6));
        for i in 0..16i32 {
            let before = AssemblerBase::pc_offset(masm as *const AssemblerBase);
            Assembler::Nop(masm, i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                AssemblerBase::pc_offset(masm as *const AssemblerBase).wrapping_sub(before),
                i,
            );
            rt::check!(_cmp, V8_Fatal, c"masm.pc_offset() - before == i");
        }
        let mut fail = Label::new();
        Assembler::cmpq_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::cmpq_Register_Immediate(masm, rbx, Immediate::new(2));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::cmpq_Register_Immediate(masm, rcx, Immediate::new(3));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::cmpq_Register_Immediate(masm, rdx, Immediate::new(4));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::cmpq_Register_Immediate(masm, rdi, Immediate::new(5));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::cmpq_Register_Immediate(masm, rsi, Immediate::new(6));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut fail, Label::kFar);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(42));
        Assembler::popq_Register(masm, rsi);
        Assembler::popq_Register(masm, rdi);
        Assembler::popq_Register(masm, rdx);
        Assembler::popq_Register(masm, rcx);
        Assembler::popq_Register(masm, rbx);
        Assembler::ret_(masm, 0);
        Assembler::bind(masm, &raw mut fail);
        Assembler::movq_Register_Immediate(masm, rax, Immediate::new(13));
        Assembler::popq_Register(masm, rsi);
        Assembler::popq_Register(masm, rdi);
        Assembler::popq_Register(masm, rdx);
        Assembler::popq_Register(masm, rcx);
        Assembler::popq_Register(masm, rbx);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
                isolate,
                code.internal_op_deref_const_6bcd5(),
            );
        let res = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(42, res);
        rt::check!(_cmp, V8_Fatal, c"42 == res");
    }
}

pub static AssemblerX64Test_AssemblerMultiByteNop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerMultiByteNop_Test_test_info_() {
    *AssemblerX64Test_AssemblerMultiByteNop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_af9f);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerMultiByteNop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                664,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                664,
            ),
            unique_ptr_af9f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerMultiByteNop_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerMultiByteNop_Test>::internal_new_5d4b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerMultiByteNop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

pub unsafe fn DoSSE2(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::GetCurrentContext(isolate);
    rt::local!(buffer, [u8; 1024]);
    rt::check!(
        Value::IsArray(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0))),
        V8_Fatal,
        c"info[0]->IsArray()"
    );
    let vec = Local::<Array>::v8_Cast_T_416_d5435::<Value>(FunctionCallbackInfo::<Value>::op_index::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info, 0));
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(4, Array::Length(Local::<Array>::op_arrow(&raw const vec)));
    rt::check!(_cmp, V8_Fatal, c"4u == vec->Length()");
    let i_isolate = isolate as *mut crate::src::execution::isolate::Isolate;
    rt::local!(masm, Assembler);
    Assembler::ctor(
        masm,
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
        ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
    );
    let _masm = rt::guard(masm);
    // Remove return address from the stack for fix stack frame alignment.
    Assembler::popq_Register(masm, rcx);
    // Store input vector on the stack.
    let mut i: u32 = 0;
    while i < 4 {
        Assembler::movl_Register_Immediate(
            masm,
            rax,
            Immediate::new(Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Array>::op_arrow(&raw const vec) as *mut Object,
                    context,
                    i,
                ))),
                context,
            ))),
        );
        Assembler::shlq_Register(masm, rax, Immediate::new(0x20));
        i = i.wrapping_add(1);
        Assembler::orq_Register_Immediate(
            masm,
            rax,
            Immediate::new(Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get(
                    Local::<Array>::op_arrow(&raw const vec) as *mut Object,
                    context,
                    i,
                ))),
                context,
            ))),
        );
        Assembler::pushq_Register(masm, rax);
        i = i.wrapping_add(1);
    }
    // Read vector into a xmm register.
    Assembler::xorps_XMMRegister(masm, xmm0, xmm0);
    Assembler::movdqa_XMMRegister_Operand(masm, xmm0, {
        rt::local!(v_1, Operand);
        Operand::ctor_Register_i32(v_1, rsp, 0);
        *v_1
    });
    // Create mask and store it in the return register.
    Assembler::movmskps(masm, rax, xmm0);
    // Remove unused data from the stack.
    Assembler::addq_Register_Immediate(masm, rsp, Immediate::new((4 * size_of::<i32>()) as i32));
    // Restore return address.
    Assembler::pushq_Register(masm, rcx);
    Assembler::ret_(masm, 0);
    let mut desc = CodeDesc::new();
    Assembler::GetCode(masm, i_isolate, &raw mut desc);
    let code: DirectHandle<Code> = {
        rt::local!(t_2, Factory_CodeBuilder);
        Factory_CodeBuilder::ctor(t_2, i_isolate, &raw const desc, code_kind::FOR_TESTING);
        DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_2))
    };
    let mut f =
        internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
            i_isolate,
            code.internal_op_deref_const_6bcd5(),
        );
    let res = internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f);
    ReturnValue::<Value>::Set_T::<Integer>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        Integer::New(isolate, res),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_StackAlignmentForSSE2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_StackAlignmentForSSE2_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_StackAlignmentForSSE2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_StackAlignmentForSSE2_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_StackAlignmentForSSE2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_StackAlignmentForSSE2_Test_vtable {
        destroy: AssemblerX64Test_StackAlignmentForSSE2_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_StackAlignmentForSSE2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_StackAlignmentForSSE2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_StackAlignmentForSSE2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_StackAlignmentForSSE2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, OS::ActivationFrameAlignment() % 16);
        rt::check!(_cmp, V8_Fatal, c"0 == v8::base::OS::ActivationFrameAlignment() % 16");
        let isolate = WithIsolateMixin_TestWithPlatform::v8_isolate(this as *const WithIsolateMixin_TestWithPlatform);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let global_template = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            isolate,
            c"do_sse2".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(DoSSE2),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"function foo(vec) {  return do_sse2(vec);}".as_ptr(),
        );
        let global_object = Context::Global(Local::<Context>::op_arrow(&raw const context));
        let foo = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
            &mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const global_object),
                context,
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"foo".as_ptr(),
                    ),
                ),
            ),
        ));
        let mut vec: [i32; 4] = [-1, 1, 1, 1];
        let v8_vec = Array::New(isolate, 4);
        for i in 0..4u32 {
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set(
                Local::<Array>::op_arrow(&raw const v8_vec) as *mut Object,
                context,
                i,
                Local::<Value>::new_T_373::<Number>(Number::New_i32(
                    isolate,
                    *(&raw mut vec as *mut i32).offset(i as isize),
                )),
            ));
        }
        let mut args: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Array>(v8_vec)];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const foo),
            context,
            Local::<Value>::new_T_373::<Object>(global_object),
            1,
            &raw mut args as *mut Local<Value>,
        ));
        // The mask should be 0b1000.
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            8,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"8 == result->Int32Value(context).FromJust()");
    }
}

pub static AssemblerX64Test_StackAlignmentForSSE2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_StackAlignmentForSSE2_Test_test_info_() {
    *AssemblerX64Test_StackAlignmentForSSE2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7eb3);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"StackAlignmentForSSE2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                783,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                783,
            ),
            unique_ptr_7eb3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_StackAlignmentForSSE2_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_StackAlignmentForSSE2_Test>::internal_new_108d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_StackAlignmentForSSE2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Extractps_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Extractps_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64Extractps_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64Extractps_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64Extractps_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64Extractps_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64Extractps_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64Extractps_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64Extractps_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64Extractps_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64Extractps_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(SSE4_1) {
            return;
        }
        rt::local!(buffer, [u8; 256]);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        Assembler::extractps_Register(masm, rax, xmm0, 1);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f = GeneratedCode_u32_f64::internal_FromCode_Isolate_ptr_Tagged_Code_7aeca(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let value1: usize = 0x1234_5678_8765_4321;
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            0x12345678,
            GeneratedCode_u32_f64::internal_Call_f64_c68d4(&raw mut f, uint64_to_double(value1)),
        );
        rt::check!(_cmp, V8_Fatal, c"0x12345678u == f.Call(base::uint64_to_double(value1))");
        let value2: usize = 0x8765_4321_1234_5678;
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(
            0x87654321,
            GeneratedCode_u32_f64::internal_Call_f64_c68d4(&raw mut f, uint64_to_double(value2)),
        );
        rt::check!(_cmp, V8_Fatal, c"0x87654321u == f.Call(base::uint64_to_double(value2))");
    }
}

pub static AssemblerX64Test_AssemblerX64Extractps_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64Extractps_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64Extractps_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5708);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64Extractps".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                822,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                822,
            ),
            unique_ptr_5708::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64Extractps_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64Extractps_Test>::internal_new_fbe6c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64Extractps_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64SSE_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64SSE_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64SSE_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64SSE_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64SSE_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64SSE_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64SSE_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64SSE_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        Assembler::shufps(masm as *mut Assembler, xmm0, xmm0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, xmm1, xmm1, 0); // brocast second argument
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm2, xmm1);
        Assembler::addps_XMMRegister(masm as *mut Assembler, xmm2, xmm0);
        Assembler::mulps_XMMRegister(masm as *mut Assembler, xmm2, xmm1);
        Assembler::subps_XMMRegister(masm as *mut Assembler, xmm2, xmm0);
        Assembler::divps_XMMRegister(masm as *mut Assembler, xmm2, xmm1);
        Assembler::cvttss2si_XMMRegister(masm as *mut Assembler, rax, xmm2);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f = GeneratedCode_i32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_1302f(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            GeneratedCode_i32_f32_f32::internal_Call_f32_f32_85934(&raw mut f, 1.0f64 as f32, 2.0f64 as f32),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == f.Call(1.0, 2.0)");
    }
}

pub static AssemblerX64Test_AssemblerX64SSE_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64SSE_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64SSE_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20d9);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64SSE".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                852,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                852,
            ),
            unique_ptr_20d9::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64SSE_Test>>(TestFactoryImpl::<
                        AssemblerX64Test_AssemblerX64SSE_Test,
                    >::internal_new_ef09b(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64SSE_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE3_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE3_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64SSE3_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64SSE3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64SSE3_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64SSE3_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64SSE3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64SSE3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64SSE3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64SSE3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(SSE3) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        Assembler::shufps(masm as *mut Assembler, xmm0, xmm0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, xmm1, xmm1, 0); // brocast second argument
        Assembler::haddps_XMMRegister(masm as *mut Assembler, xmm1, xmm0);
        Assembler::cvttss2si_XMMRegister(masm as *mut Assembler, rax, xmm1);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f = GeneratedCode_i32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_1302f(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            4,
            GeneratedCode_i32_f32_f32::internal_Call_f32_f32_85934(&raw mut f, 1.0f64 as f32, 2.0f64 as f32),
        );
        rt::check!(_cmp, V8_Fatal, c"4 == f.Call(1.0, 2.0)");
    }
}

pub static AssemblerX64Test_AssemblerX64SSE3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64SSE3_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64SSE3_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f778);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64SSE3".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    883,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    883,
                ),
                unique_ptr_f778::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64SSE3_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64SSE3_Test>::internal_new_37720(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64SSE3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA_sd_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA_sd_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_sd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64FMA_sd_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64FMA_sd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64FMA_sd_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64FMA_sd_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64FMA_sd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64FMA_sd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64FMA_sd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64FMA_sd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(FMA3) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        // argument in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulsd_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        Assembler::addsd_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        MacroAssembler::AllocateStackSpace(masm, kDoubleSize); // For memory operand
        // vfmadd132sd
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfmadd132sd_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfmadd213sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfmadd231sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            xmm1,
        );
        Assembler::vfmadd132sd(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rsp, 0);
                *v_3
            },
            xmm2,
        );
        Assembler::vfmadd213sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, rsp, 0);
                *v_5
            },
            xmm1,
        );
        Assembler::vfmadd231sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulsd_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        Assembler::subsd_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfmsub132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfmsub132sd_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfmsub213sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfmsub231sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_7, Operand);
                Operand::ctor_Register_i32(v_7, rsp, 0);
                *v_7
            },
            xmm1,
        );
        Assembler::vfmsub132sd(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 0);
            *v_8
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_9, Operand);
                Operand::ctor_Register_i32(v_9, rsp, 0);
                *v_9
            },
            xmm2,
        );
        Assembler::vfmsub213sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_11, Operand);
                Operand::ctor_Register_i32(v_11, rsp, 0);
                *v_11
            },
            xmm1,
        );
        Assembler::vfmsub231sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_12, Operand);
            Operand::ctor_Register_i32(v_12, rsp, 0);
            *v_12
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulsd_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        MacroAssembler::Move_XMMRegister_usize(masm, xmm4, 1 << 63);
        Assembler::xorpd_XMMRegister(masm as *mut Assembler, xmm3, xmm4);
        Assembler::addsd_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfnmadd132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfnmadd132sd_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfnmadd213sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfnmadd231sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_13, Operand);
                Operand::ctor_Register_i32(v_13, rsp, 0);
                *v_13
            },
            xmm1,
        );
        Assembler::vfnmadd132sd(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_14, Operand);
            Operand::ctor_Register_i32(v_14, rsp, 0);
            *v_14
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, rsp, 0);
                *v_15
            },
            xmm2,
        );
        Assembler::vfnmadd213sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_16, Operand);
            Operand::ctor_Register_i32(v_16, rsp, 0);
            *v_16
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_17, Operand);
                Operand::ctor_Register_i32(v_17, rsp, 0);
                *v_17
            },
            xmm1,
        );
        Assembler::vfnmadd231sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_18, Operand);
            Operand::ctor_Register_i32(v_18, rsp, 0);
            *v_18
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulsd_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        MacroAssembler::Move_XMMRegister_usize(masm, xmm4, 1 << 63);
        Assembler::xorpd_XMMRegister(masm as *mut Assembler, xmm3, xmm4);
        Assembler::subsd_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfnmsub132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfnmsub132sd_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfnmsub213sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfnmsub231sd_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub132sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_19, Operand);
                Operand::ctor_Register_i32(v_19, rsp, 0);
                *v_19
            },
            xmm1,
        );
        Assembler::vfnmsub132sd(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_20, Operand);
            Operand::ctor_Register_i32(v_20, rsp, 0);
            *v_20
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub213sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_21, Operand);
                Operand::ctor_Register_i32(v_21, rsp, 0);
                *v_21
            },
            xmm2,
        );
        Assembler::vfnmsub213sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_22, Operand);
            Operand::ctor_Register_i32(v_22, rsp, 0);
            *v_22
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub231sd
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movsd(
            masm as *mut Assembler,
            {
                rt::local!(v_23, Operand);
                Operand::ctor_Register_i32(v_23, rsp, 0);
                *v_23
            },
            xmm1,
        );
        Assembler::vfnmsub231sd(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_24, Operand);
            Operand::ctor_Register_i32(v_24, rsp, 0);
            *v_24
        });
        Assembler::ucomisd_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kDoubleSize));
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_25, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_25, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_25))
        };
        let mut f = GeneratedCode_i32_f64_f64_f64::internal_FromCode_Isolate_ptr_Tagged_Code_8aba7(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            GeneratedCode_i32_f64_f64_f64::Call_f64(
                &raw mut f,
                0.000092662107262076,
                -2.460774966188315,
                -1.0958787393627414,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call(0.000092662107262076, -2.460774966188315, -1.0958787393627414)");
    }
}

pub static AssemblerX64Test_AssemblerX64FMA_sd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64FMA_sd_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64FMA_sd_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ca6c);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64FMA_sd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    914,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    914,
                ),
                unique_ptr_ca6c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64FMA_sd_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64FMA_sd_Test>::internal_new_a5eae(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64FMA_sd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA_ss_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA_ss_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA_ss_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64FMA_ss_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64FMA_ss_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64FMA_ss_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64FMA_ss_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64FMA_ss_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64FMA_ss_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64FMA_ss_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64FMA_ss_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(FMA3) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        // xmm0 * xmm1 + xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulss_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        Assembler::addss_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        MacroAssembler::AllocateStackSpace(masm, kDoubleSize); // For memory operand
        // vfmadd132ss
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfmadd132ss_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfmadd213ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfmadd231ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            xmm1,
        );
        Assembler::vfmadd132ss(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rsp, 0);
                *v_3
            },
            xmm2,
        );
        Assembler::vfmadd213ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, rsp, 0);
                *v_5
            },
            xmm1,
        );
        Assembler::vfmadd231ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // xmm0 * xmm1 - xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulss_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        Assembler::subss_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfmsub132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfmsub132ss_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfmsub213ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfmsub231ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_7, Operand);
                Operand::ctor_Register_i32(v_7, rsp, 0);
                *v_7
            },
            xmm1,
        );
        Assembler::vfmsub132ss(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 0);
            *v_8
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_9, Operand);
                Operand::ctor_Register_i32(v_9, rsp, 0);
                *v_9
            },
            xmm2,
        );
        Assembler::vfmsub213ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_11, Operand);
                Operand::ctor_Register_i32(v_11, rsp, 0);
                *v_11
            },
            xmm1,
        );
        Assembler::vfmsub231ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_12, Operand);
            Operand::ctor_Register_i32(v_12, rsp, 0);
            *v_12
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // - xmm0 * xmm1 + xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulss_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        MacroAssembler::Move_XMMRegister_u32(masm, xmm4, 1 << 31);
        Assembler::xorps_XMMRegister(masm as *mut Assembler, xmm3, xmm4);
        Assembler::addss_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfnmadd132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfnmadd132ss_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmadd213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfnmadd213ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfnmadd231ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_13, Operand);
                Operand::ctor_Register_i32(v_13, rsp, 0);
                *v_13
            },
            xmm1,
        );
        Assembler::vfnmadd132ss(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_14, Operand);
            Operand::ctor_Register_i32(v_14, rsp, 0);
            *v_14
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, rsp, 0);
                *v_15
            },
            xmm2,
        );
        Assembler::vfnmadd213ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_16, Operand);
            Operand::ctor_Register_i32(v_16, rsp, 0);
            *v_16
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmadd231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_17, Operand);
                Operand::ctor_Register_i32(v_17, rsp, 0);
                *v_17
            },
            xmm1,
        );
        Assembler::vfnmadd231ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_18, Operand);
            Operand::ctor_Register_i32(v_18, rsp, 0);
            *v_18
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // - xmm0 * xmm1 - xmm2
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm3, xmm0);
        Assembler::mulss_XMMRegister(masm as *mut Assembler, xmm3, xmm1);
        MacroAssembler::Move_XMMRegister_u32(masm, xmm4, 1 << 31);
        Assembler::xorps_XMMRegister(masm as *mut Assembler, xmm3, xmm4);
        Assembler::subss_XMMRegister(masm as *mut Assembler, xmm3, xmm2); // Expected result in xmm3
        // vfnmsub132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::vfnmsub132ss_XMMRegister(masm as *mut Assembler, xmm8, xmm2, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfmsub213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::vfnmsub213ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm2);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::vfnmsub231ss_XMMRegister(masm as *mut Assembler, xmm8, xmm0, xmm1);
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub132ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm0);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_19, Operand);
                Operand::ctor_Register_i32(v_19, rsp, 0);
                *v_19
            },
            xmm1,
        );
        Assembler::vfnmsub132ss(masm as *mut Assembler, xmm8, xmm2, {
            rt::local!(v_20, Operand);
            Operand::ctor_Register_i32(v_20, rsp, 0);
            *v_20
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub213ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm1);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_21, Operand);
                Operand::ctor_Register_i32(v_21, rsp, 0);
                *v_21
            },
            xmm2,
        );
        Assembler::vfnmsub213ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_22, Operand);
            Operand::ctor_Register_i32(v_22, rsp, 0);
            *v_22
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // vfnmsub231ss
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::movaps_XMMRegister(masm as *mut Assembler, xmm8, xmm2);
        Assembler::movss(
            masm as *mut Assembler,
            {
                rt::local!(v_23, Operand);
                Operand::ctor_Register_i32(v_23, rsp, 0);
                *v_23
            },
            xmm1,
        );
        Assembler::vfnmsub231ss(masm as *mut Assembler, xmm8, xmm0, {
            rt::local!(v_24, Operand);
            Operand::ctor_Register_i32(v_24, rsp, 0);
            *v_24
        });
        Assembler::ucomiss_XMMRegister(masm as *mut Assembler, xmm8, xmm3);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kDoubleSize));
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_25, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_25, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_25))
        };
        let mut f = GeneratedCode_i32_f32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_ba543(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            GeneratedCode_i32_f32_f32_f32::Call(&raw mut f, 9.26621069e-05, -2.4607749, -1.09587872),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call(9.26621069e-05f, -2.4607749f, -1.09587872f)");
    }
}

pub static AssemblerX64Test_AssemblerX64FMA_ss_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64FMA_ss_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64FMA_ss_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0426);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64FMA_ss".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1136,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1136,
                ),
                unique_ptr_0426::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64FMA_ss_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64FMA_ss_Test>::internal_new_6ef04(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64FMA_ss_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE_ss_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64SSE_ss_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64SSE_ss_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64SSE_ss_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64SSE_ss_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64SSE_ss_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64SSE_ss_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64SSE_ss_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64SSE_ss_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64SSE_ss_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64SSE_ss_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm0);
        Assembler::maxss_XMMRegister(masm, xmm3, xmm1);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm1);
        Assembler::minss_XMMRegister(masm, xmm3, xmm2);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm2);
        Assembler::subss_XMMRegister(masm, xmm3, xmm1);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm0);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(3));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm0);
        Assembler::addss_XMMRegister(masm, xmm3, xmm1);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(4));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm0);
        Assembler::mulss_XMMRegister(masm, xmm3, xmm1);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(5));
        Assembler::movaps_XMMRegister(masm, xmm3, xmm0);
        Assembler::divss_XMMRegister(masm, xmm3, xmm1);
        Assembler::mulss_XMMRegister(masm, xmm3, xmm2);
        Assembler::mulss_XMMRegister(masm, xmm3, xmm1);
        Assembler::ucomiss_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_1, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_1, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_1))
        };
        let mut f = GeneratedCode_i32_f32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_ba543(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let res = GeneratedCode_i32_f32_f32_f32::Call(&raw mut f, 1.0, 2.0, 3.0);
        PrintF(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(6, res);
        rt::check!(_cmp, V8_Fatal, c"6 == res");
    }
}

pub static AssemblerX64Test_AssemblerX64SSE_ss_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64SSE_ss_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64SSE_ss_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d54c);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64SSE_ss".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1356,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1356,
                ),
                unique_ptr_d54c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64SSE_ss_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64SSE_ss_Test>::internal_new_bf44b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64SSE_ss_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX_ss_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX_ss_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_ss_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64AVX_ss_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64AVX_ss_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64AVX_ss_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64AVX_ss_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64AVX_ss_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64AVX_ss_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64AVX_ss_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64AVX_ss_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::subq_Register_Immediate(masm, rsp, Immediate::new(kDoubleSize * 2)); // For memory operand
        Assembler::movl_Register_Immediate(masm, rdx, Immediate::new(-1024049152)); // -123.125
        Assembler::vmovd_XMMRegister_Register(masm, xmm4, rdx);
        Assembler::vmovss(
            masm,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            xmm4,
        );
        Assembler::vmovss_XMMRegister_Operand(masm, xmm5, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::vmovaps_XMMRegister(masm, xmm6, xmm5);
        Assembler::vmovd_Register_XMMRegister(masm, rcx, xmm6);
        Assembler::cmpl_Register_Register(masm, rcx, rdx);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(9));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::vmaxss_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::vminss_XMMRegister(masm, xmm3, xmm1, xmm2);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::vsubss_XMMRegister(masm, xmm3, xmm2, xmm1);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm0);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(3));
        Assembler::vaddss_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(4));
        Assembler::vmulss_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(5));
        Assembler::vdivss_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vmulss_XMMRegister(masm, xmm3, xmm3, xmm2);
        Assembler::vmulss_XMMRegister(masm, xmm3, xmm3, xmm1);
        Assembler::vucomiss_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::addq_Register_Immediate(masm, rsp, Immediate::new(kDoubleSize * 2));
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f = GeneratedCode_i32_f32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_ba543(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let res = GeneratedCode_i32_f32_f32_f32::Call(&raw mut f, 1.0, 2.0, 3.0);
        PrintF(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(6, res);
        rt::check!(_cmp, V8_Fatal, c"6 == res");
    }
}

pub static AssemblerX64Test_AssemblerX64AVX_ss_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64AVX_ss_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64AVX_ss_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ef7c);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64AVX_ss".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1431,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1431,
                ),
                unique_ptr_ef7c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64AVX_ss_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64AVX_ss_Test>::internal_new_d6bdb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64AVX_ss_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX_sd_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX_sd_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX_sd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64AVX_sd_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64AVX_sd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64AVX_sd_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64AVX_sd_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64AVX_sd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64AVX_sd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64AVX_sd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64AVX_sd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        // arguments in xmm0, xmm1 and xmm2
        Assembler::subq_Register_Immediate(masm, rsp, Immediate::new(kDoubleSize * 2)); // For memory operand
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(0));
        Assembler::vmaxsd_XMMRegister(masm, xmm4, xmm0, xmm1);
        Assembler::vmovsd(
            masm,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, kDoubleSize);
                *v_1
            },
            xmm4,
        );
        Assembler::vmovsd_XMMRegister_Operand(masm, xmm5, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, kDoubleSize);
            *v_2
        });
        Assembler::vmovsd_XMMRegister_XMMRegister_XMMRegister(masm, xmm6, xmm6, xmm5);
        Assembler::vmovapd(masm, xmm3, xmm6);
        // Test vcvtss2sd & vcvtsd2ss
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(9));
        Assembler::movq_usize(masm, rdx, 0x426D1A0000000000);
        Assembler::movq_Operand_Register(
            masm,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rsp, 0);
                *v_3
            },
            rdx,
        );
        Assembler::vcvtsd2ss(masm, xmm6, xmm6, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        });
        Assembler::vcvtss2sd_XMMRegister(masm, xmm7, xmm6, xmm6);
        Assembler::vcvtsd2ss_XMMRegister(masm, xmm8, xmm7, xmm7);
        Assembler::vmovss(
            masm,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_i32(v_5, rsp, 0);
                *v_5
            },
            xmm8,
        );
        Assembler::vcvtss2sd(masm, xmm9, xmm8, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        });
        Assembler::vmovq_Register_XMMRegister(masm, rcx, xmm9);
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vcvttsd2si
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(10));
        Assembler::movl_Register_Immediate(masm, rdx, Immediate::new(123));
        Assembler::vcvtlsi2sd_Register(masm, xmm6, xmm6, rdx);
        Assembler::vcvttsd2si_XMMRegister(masm, rcx, xmm6);
        Assembler::cmpl_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm, rcx, rcx);
        Assembler::vmovsd(
            masm,
            {
                rt::local!(v_7, Operand);
                Operand::ctor_Register_i32(v_7, rsp, 0);
                *v_7
            },
            xmm6,
        );
        Assembler::vcvttsd2si(masm, rcx, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 0);
            *v_8
        });
        Assembler::cmpl_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vcvttsd2siq
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(11));
        Assembler::movq_usize(masm, rdx, 0x426D1A94A2000000); // 1.0e12
        Assembler::vmovq_XMMRegister_Register(masm, xmm6, rdx);
        Assembler::vcvttsd2siq_XMMRegister(masm, rcx, xmm6);
        Assembler::movq_usize(masm, rdx, 1000000000000);
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorq_Register_Register(masm, rcx, rcx);
        Assembler::vmovsd(
            masm,
            {
                rt::local!(v_9, Operand);
                Operand::ctor_Register_i32(v_9, rsp, 0);
                *v_9
            },
            xmm6,
        );
        Assembler::vcvttsd2siq(masm, rcx, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        });
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vmovmskpd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(12));
        Assembler::movq_usize(masm, rdx, 0x426D1A94A2000000); // 1.0e12
        Assembler::vmovq_XMMRegister_Register(masm, xmm6, rdx);
        Assembler::movq_usize(masm, rdx, 0xC26D1A94A2000000); // -1.0e12
        Assembler::vmovq_XMMRegister_Register(masm, xmm7, rdx);
        Assembler::shufps(masm, xmm6, xmm7, 0x44);
        Assembler::vmovmskpd(masm, rdx, xmm6);
        Assembler::cmpl_Register_Immediate(masm, rdx, Immediate::new(2));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vpcmpeqd
        Assembler::movq_usize(masm, rdx, 0x0123456789ABCDEF);
        Assembler::movq_usize(masm, rcx, 0x0123456788888888);
        Assembler::vmovq_XMMRegister_Register(masm, xmm6, rdx);
        Assembler::vmovq_XMMRegister_Register(masm, xmm7, rcx);
        Assembler::vpcmpeqd_XMMRegister(masm, xmm8, xmm6, xmm7);
        Assembler::vmovq_Register_XMMRegister(masm, rdx, xmm8);
        Assembler::movq_usize(masm, rcx, 0xFFFFFFFF00000000);
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(13));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vpsllq, vpsrlq
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(13));
        Assembler::movq_usize(masm, rdx, 0x0123456789ABCDEF);
        Assembler::vmovq_XMMRegister_Register(masm, xmm6, rdx);
        Assembler::vpsrlq(masm, xmm7, xmm6, 4);
        Assembler::vmovq_Register_XMMRegister(masm, rdx, xmm7);
        Assembler::movq_usize(masm, rcx, 0x00123456789ABCDE);
        Assembler::cmpq_Register_Register(masm, rdx, rcx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::vpsllq(masm, xmm7, xmm6, 12);
        Assembler::vmovq_Register_XMMRegister(masm, rdx, xmm7);
        Assembler::movq_usize(masm, rcx, 0x3456789ABCDEF000);
        Assembler::cmpq_Register_Register(masm, rdx, rcx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vandpd, vorpd, vxorpd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(14));
        Assembler::movl_Register_Immediate(masm, rdx, Immediate::new(0x00FF00FF));
        Assembler::movl_Register_Immediate(masm, rcx, Immediate::new(0x0F0F0F0F));
        Assembler::vmovd_XMMRegister_Register(masm, xmm4, rdx);
        Assembler::vmovd_XMMRegister_Register(masm, xmm5, rcx);
        Assembler::vandpd_XMMRegister(masm, xmm6, xmm4, xmm5);
        Assembler::vmovd_Register_XMMRegister(masm, rdx, xmm6);
        Assembler::cmpl_Register_Immediate(masm, rdx, Immediate::new(0x000F000F));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::vorpd_XMMRegister(masm, xmm6, xmm4, xmm5);
        Assembler::vmovd_Register_XMMRegister(masm, rdx, xmm6);
        Assembler::cmpl_Register_Immediate(masm, rdx, Immediate::new(0x0FFF0FFF));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::vxorpd_XMMRegister(masm, xmm6, xmm4, xmm5);
        Assembler::vmovd_Register_XMMRegister(masm, rdx, xmm6);
        Assembler::cmpl_Register_Immediate(masm, rdx, Immediate::new(0x0FF00FF0));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vsqrtsd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(15));
        Assembler::movq_usize(masm, rdx, 0x4004000000000000); // 2.5
        Assembler::vmovq_XMMRegister_Register(masm, xmm4, rdx);
        Assembler::vmulsd_XMMRegister(masm, xmm5, xmm4, xmm4);
        Assembler::vmovsd(
            masm,
            {
                rt::local!(v_11, Operand);
                Operand::ctor_Register_i32(v_11, rsp, 0);
                *v_11
            },
            xmm5,
        );
        Assembler::vsqrtsd_XMMRegister(masm, xmm6, xmm5, xmm5);
        Assembler::vmovq_Register_XMMRegister(masm, rcx, xmm6);
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::vsqrtsd(masm, xmm7, xmm7, {
            rt::local!(v_12, Operand);
            Operand::ctor_Register_i32(v_12, rsp, 0);
            *v_12
        });
        Assembler::vmovq_Register_XMMRegister(masm, rcx, xmm7);
        Assembler::cmpq_Register_Register(masm, rcx, rdx);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vroundsd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(16));
        Assembler::movq_usize(masm, rdx, 0x4002000000000000); // 2.25
        Assembler::vmovq_XMMRegister_Register(masm, xmm4, rdx);
        Assembler::vroundsd_XMMRegister(masm, xmm5, xmm4, xmm4, kRoundUp);
        Assembler::movq_usize(masm, rcx, 0x4008000000000000); // 3.0
        Assembler::vmovq_XMMRegister_Register(masm, xmm6, rcx);
        Assembler::vucomisd_XMMRegister(masm, xmm5, xmm6);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vcvtlsi2sd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(17));
        Assembler::movl_Register_Immediate(masm, rdx, Immediate::new(6));
        Assembler::movq_usize(masm, rcx, 0x4018000000000000); // 6.0
        Assembler::vmovq_XMMRegister_Register(masm, xmm5, rcx);
        Assembler::vcvtlsi2sd_Register(masm, xmm6, xmm6, rdx);
        Assembler::vucomisd_XMMRegister(masm, xmm5, xmm6);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Operand_Register(
            masm,
            {
                rt::local!(v_13, Operand);
                Operand::ctor_Register_i32(v_13, rsp, 0);
                *v_13
            },
            rdx,
        );
        Assembler::vcvtlsi2sd(masm, xmm7, xmm7, {
            rt::local!(v_14, Operand);
            Operand::ctor_Register_i32(v_14, rsp, 0);
            *v_14
        });
        Assembler::vucomisd_XMMRegister(masm, xmm5, xmm6);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vcvtqsi2sd
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(18));
        Assembler::movq_usize(masm, rdx, 0x2000000000000000); // 2 << 0x3C
        Assembler::movq_usize(masm, rcx, 0x43C0000000000000);
        Assembler::vmovq_XMMRegister_Register(masm, xmm5, rcx);
        Assembler::vcvtqsi2sd_Register(masm, xmm6, xmm6, rdx);
        Assembler::vucomisd_XMMRegister(masm, xmm5, xmm6);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        // Test vcvtsd2si
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(19));
        Assembler::movq_usize(masm, rdx, 0x4018000000000000); // 6.0
        Assembler::vmovq_XMMRegister_Register(masm, xmm5, rdx);
        Assembler::vcvtsd2si(masm, rcx, xmm5);
        Assembler::cmpl_Register_Immediate(masm, rcx, Immediate::new(6));
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_usize(masm, rdx, 0x3FF0000000000000); // 1.0
        Assembler::vmovq_XMMRegister_Register(masm, xmm7, rdx);
        Assembler::vmulsd_XMMRegister(masm, xmm1, xmm1, xmm7);
        Assembler::movq_Operand_Register(
            masm,
            {
                rt::local!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, rsp, 0);
                *v_15
            },
            rdx,
        );
        Assembler::vmovq(masm, xmm6, {
            rt::local!(v_16, Operand);
            Operand::ctor_Register_i32(v_16, rsp, 0);
            *v_16
        });
        Assembler::vmulsd_XMMRegister(masm, xmm1, xmm1, xmm6);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(1));
        Assembler::vminsd_XMMRegister(masm, xmm3, xmm1, xmm2);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(2));
        Assembler::vsubsd_XMMRegister(masm, xmm3, xmm2, xmm1);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm0);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(3));
        Assembler::vaddsd_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(4));
        Assembler::vmulsd_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm1);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(5));
        Assembler::vdivsd_XMMRegister(masm, xmm3, xmm0, xmm1);
        Assembler::vmulsd_XMMRegister(masm, xmm3, xmm3, xmm2);
        Assembler::vmulsd_XMMRegister(masm, xmm3, xmm3, xmm1);
        Assembler::vucomisd_XMMRegister(masm, xmm3, xmm2);
        Assembler::j_Label_ptr(masm, parity_even, &raw mut exit, Label::kFar);
        Assembler::j_Label_ptr(masm, not_equal, &raw mut exit, Label::kFar);
        Assembler::movl_Register_Immediate(masm, rax, Immediate::new(6));
        // result in eax
        Assembler::bind(masm, &raw mut exit);
        Assembler::addq_Register_Immediate(masm, rsp, Immediate::new(kDoubleSize * 2));
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_17, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_17, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_17))
        };
        let mut f = GeneratedCode_i32_f64_f64_f64::internal_FromCode_Isolate_ptr_Tagged_Code_8aba7(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let res = GeneratedCode_i32_f64_f64_f64::Call_f64(&raw mut f, 1.0, 2.0, 3.0);
        PrintF(c"f(1,2,3) = %d\n".as_ptr(), rt::va!(res));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(6, res);
        rt::check!(_cmp, V8_Fatal, c"6 == res");
    }
}

pub static AssemblerX64Test_AssemblerX64AVX_sd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64AVX_sd_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64AVX_sd_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_cc20);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64AVX_sd".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1515,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1515,
                ),
                unique_ptr_cc20::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64AVX_sd_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64AVX_sd_Test>::internal_new_b7621(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64AVX_sd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BMI1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BMI1_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64BMI1_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64BMI1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64BMI1_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64BMI1_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64BMI1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64BMI1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64BMI1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64BMI1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(BMI1) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 1024]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 1024]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        Assembler::movq_usize(masm as *mut Assembler, rcx, 0x1122334455667788); // source operand
        Assembler::pushq_Register(masm as *mut Assembler, rcx); // For memory operand
        // andn
        Assembler::movq_usize(masm as *mut Assembler, rdx, 0x1000000020000000);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::andnq_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0122334455667788); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::andnq(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0);
            *v_1
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0122334455667788); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::andnl_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667788); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::andnl(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667788); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // bextr
        Assembler::movq_usize(masm as *mut Assembler, rdx, 0x0000000000002808);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bextrq_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000003344556677); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bextrq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_i32(v_3, rsp, 0);
                *v_3
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000003344556677); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bextrl_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000556677); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bextrl(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_i32(v_4, rsp, 0);
                *v_4
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000556677); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // blsi
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsiq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 8); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsiq(masm as *mut Assembler, r8, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 0);
            *v_5
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 8); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsil_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 8); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsil(masm as *mut Assembler, r8, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 8); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // blsmsk
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsmskq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000F); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsmskq(masm as *mut Assembler, r8, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 0);
            *v_7
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000F); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsmskl_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000F); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsmskl(masm as *mut Assembler, r8, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 0);
            *v_8
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000F); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // blsr
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsrq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1122334455667780); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsrq(masm as *mut Assembler, r8, {
            rt::local!(v_9, Operand);
            Operand::ctor_Register_i32(v_9, rsp, 0);
            *v_9
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1122334455667780); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsrl_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667780); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::blsrl(masm as *mut Assembler, r8, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_i32(v_10, rsp, 0);
            *v_10
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667780); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // tzcnt
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::tzcntq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::tzcntq(masm as *mut Assembler, r8, {
            rt::local!(v_11, Operand);
            Operand::ctor_Register_i32(v_11, rsp, 0);
            *v_11
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::tzcntl_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::tzcntl(masm as *mut Assembler, r8, {
            rt::local!(v_12, Operand);
            Operand::ctor_Register_i32(v_12, rsp, 0);
            *v_12
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq_Register(masm as *mut Assembler, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_13, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_13, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_13))
        };
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
                isolate,
                code.internal_op_deref_const_6bcd5(),
            );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call()");
    }
}

pub static AssemblerX64Test_AssemblerX64BMI1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64BMI1_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64BMI1_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_6a49_f6a49);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64BMI1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1753,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1753,
                ),
                __Cr_unique_ptr_6a49_f6a49::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64BMI1_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64BMI1_Test>::internal_new_cb444(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64BMI1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LZCNT_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64LZCNT_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64LZCNT_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64LZCNT_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64LZCNT_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64LZCNT_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64LZCNT_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64LZCNT_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64LZCNT_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64LZCNT_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64LZCNT_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(LZCNT) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        Assembler::movq_usize(masm as *mut Assembler, rcx, 0x1122334455667788); // source operand
        Assembler::pushq_Register(masm as *mut Assembler, rcx); // For memory operand
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::lzcntq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::lzcntq(masm as *mut Assembler, r8, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0);
            *v_1
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 3); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::lzcntl_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 1); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::lzcntl(masm as *mut Assembler, r8, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 1); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq_Register(masm as *mut Assembler, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
                isolate,
                code.internal_op_deref_const_6bcd5(),
            );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call()");
    }
}

pub static AssemblerX64Test_AssemblerX64LZCNT_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64LZCNT_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64LZCNT_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_783a);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64LZCNT".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1941,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1941,
                ),
                unique_ptr_783a::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64LZCNT_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64LZCNT_Test>::internal_new_b346a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64LZCNT_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64POPCNT_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64POPCNT_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64POPCNT_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64POPCNT_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64POPCNT_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64POPCNT_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64POPCNT_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64POPCNT_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64POPCNT_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64POPCNT_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64POPCNT_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(POPCNT) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        Assembler::movq_usize(masm as *mut Assembler, rcx, 0x1111111111111100); // source operand
        Assembler::pushq_Register(masm as *mut Assembler, rcx); // For memory operand
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::popcntq_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000E); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::popcntq(masm as *mut Assembler, r8, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_i32(v_1, rsp, 0);
            *v_1
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000000E); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::popcntl_Register(masm as *mut Assembler, r8, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 6); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::popcntl(masm as *mut Assembler, r8, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 6); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq_Register(masm as *mut Assembler, rcx);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
                isolate,
                code.internal_op_deref_const_6bcd5(),
            );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call()");
    }
}

pub static AssemblerX64Test_AssemblerX64POPCNT_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64POPCNT_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64POPCNT_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fb04);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64POPCNT".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1999,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    1999,
                ),
                unique_ptr_fb04::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64POPCNT_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64POPCNT_Test>::internal_new_09996(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64POPCNT_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BMI2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BMI2_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64BMI2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64BMI2_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64BMI2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64BMI2_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64BMI2_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64BMI2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64BMI2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64BMI2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64BMI2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(BMI2) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 2048]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 2048]>() as i32),
        );
        let _masm = rt::guard(masm);
        let mut exit = Label::new();
        Assembler::pushq_Register(masm as *mut Assembler, rbx); // save rbx
        Assembler::movq_usize(masm as *mut Assembler, rcx, 0x1122334455667788); // source operand
        Assembler::pushq_Register(masm as *mut Assembler, rcx); // For memory operand
        // bzhi
        Assembler::movq_usize(masm as *mut Assembler, rdx, 9);
        Assembler::movl_Register_Immediate(masm as *mut Assembler, rax, Immediate::new(1)); // Test number
        Assembler::bzhiq_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000000188); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bzhiq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000000188); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bzhil_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000000188); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::bzhil(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_i32(v_2, rsp, 0);
                *v_2
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000000000188); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // mulx
        Assembler::movq_usize(masm as *mut Assembler, rdx, 0x0000000000001000);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::mulxq_Register(masm as *mut Assembler, r8, r9, rcx);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000000000112); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x2334455667788000); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r9, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::mulxq(masm as *mut Assembler, r8, r9, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_i32(v_3, rsp, 0);
            *v_3
        });
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000000000112); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x2334455667788000); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r9, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::mulxl_Register(masm as *mut Assembler, r8, r9, rcx);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000000000556); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000067788000); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r9, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::mulxl(masm as *mut Assembler, r8, r9, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_i32(v_4, rsp, 0);
            *v_4
        });
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000000000556); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::movq_usize(masm as *mut Assembler, rbx, 0x0000000067788000); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r9, rbx);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // pdep
        Assembler::movq_usize(masm as *mut Assembler, rdx, 0xFFFFFFFFFFFFFFF0);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pdepq_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1122334455667400); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pdepq(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_i32(v_5, rsp, 0);
            *v_5
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1122334455667400); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pdepl_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667400); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pdepl(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_i32(v_6, rsp, 0);
            *v_6
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000055667400); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // pext
        Assembler::movq_usize(masm as *mut Assembler, rdx, 0xFFFFFFFFFFFFFFF0);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pextq_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pextq(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_i32(v_7, rsp, 0);
            *v_7
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000003FFFFFE); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pextl_Register(masm as *mut Assembler, r8, rdx, rcx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000FFFE); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::pextl(masm as *mut Assembler, r8, rdx, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_i32(v_8, rsp, 0);
            *v_8
        });
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x000000000000FFFE); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // sarx
        Assembler::movq_usize(masm as *mut Assembler, rdx, 4);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::sarxq_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::sarxq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_9, Operand);
                Operand::ctor_Register_i32(v_9, rsp, 0);
                *v_9
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::sarxl_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000005566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::sarxl(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_10, Operand);
                Operand::ctor_Register_i32(v_10, rsp, 0);
                *v_10
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000005566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // shlx
        Assembler::movq_usize(masm as *mut Assembler, rdx, 4);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shlxq_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1223344556677880); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shlxq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_11, Operand);
                Operand::ctor_Register_i32(v_11, rsp, 0);
                *v_11
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x1223344556677880); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shlxl_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000056677880); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shlxl(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_12, Operand);
                Operand::ctor_Register_i32(v_12, rsp, 0);
                *v_12
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000056677880); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // shrx
        Assembler::movq_usize(masm as *mut Assembler, rdx, 4);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shrxq_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shrxq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_13, Operand);
                Operand::ctor_Register_i32(v_13, rsp, 0);
                *v_13
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shrxl_Register(masm as *mut Assembler, r8, rcx, rdx);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000005566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::shrxl(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_14, Operand);
                Operand::ctor_Register_i32(v_14, rsp, 0);
                *v_14
            },
            rdx,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000005566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        // rorx
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::rorxq_Register(masm as *mut Assembler, r8, rcx, 4);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x8112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::rorxq(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_15, Operand);
                Operand::ctor_Register_i32(v_15, rsp, 0);
                *v_15
            },
            4,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x8112233445566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::rorxl_Register(masm as *mut Assembler, r8, rcx, 4);
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000085566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::incq_Register(masm as *mut Assembler, rax);
        Assembler::rorxl(
            masm as *mut Assembler,
            r8,
            {
                rt::local!(v_16, Operand);
                Operand::ctor_Register_i32(v_16, rsp, 0);
                *v_16
            },
            4,
        );
        Assembler::movq_usize(masm as *mut Assembler, r9, 0x0000000085566778); // expected result
        Assembler::cmpq_Register_Register(masm as *mut Assembler, r8, r9);
        Assembler::j_Label_ptr(masm as *mut Assembler, not_equal, &raw mut exit, Label::kFar);
        Assembler::xorl_Register_Register(masm as *mut Assembler, rax, rax);
        Assembler::bind(masm as *mut Assembler, &raw mut exit);
        Assembler::popq_Register(masm as *mut Assembler, rcx);
        Assembler::popq_Register(masm as *mut Assembler, rbx);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_17, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_17, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_17))
        };
        let mut f =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
                isolate,
                code.internal_op_deref_const_6bcd5(),
            );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_Call_4eda5(&raw mut f),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == f.Call()");
    }
}

pub static AssemblerX64Test_AssemblerX64BMI2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64BMI2_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64BMI2_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_c0e9_3c0e9);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64BMI2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    2057,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    2057,
                ),
                __Cr_unique_ptr_c0e9_3c0e9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64BMI2_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64BMI2_Test>::internal_new_0d662(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64BMI2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64JumpTables1_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64JumpTables1_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64JumpTables1_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64JumpTables1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64JumpTables1_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64JumpTables1_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64JumpTables1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64JumpTables1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64JumpTables1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64JumpTables1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test jump tables with forward jumps.

        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _masm = rt::guard(masm);
        let kNumCases: i32 = 512;
        rt::local!(values, [i32; 512]);
        RandomNumberGenerator::NextBytes(
            crate::src::execution::isolate::Isolate::random_number_generator(isolate),
            values as *mut rt::c_void,
            size_of::<[i32; 512]>(),
        );
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels as *mut Label, rt::len(labels), |e_1| *e_1 = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        Assembler::leaq_Register_Operand(masm as *mut Assembler, arg2, Operand::new(&raw mut table, 0));
        Assembler::jmp(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, arg2, arg1, times_8, 0);
                *v_2
            },
            false,
        );
        Assembler::ud2(masm as *mut Assembler);
        Assembler::bind(masm as *mut Assembler, &raw mut table);
        for i in 0..kNumCases {
            Assembler::dq_Label_ptr(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
        }
        for i in 0..kNumCases {
            Assembler::bind(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
            Assembler::movq_Register_Immediate(
                masm as *mut Assembler,
                rax,
                Immediate::new(*(values as *mut i32).offset(i as isize)),
            );
            Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f = GeneratedCode_i32_isize::internal_FromCode_Isolate_ptr_Tagged_Code_d62c1(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        for i in 0..kNumCases {
            let res = GeneratedCode_i32_isize::internal_Call_isize_70ad3(&raw mut f, i as isize);
            PrintF(c"f(%d) = %d\n".as_ptr(), rt::va!(i, res));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(*(values as *mut i32).offset(i as isize), res);
            rt::check!(_cmp, V8_Fatal, c"values[i] == res");
        }
    }
}

pub static AssemblerX64Test_AssemblerX64JumpTables1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64JumpTables1_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64JumpTables1_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e8f9);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64JumpTables1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2318,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2318,
            ),
            unique_ptr_e8f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64JumpTables1_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64JumpTables1_Test>::internal_new_31c06(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64JumpTables1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64JumpTables2_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64JumpTables2_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64JumpTables2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64JumpTables2_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64JumpTables2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64JumpTables2_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64JumpTables2_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64JumpTables2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64JumpTables2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64JumpTables2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64JumpTables2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test jump tables with backwards jumps.

        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _masm = rt::guard(masm);
        let kNumCases: i32 = 512;
        rt::local!(values, [i32; 512]);
        RandomNumberGenerator::NextBytes(
            crate::src::execution::isolate::Isolate::random_number_generator(isolate),
            values as *mut rt::c_void,
            size_of::<[i32; 512]>(),
        );
        rt::local!(labels, [Label; 512]);
        rt::construct_array(labels as *mut Label, rt::len(labels), |e_1| *e_1 = Label::new());
        let mut done = Label::new();
        let mut table = Label::new();
        Assembler::leaq_Register_Operand(masm as *mut Assembler, arg2, Operand::new(&raw mut table, 0));
        Assembler::jmp(
            masm as *mut Assembler,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, arg2, arg1, times_8, 0);
                *v_2
            },
            false,
        );
        Assembler::ud2(masm as *mut Assembler);
        for i in 0..kNumCases {
            Assembler::bind(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
            Assembler::movq_Register_Immediate(
                masm as *mut Assembler,
                rax,
                Immediate::new(*(values as *mut i32).offset(i as isize)),
            );
            Assembler::jmp_Label_ptr(masm as *mut Assembler, &raw mut done, Label::kFar);
        }
        Assembler::bind(masm as *mut Assembler, &raw mut done);
        Assembler::ret_(masm as *mut Assembler, 0);
        Assembler::bind(masm as *mut Assembler, &raw mut table);
        for i in 0..kNumCases {
            Assembler::dq_Label_ptr(masm as *mut Assembler, (labels as *mut Label).offset(i as isize));
        }
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f = GeneratedCode_i32_isize::internal_FromCode_Isolate_ptr_Tagged_Code_d62c1(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        for i in 0..kNumCases {
            let res = GeneratedCode_i32_isize::internal_Call_isize_70ad3(&raw mut f, i as isize);
            PrintF(c"f(%d) = %d\n".as_ptr(), rt::va!(i, res));
            let _cmp = base_CmpEQImpl_T_T_424_52daf(*(values as *mut i32).offset(i as isize), res);
            rt::check!(_cmp, V8_Fatal, c"values[i] == res");
        }
    }
}

pub static AssemblerX64Test_AssemblerX64JumpTables2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64JumpTables2_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64JumpTables2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d484);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64JumpTables2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2364,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2364,
            ),
            unique_ptr_d484::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64JumpTables2_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64JumpTables2_Test>::internal_new_c1752(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64JumpTables2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64PslldWithXmm15_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64PslldWithXmm15_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64PslldWithXmm15_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64PslldWithXmm15_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64PslldWithXmm15_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64PslldWithXmm15_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::movq_XMMRegister_Register(masm, xmm15, arg1);
        Assembler::pslld(masm, xmm15, 1);
        Assembler::movq_Register_XMMRegister(masm, rax, xmm15);
        Assembler::ret_(masm, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(
            masm,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            &raw mut desc,
        );
        TestingAssemblerBuffer::MakeExecutable(buffer.op_arrow());
        let mut f = GeneratedCode_usize_usize::internal_FromBuffer_Isolate_ptr_u8_ptr_1f94f(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            {
                let this_1 = buffer.op_arrow() as *const TestingAssemblerBuffer;
                TestingAssemblerBuffer::start(this_1)
            },
        );
        let result = GeneratedCode_usize_usize::internal_Call_usize_5756e(&raw mut f, 0x1122334455667788);
        let _cmp = CmpEQImpl_usize_usize(0x22446688AACCEF10, result);
        rt::check!(_cmp, V8_Fatal, c"uint64_t{0x22446688AACCEF10} == result");
    }
}

pub static AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64PslldWithXmm15_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_16a2);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64PslldWithXmm15".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2411,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2411,
            ),
            unique_ptr_16a2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64PslldWithXmm15_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64PslldWithXmm15_Test>::internal_new_272c4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64PslldWithXmm15_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64vmovups_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64vmovups_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64vmovups_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64vmovups_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64vmovups_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64vmovups_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64vmovups_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64vmovups_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64vmovups_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64vmovups_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64vmovups_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        let _scope = rt::scoped(crate::src::handles::handles::HandleScope::new(isolate));
        rt::local!(buffer, [u8; 256]);
        rt::local!(masm, MacroAssembler);
        MacroAssembler::ctor(
            masm,
            isolate,
            StrongAlias::<CodeObjectRequiredTag, bool>::base_new_T_68e01(true),
            ExternalAssemblerBuffer(buffer as *mut rt::c_void, size_of::<[u8; 256]>() as i32),
        );
        let _masm = rt::guard(masm);
        Assembler::shufps(masm as *mut Assembler, xmm0, xmm0, 0); // brocast first argument
        Assembler::shufps(masm as *mut Assembler, xmm1, xmm1, 0); // brocast second argument
        // copy xmm1 to xmm0 through the stack to test the "vmovups reg, mem".
        MacroAssembler::AllocateStackSpace(masm, kSimd128Size);
        Assembler::vmovups(
            masm as *mut Assembler,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_i32(v_1, rsp, 0);
                *v_1
            },
            xmm1,
        );
        Assembler::vmovups_XMMRegister_Operand(masm as *mut Assembler, xmm0, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_i32(v_2, rsp, 0);
            *v_2
        });
        Assembler::addq_Register_Immediate(masm as *mut Assembler, rsp, Immediate::new(kSimd128Size));
        Assembler::ret_(masm as *mut Assembler, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm as *mut Assembler, isolate, &raw mut desc);
        let code: DirectHandle<Code> = {
            rt::local!(t_3, Factory_CodeBuilder);
            Factory_CodeBuilder::ctor(t_3, isolate, &raw const desc, code_kind::FOR_TESTING);
            DirectHandle::<Code>::internal_new_T_674_f08ef(Factory_CodeBuilder::Build(t_3))
        };
        let mut f = GeneratedCode_f32_f32_f32::internal_FromCode_Isolate_ptr_Tagged_Code_a8015(
            isolate,
            code.internal_op_deref_const_6bcd5(),
        );
        let _cmp = CmpEQImpl_f64_f32(
            -1.5,
            GeneratedCode_f32_f32_f32::internal_Call_f32_f32_91499(&raw mut f, 1.5f64 as f32, -1.5f64 as f32),
        );
        rt::check!(_cmp, V8_Fatal, c"-1.5 == f.Call(1.5, -1.5)");
    }
}

pub static AssemblerX64Test_AssemblerX64vmovups_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64vmovups_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64vmovups_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d7ce);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64vmovups".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    2429,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    2429,
                ),
                unique_ptr_d7ce::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64vmovups_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64vmovups_Test>::internal_new_db6a9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64vmovups_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Regmove256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Regmove256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64Regmove256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64Regmove256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64Regmove256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64Regmove256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64Regmove256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64Regmove256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64Regmove256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64Regmove256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64Regmove256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vmovdqa_YMMRegister_YMMRegister(masm, ymm0, ymm1);
        Assembler::vmovdqa_YMMRegister_Operand(masm, ymm4, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rbx, rcx, times_4, 10000);
            *v_1
        });
        Assembler::vmovdqu_YMMRegister_YMMRegister(masm, ymm10, ymm11);
        Assembler::vmovdqu_YMMRegister_Operand(masm, ymm9, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rbx, rcx, times_4, 10000);
            *v_2
        });
        Assembler::vmovdqu_Operand_YMMRegister(
            masm,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rbx, rcx, times_4, 10000);
                *v_3
            },
            ymm0,
        );
        Assembler::vmovaps_YMMRegister(masm, ymm3, ymm1);
        Assembler::vmovups_Operand_YMMRegister(
            masm,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_4, rcx, rdx, times_4, 10000);
                *v_4
            },
            ymm2,
        );
        Assembler::vmovapd_YMMRegister(masm, ymm0, ymm5);
        Assembler::vmovupd_YMMRegister_Operand(masm, ymm6, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_5, r8, r9, times_4, 10000);
            *v_5
        });
        Assembler::vbroadcastss_YMMRegister_Operand(masm, ymm7, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_6, rbx, rcx, times_4, 10000);
            *v_6
        });
        Assembler::vbroadcastsd(masm, ymm6, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rbx, rcx, times_4, 10000);
            *v_7
        });
        Assembler::vmovddup_YMMRegister_YMMRegister(masm, ymm3, ymm2);
        Assembler::vmovddup_YMMRegister_Operand(masm, ymm4, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_8, rbx, rcx, times_4, 10000);
            *v_8
        });
        Assembler::vmovshdup_YMMRegister(masm, ymm1, ymm2);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 100]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64Regmove256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64Regmove256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64Regmove256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c6a6);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64Regmove256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2463,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2463,
            ),
            unique_ptr_c6a6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64Regmove256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64Regmove256bit_Test>::internal_new_f6d54(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64Regmove256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX2Op256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64AVX2Op256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64AVX2Op256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64AVX2Op256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64AVX2Op256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64AVX2Op256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vpshufd_YMMRegister_YMMRegister_u8(masm, ymm1, ymm2, 85);
        Assembler::vpshufd_YMMRegister_Operand_u8(
            masm,
            ymm1,
            {
                rt::local!(v_1, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rbx, rcx, times_4, 10000);
                *v_1
            },
            85,
        );
        Assembler::vpshuflw_YMMRegister_YMMRegister_u8(masm, ymm9, ymm10, 85);
        Assembler::vpshuflw_YMMRegister_Operand_u8(
            masm,
            ymm9,
            {
                rt::local!(v_2, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rbx, rcx, times_4, 10000);
                *v_2
            },
            85,
        );
        Assembler::vpshufhw_YMMRegister_YMMRegister_u8(masm, ymm1, ymm2, 85);
        Assembler::vpshufhw_YMMRegister_Operand_u8(
            masm,
            ymm1,
            {
                rt::local!(v_3, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rbx, rcx, times_4, 10000);
                *v_3
            },
            85,
        );
        Assembler::vpblendw_YMMRegister_YMMRegister_YMMRegister_u8(masm, ymm2, ymm3, ymm4, 23);
        Assembler::vpblendw_YMMRegister_YMMRegister_Operand_u8(
            masm,
            ymm2,
            ymm3,
            {
                rt::local!(v_4, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_4, rbx, rcx, times_4, 10000);
                *v_4
            },
            23,
        );
        Assembler::vpblendvb_YMMRegister(masm, ymm1, ymm2, ymm3, ymm4);
        Assembler::vpalignr_YMMRegister_YMMRegister_YMMRegister_u8(masm, ymm10, ymm11, ymm12, 4);
        Assembler::vpalignr_YMMRegister_YMMRegister_Operand_u8(
            masm,
            ymm10,
            ymm11,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_5, rbx, rcx, times_4, 10000);
                *v_5
            },
            4,
        );
        Assembler::vbroadcastss_YMMRegister_XMMRegister(masm, ymm7, xmm0);
        Assembler::vbroadcastsd_XMMRegister(masm, ymm6, xmm5);
        Assembler::vpbroadcastb_YMMRegister_XMMRegister(masm, ymm2, xmm1);
        Assembler::vpbroadcastb_YMMRegister_Operand(masm, ymm3, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_6, rbx, rcx, times_4, 10000);
            *v_6
        });
        Assembler::vpbroadcastw_YMMRegister_XMMRegister(masm, ymm15, xmm4);
        Assembler::vpbroadcastw_YMMRegister_Operand(masm, ymm5, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rbx, rcx, times_4, 10000);
            *v_7
        });
        Assembler::vpmovsxbw_YMMRegister_XMMRegister(masm, ymm6, xmm5);
        Assembler::vpmovsxwd_YMMRegister_Operand(masm, ymm1, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_8, rbx, rcx, times_4, 10000);
            *v_8
        });
        Assembler::vpmovsxdq_YMMRegister_XMMRegister(masm, ymm14, xmm6);
        Assembler::vpmovzxbw_YMMRegister_Operand(masm, ymm0, {
            rt::local!(v_9, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_9, rbx, rcx, times_4, 10000);
            *v_9
        });
        Assembler::vpmovzxbd_YMMRegister_XMMRegister(masm, ymm14, xmm6);
        Assembler::vpmovzxwd_YMMRegister_Operand(masm, ymm7, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_10, rbx, rcx, times_4, 10000);
            *v_10
        });
        Assembler::vpmovzxdq_YMMRegister_XMMRegister(masm, ymm8, xmm6);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 176]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64AVX2Op256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee83);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64AVX2Op256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2534,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2534,
            ),
            unique_ptr_ee83::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64AVX2Op256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64AVX2Op256bit_Test>::internal_new_9c44a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64AVX2Op256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test),
    pub Setup: unsafe fn(
        *mut AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vandpd_YMMRegister(masm, ymm1, ymm3, ymm5);
        Assembler::vminpd_YMMRegister_YMMRegister_Operand(masm, ymm2, ymm3, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, r8, r9, times_4, 10000);
            *v_1
        });
        Assembler::vsqrtps_YMMRegister_YMMRegister(masm, ymm0, ymm1);
        Assembler::vunpcklps_YMMRegister_YMMRegister_YMMRegister(masm, ymm2, ymm3, ymm14);
        Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(masm, ymm10, ymm11, ymm12);
        Assembler::vroundps_YMMRegister(masm, ymm9, ymm2, kRoundUp);
        Assembler::vroundpd_YMMRegister(masm, ymm9, ymm2, kRoundToNearest);
        Assembler::vhaddps_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm2, ymm3);
        Assembler::vhaddps_YMMRegister_YMMRegister_Operand(masm, ymm0, ymm1, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rbx, rcx, times_4, 10000);
            *v_2
        });
        Assembler::vblendvps_YMMRegister(masm, ymm0, ymm3, ymm5, ymm9);
        Assembler::vblendvpd_YMMRegister(masm, ymm7, ymm4, ymm3, ymm1);
        Assembler::vshufps_YMMRegister(masm, ymm3, ymm1, ymm2, 0x75);
        Assembler::vsqrtpd_YMMRegister_YMMRegister(masm, ymm1, ymm2);
        Assembler::vsqrtpd_YMMRegister_Operand(masm, ymm1, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rbx, rcx, times_4, 10000);
            *v_3
        });
        Assembler::vcvtpd2ps_YMMRegister(masm, xmm1, ymm2);
        Assembler::vcvtpd2ps_Operand256(masm, xmm2, {
            rt::local!(v_4, Operand256);
            Operand256::ctor(v_4, rbx, rcx, times_4, 10000);
            *v_4
        });
        Assembler::vcvtps2dq_YMMRegister_YMMRegister(masm, ymm3, ymm4);
        Assembler::vcvtps2dq_YMMRegister_Operand(masm, ymm5, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_5, rbx, rcx, times_4, 10000);
            *v_5
        });
        Assembler::vcvttpd2dq_YMMRegister(masm, xmm6, ymm8);
        Assembler::vcvttpd2dq_Operand256(masm, xmm10, {
            rt::local!(v_6, Operand256);
            Operand256::ctor(v_6, rbx, rcx, times_4, 10000);
            *v_6
        });
        Assembler::vcvtdq2pd_YMMRegister_XMMRegister(masm, ymm1, xmm2);
        Assembler::vcvtdq2pd(masm, ymm1, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rbx, rcx, times_4, 10000);
            *v_7
        });
        Assembler::vcvttps2dq_YMMRegister(masm, ymm3, ymm2);
        {
            rt::local!(t_8, Operand256);
            Operand256::ctor(t_8, rbx, rcx, times_4, 10000);
            Assembler::vcvttps2dq(masm, ymm3, (*t_8).base);
        }
        Assembler::vperm2f128(masm, ymm1, ymm2, ymm3, 2);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 155]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e3f);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64FloatingPoint256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2628,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2628,
            ),
            unique_ptr_5e3f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test>>(TestFactoryImpl::<AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test>::internal_new_9a0590c72cd865aa());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64FloatingPoint256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Integer256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64Integer256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64Integer256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64Integer256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64Integer256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64Integer256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64Integer256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64Integer256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64Integer256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64Integer256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64Integer256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        // SSE2_AVX_INSTRUCTION
        Assembler::vpunpcklbw_YMMRegister(masm, ymm9, ymm2, ymm0);
        Assembler::vpacksswb_YMMRegister(masm, ymm8, ymm3, ymm1);
        Assembler::vpcmpgtw_YMMRegister(masm, ymm2, ymm7, ymm9);
        Assembler::vpand_YMMRegister(masm, ymm2, ymm3, ymm4);
        Assembler::vpmaxsw_YMMRegister_YMMRegister_Operand(masm, ymm10, ymm11, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rbx, rcx, times_4, 10000);
            *v_1
        });
        Assembler::vpaddb_YMMRegister(masm, ymm1, ymm2, ymm3);
        Assembler::vpsraw_YMMRegister_YMMRegister_XMMRegister(masm, ymm7, ymm1, xmm4);
        Assembler::vpsllq_YMMRegister_YMMRegister_XMMRegister(masm, ymm3, ymm2, xmm1);
        // SSSE3_AVX_INSTRUCTION
        Assembler::vpshufb_YMMRegister(masm, ymm1, ymm2, ymm3);
        Assembler::vphaddw_YMMRegister(masm, ymm8, ymm9, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, rbx, rcx, times_4, 10000);
            *v_2
        });
        Assembler::vpmaddubsw_YMMRegister(masm, ymm5, ymm7, ymm9);
        Assembler::vpsignd_YMMRegister(masm, ymm7, ymm0, ymm1);
        Assembler::vpmulhrsw_YMMRegister(masm, ymm4, ymm3, ymm1);
        Assembler::vpabsb_YMMRegister_YMMRegister(masm, ymm1, ymm2);
        Assembler::vpabsb_YMMRegister_Operand(masm, ymm3, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, rbx, rcx, times_4, 10000);
            *v_3
        });
        Assembler::vpabsw_YMMRegister(masm, ymm6, ymm5);
        Assembler::vpabsd_YMMRegister(masm, ymm7, ymm10);
        // SSE4_AVX_INSTRUCTION
        Assembler::vpmuldq_YMMRegister(masm, ymm1, ymm5, ymm6);
        Assembler::vpcmpeqq_YMMRegister(masm, ymm0, ymm2, ymm3);
        Assembler::vpackusdw_YMMRegister(masm, ymm4, ymm2, ymm0);
        Assembler::vpminud_YMMRegister_YMMRegister_Operand(masm, ymm8, ymm9, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_4, rbx, rcx, times_4, 10000);
            *v_4
        });
        Assembler::vpmaxsb_YMMRegister(masm, ymm3, ymm4, ymm7);
        Assembler::vpmulld_YMMRegister(masm, ymm6, ymm5, ymm3);
        // SSE4_2_AVX_INSTRUCTION
        Assembler::vpcmpgtq_YMMRegister(masm, ymm3, ymm2, ymm0);
        Assembler::vpermq(
            masm,
            ymm8,
            {
                rt::local!(v_5, Operand);
                Operand::ctor_Register_Register_ScaleFactor_i32(v_5, rbx, rcx, times_4, 10000);
                *v_5
            },
            0x1E,
        );
        Assembler::vpermq_YMMRegister(masm, ymm5, ymm3, 0xD8);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 150]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64Integer256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64Integer256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64Integer256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9038);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64Integer256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2725,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2725,
            ),
            unique_ptr_9038::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64Integer256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64Integer256bit_Test>::internal_new_d6fae(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64Integer256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64CmpOperations256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test),
    pub Setup: unsafe fn(
        *mut AssemblerX64Test_AssemblerX64CmpOperations256bit_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64CmpOperations256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64CmpOperations256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64CmpOperations256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64CmpOperations256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vcmpeqps_YMMRegister(masm, ymm1, ymm2, ymm4);
        Assembler::vcmpltpd_YMMRegister_YMMRegister_Operand(masm, ymm4, ymm7, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rcx, rdx, times_4, 10000);
            *v_1
        });
        Assembler::vcmpleps_YMMRegister_YMMRegister_Operand(masm, ymm9, ymm8, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, r8, r11, times_8, 10000);
            *v_2
        });
        Assembler::vcmpunordpd_YMMRegister(masm, ymm3, ymm7, ymm8);
        Assembler::vcmpneqps_YMMRegister(masm, ymm3, ymm5, ymm9);
        Assembler::vcmpnltpd_YMMRegister(masm, ymm10, ymm12, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, r12, r11, times_4, 10000);
            *v_3
        });
        Assembler::vcmpnleps_YMMRegister(masm, ymm9, ymm11, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_4, r10, r9, times_8, 10000);
            *v_4
        });
        Assembler::vcmpgepd(masm, ymm13, ymm3, ymm12);
        Assembler::vptest_YMMRegister_YMMRegister(masm, ymm7, ymm1);
        Assembler::vptest_YMMRegister_Operand(masm, ymm10, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_5, rbx, rcx, times_4, 10000);
            *v_5
        });
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 81]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64CmpOperations256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_254f);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64CmpOperations256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2841,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2841,
            ),
            unique_ptr_254f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64CmpOperations256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64CmpOperations256bit_Test>::internal_new_d441b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64CmpOperations256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64FMA256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64FMA256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64FMA256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64FMA256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64FMA256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64FMA256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64FMA256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64FMA256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64FMA256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64FMA256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vfmadd132ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm2, ymm4);
        Assembler::vfmadd213ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm3, ymm5, ymm9);
        Assembler::vfmadd231ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm3, ymm5);
        Assembler::vfnmadd132ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm2, ymm4);
        Assembler::vfnmadd213ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm3, ymm5, ymm9);
        Assembler::vfnmadd231ps_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm3, ymm5);
        Assembler::vfmadd132ps_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm2, {
            rt::local!(v_1, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_1, rcx, rdx, times_4, 10000);
            *v_1
        });
        Assembler::vfmadd213ps_YMMRegister_YMMRegister_Operand(masm, ymm3, ymm5, {
            rt::local!(v_2, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_2, r8, r11, times_8, 10000);
            *v_2
        });
        Assembler::vfmadd231ps_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm3, {
            rt::local!(v_3, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_3, r12, r11, times_4, 10000);
            *v_3
        });
        Assembler::vfnmadd132ps_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm2, {
            rt::local!(v_4, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_4, rcx, rdx, times_4, 10000);
            *v_4
        });
        Assembler::vfnmadd213ps_YMMRegister_YMMRegister_Operand(masm, ymm3, ymm5, {
            rt::local!(v_5, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_5, r8, r11, times_8, 10000);
            *v_5
        });
        Assembler::vfnmadd231ps_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm3, {
            rt::local!(v_6, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_6, r12, r11, times_4, 10000);
            *v_6
        });
        Assembler::vfmadd132pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm2, ymm4);
        Assembler::vfmadd213pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm3, ymm5, ymm9);
        Assembler::vfmadd231pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm3, ymm5);
        Assembler::vfnmadd132pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm2, ymm4);
        Assembler::vfnmadd213pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm3, ymm5, ymm9);
        Assembler::vfnmadd231pd_YMMRegister_YMMRegister_YMMRegister(masm, ymm1, ymm3, ymm5);
        Assembler::vfmadd132pd_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm2, {
            rt::local!(v_7, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_7, rcx, rdx, times_4, 10000);
            *v_7
        });
        Assembler::vfmadd213pd_YMMRegister_YMMRegister_Operand(masm, ymm3, ymm5, {
            rt::local!(v_8, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_8, r8, r11, times_8, 10000);
            *v_8
        });
        Assembler::vfmadd231pd_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm3, {
            rt::local!(v_9, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_9, r12, r11, times_4, 10000);
            *v_9
        });
        Assembler::vfnmadd132pd_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm2, {
            rt::local!(v_10, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_10, rcx, rdx, times_4, 10000);
            *v_10
        });
        Assembler::vfnmadd213pd_YMMRegister_YMMRegister_Operand(masm, ymm3, ymm5, {
            rt::local!(v_11, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_11, r8, r11, times_8, 10000);
            *v_11
        });
        Assembler::vfnmadd231pd_YMMRegister_YMMRegister_Operand(masm, ymm1, ymm3, {
            rt::local!(v_12, Operand);
            Operand::ctor_Register_Register_ScaleFactor_i32(v_12, r12, r11, times_4, 10000);
            *v_12
        });
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(
                &raw mut expected as *const rt::c_void,
                desc.buffer as *const rt::c_void,
                size_of::<[u8; 180]>(),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64FMA256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64FMA256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64FMA256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a14e);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64FMA256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2893,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2893,
            ),
            unique_ptr_a14e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64FMA256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64FMA256bit_Test>::internal_new_8d58f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64FMA256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ShiftImm128bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm128bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ShiftImm128bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ShiftImm128bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ShiftImm128bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ShiftImm128bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vpsrlw(masm, xmm8, xmm2, 4);
        Assembler::vpsrld(masm, xmm11, xmm2, 4);
        Assembler::vpsrlq(masm, xmm1, xmm2, 4);
        Assembler::vpsraw(masm, xmm10, xmm8, 4);
        Assembler::vpsrad(masm, xmm6, xmm7, 4);
        Assembler::vpsllw(masm, xmm1, xmm4, 4);
        Assembler::vpslld(masm, xmm3, xmm2, 4);
        Assembler::vpsllq(masm, xmm6, xmm9, 4);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 42]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ShiftImm128bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bd3d);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ShiftImm128bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2990,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                2990,
            ),
            unique_ptr_bd3d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ShiftImm128bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ShiftImm128bit_Test>::internal_new_16667(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ShiftImm128bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ShiftImm256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test),
    pub Setup:
        unsafe fn(*mut AssemblerX64Test_AssemblerX64ShiftImm256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64ShiftImm256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64ShiftImm256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64ShiftImm256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64ShiftImm256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX2) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vpsrlw_YMMRegister_YMMRegister_u8(masm, ymm0, ymm2, 4);
        Assembler::vpsrld_YMMRegister_YMMRegister_u8(masm, ymm11, ymm2, 4);
        Assembler::vpsrlq_YMMRegister_YMMRegister_u8(masm, ymm1, ymm2, 4);
        Assembler::vpsraw_YMMRegister_YMMRegister_u8(masm, ymm10, ymm8, 4);
        Assembler::vpsrad_YMMRegister_YMMRegister_u8(masm, ymm6, ymm7, 4);
        Assembler::vpsllw_YMMRegister_YMMRegister_u8(masm, ymm1, ymm4, 4);
        Assembler::vpslld_YMMRegister_YMMRegister_u8(masm, ymm3, ymm2, 4);
        Assembler::vpsllq_YMMRegister_YMMRegister_u8(masm, ymm6, ymm9, 4);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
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
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 42]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64ShiftImm256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c3a);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64ShiftImm256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3035,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3035,
            ),
            unique_ptr_5c3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64ShiftImm256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64ShiftImm256bit_Test>::internal_new_788ac(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64ShiftImm256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BinOp256bit_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64BinOp256bit_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64BinOp256bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64BinOp256bit_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64BinOp256bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64BinOp256bit_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64BinOp256bit_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64BinOp256bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64BinOp256bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64BinOp256bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64BinOp256bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            if !CpuFeatures::IsSupported(AVX) {
                return;
            }
            let mut buffer = AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer = rt::guard(&raw mut buffer);
            let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            rt::local!(masm, Assembler);
            Assembler::ctor(
                masm,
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
                TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
            );
            let _masm = rt::guard(masm);
            //  add
            Assembler::vaddps_YMMRegister_YMMRegister_YMMRegister(masm, ymm0, ymm1, ymm2);
            Assembler::vaddpd_YMMRegister(masm, ymm3, ymm4, ymm5);
            // sub
            Assembler::vsubps_YMMRegister_YMMRegister_YMMRegister(masm, ymm0, ymm1, ymm2);
            Assembler::vsubpd_YMMRegister(masm, ymm3, ymm4, ymm5);
            // mul
            Assembler::vmulps_YMMRegister_YMMRegister_YMMRegister(masm, ymm0, ymm1, ymm2);
            Assembler::vmulpd_YMMRegister(masm, ymm3, ymm4, ymm5);
            // div
            Assembler::vdivps_YMMRegister_YMMRegister_YMMRegister(masm, ymm0, ymm1, ymm2);
            Assembler::vdivpd_YMMRegister(masm, ymm3, ymm4, ymm5);
            let mut desc = CodeDesc::new();
            Assembler::GetCode(masm, isolate, &raw mut desc);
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
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                rt::memcmp(
                    &raw mut expected as *const rt::c_void,
                    desc.buffer as *const rt::c_void,
                    size_of::<[u8; 32]>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
        }
        {
            if !CpuFeatures::IsSupported(AVX2) {
                return;
            }
            let mut buffer = AllocateAssemblerBuffer(
                AssemblerBase::kDefaultBufferSize as usize,
                std::ptr::null_mut::<rt::c_void>(),
                jit_permission::kMapAsJittable,
            );
            let _buffer_2 = rt::guard(&raw mut buffer);
            let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            );
            rt::local!(masm, Assembler);
            Assembler::ctor(
                masm,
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
                TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
            );
            let _masm_2 = rt::guard(masm);
            //  add
            Assembler::vpaddb_YMMRegister(masm, ymm6, ymm7, ymm8);
            Assembler::vpaddw_YMMRegister(masm, ymm9, ymm10, ymm11);
            Assembler::vpaddd_YMMRegister(masm, ymm12, ymm13, ymm14);
            Assembler::vpaddq_YMMRegister(masm, ymm15, ymm1, ymm2);
            // sub

            Assembler::vpsubb_YMMRegister(masm, ymm6, ymm7, ymm8);
            Assembler::vpsubw_YMMRegister(masm, ymm9, ymm10, ymm11);
            Assembler::vpsubd_YMMRegister(masm, ymm12, ymm13, ymm14);
            Assembler::vpsubq_YMMRegister(masm, ymm15, ymm1, ymm2);
            // mul, exclude I64x4

            Assembler::vpmullw_YMMRegister(masm, ymm6, ymm7, ymm8);
            Assembler::vpmulld_YMMRegister(masm, ymm15, ymm1, ymm2);
            let mut desc = CodeDesc::new();
            Assembler::GetCode(masm, isolate, &raw mut desc);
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
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                0,
                rt::memcmp(
                    &raw mut expected as *const rt::c_void,
                    desc.buffer as *const rt::c_void,
                    size_of::<[u8; 48]>(),
                ),
            );
            rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
        }
    }
}

pub static AssemblerX64Test_AssemblerX64BinOp256bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64BinOp256bit_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64BinOp256bit_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e3eb);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64BinOp256bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3080,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3080,
            ),
            unique_ptr_e3eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64BinOp256bit_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64BinOp256bit_Test>::internal_new_72e34(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64BinOp256bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_F16C_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_F16C_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_F16C_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_F16C_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_F16C_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_F16C_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_F16C_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_F16C_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_F16C_Test_VTABLE: rt::Const<(rt::VTable<AssemblerX64Test_F16C_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AssemblerX64Test_F16C_Test_vtable {
            destroy: AssemblerX64Test_F16C_Test::dtor,
            delete: |p0| unsafe {
                AssemblerX64Test_F16C_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AssemblerX64Test_F16C_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AssemblerX64Test_F16C_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) = &raw const AssemblerX64Test_F16C_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(F16C) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vcvtph2ps_YMMRegister(masm, ymm0, xmm1);
        Assembler::vcvtph2ps(masm, xmm2, xmm3);
        Assembler::vcvtps2ph_YMMRegister(masm, xmm4, ymm5, 0);
        Assembler::vcvtps2ph(masm, xmm6, xmm7, 0);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        // vcvtph2ps ymm0,xmm1,
        // vcvtph2ps xymm2,xmm3,
        // vcvtps2ph xmm4,ymm5,0x0
        // vcvtps2ph xmm6,xmm7,0x0
        let mut expected: [u8; 22] = [
            0xc4, 0xe2, 0x7d, 0x13, 0xc1, 0xc4, 0xe2, 0x79, 0x13, 0xd3, 0xc4, 0xe3, 0x7d, 0x1d, 0xec, 0, 0xc4, 0xe3,
            0x79, 0x1d, 0xfe, 0,
        ];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 22]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_F16C_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_F16C_Test_test_info_() {
    *AssemblerX64Test_F16C_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b8ca);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"F16C".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3191,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3191,
            ),
            unique_ptr_b8ca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_F16C_Test>>(TestFactoryImpl::<
                    AssemblerX64Test_F16C_Test,
                >::internal_new_01bb1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_F16C_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVXVNNI_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVXVNNI_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNI_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64AVXVNNI_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64AVXVNNI_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64AVXVNNI_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64AVXVNNI_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64AVXVNNI_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64AVXVNNI_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64AVXVNNI_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64AVXVNNI_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX_VNNI) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vpdpbusd(masm, xmm1, xmm2, xmm3);
        Assembler::vpdpbusd_YMMRegister(masm, ymm8, ymm11, ymm9);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        // vpdpbusd xmm1, xmm2, xmm3
        // vpdpbusd ymm8, ymm11, ymm9
        let mut expected: [u8; 10] = [0xc4, 0xe2, 0x69, 0x50, 0xcb, 0xc4, 0x42, 0x25, 0x50, 0xc1];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 10]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64AVXVNNI_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64AVXVNNI_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64AVXVNNI_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0a34);
            string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AssemblerX64AVXVNNI".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                internal_GetTypeId_TestWithIsolate_417_06a64(),
                SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    3218,
                ),
                SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                    3218,
                ),
                unique_ptr_0a34::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64AVXVNNI_Test>>(
                        TestFactoryImpl::<AssemblerX64Test_AssemblerX64AVXVNNI_Test>::internal_new_b0af3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AssemblerX64Test_AssemblerX64AVXVNNI_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_vtable {
        destroy: AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !CpuFeatures::IsSupported(AVX_VNNI_INT8) {
            return;
        }
        let mut buffer = AllocateAssemblerBuffer(
            AssemblerBase::kDefaultBufferSize as usize,
            std::ptr::null_mut::<rt::c_void>(),
            jit_permission::kMapAsJittable,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        rt::local!(masm, Assembler);
        Assembler::ctor(
            masm,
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
            TestingAssemblerBuffer::CreateView(buffer.op_arrow()),
        );
        let _masm = rt::guard(masm);
        Assembler::vpdpbssd(masm, xmm12, xmm13, xmm14);
        Assembler::vpdpbssd_YMMRegister(masm, ymm12, ymm13, ymm14);
        let mut desc = CodeDesc::new();
        Assembler::GetCode(masm, isolate, &raw mut desc);
        // vpdpbssd xmm12, xmm13, xmm14
        // vpdpbssd ymm12, ymm13, ymm14
        let mut expected: [u8; 10] = [0xc4, 0x42, 0x13, 0x50, 0xe6, 0xc4, 0x42, 0x17, 0x50, 0xe6];
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            rt::memcmp(&raw mut expected as *const rt::c_void, desc.buffer as *const rt::c_void, size_of::<[u8; 10]>()),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(expected, desc.buffer, sizeof(expected))");
    }
}

pub static AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_test_info_() {
    *AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a883);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssemblerX64AVXVNNIINT8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3245,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3245,
            ),
            unique_ptr_a883::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test>::internal_new_57e75(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_AssemblerX64AVXVNNIINT8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_CpuFeatures_ProbeImpl_Test {
    pub base: WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssemblerX64Test_CpuFeatures_ProbeImpl_Test_vtable {
    pub destroy: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test),
    pub delete: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test),
    pub SetUp: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test),
    pub TearDown: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test),
    pub TestBody: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test),
    pub Setup: unsafe fn(*mut AssemblerX64Test_CpuFeatures_ProbeImpl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AssemblerX64Test_CpuFeatures_ProbeImpl_Test_VTABLE: rt::Const<(
    rt::VTable<AssemblerX64Test_CpuFeatures_ProbeImpl_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AssemblerX64Test_CpuFeatures_ProbeImpl_Test_vtable {
        destroy: AssemblerX64Test_CpuFeatures_ProbeImpl_Test::dtor,
        delete: |p0| unsafe {
            AssemblerX64Test_CpuFeatures_ProbeImpl_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AssemblerX64Test_CpuFeatures_ProbeImpl_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AssemblerX64Test_CpuFeatures_ProbeImpl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_ctor_2ab5f(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const AssemblerX64Test_CpuFeatures_ProbeImpl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Support for a newer extension implies support for the older extensions.
        rt::check!(
            !CpuFeatures::IsSupported(FMA3) || CpuFeatures::IsSupported(AVX),
            V8_Fatal,
            c"CpuFeatures::IsSupported(FMA3) implies CpuFeatures::IsSupported(AVX)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(AVX_VNNI_INT8) || CpuFeatures::IsSupported(AVX),
            V8_Fatal,
            c"CpuFeatures::IsSupported(AVX_VNNI_INT8) implies CpuFeatures::IsSupported(AVX)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(AVX_VNNI) || CpuFeatures::IsSupported(AVX),
            V8_Fatal,
            c"CpuFeatures::IsSupported(AVX_VNNI) implies CpuFeatures::IsSupported(AVX)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(AVX2) || CpuFeatures::IsSupported(AVX),
            V8_Fatal,
            c"CpuFeatures::IsSupported(AVX2) implies CpuFeatures::IsSupported(AVX)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(AVX) || CpuFeatures::IsSupported(SSE4_2),
            V8_Fatal,
            c"CpuFeatures::IsSupported(AVX) implies CpuFeatures::IsSupported(SSE4_2)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(SSE4_2) || CpuFeatures::IsSupported(SSE4_1),
            V8_Fatal,
            c"CpuFeatures::IsSupported(SSE4_2) implies CpuFeatures::IsSupported(SSE4_1)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(SSE4_1) || CpuFeatures::IsSupported(SSSE3),
            V8_Fatal,
            c"CpuFeatures::IsSupported(SSE4_1) implies CpuFeatures::IsSupported(SSSE3)"
        );
        rt::check!(
            !CpuFeatures::IsSupported(SSSE3) || CpuFeatures::IsSupported(SSE3),
            V8_Fatal,
            c"CpuFeatures::IsSupported(SSSE3) implies CpuFeatures::IsSupported(SSE3)"
        );
        // Check the reverse, if an older extension is not supported, a newer
        // extension cannot be supported.
        rt::check!(
            CpuFeatures::IsSupported(SSE3) || !CpuFeatures::IsSupported(SSSE3),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(SSE3) implies !CpuFeatures::IsSupported(SSSE3)"
        );
        rt::check!(
            CpuFeatures::IsSupported(SSSE3) || !CpuFeatures::IsSupported(SSE4_1),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(SSSE3) implies !CpuFeatures::IsSupported(SSE4_1)"
        );
        rt::check!(
            CpuFeatures::IsSupported(SSE4_1) || !CpuFeatures::IsSupported(SSE4_2),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(SSE4_1) implies !CpuFeatures::IsSupported(SSE4_2)"
        );
        rt::check!(
            CpuFeatures::IsSupported(SSE4_2) || !CpuFeatures::IsSupported(AVX),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(SSE4_2) implies !CpuFeatures::IsSupported(AVX)"
        );
        rt::check!(
            CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX2),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX2)"
        );
        rt::check!(
            CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX_VNNI),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX_VNNI)"
        );
        rt::check!(
            CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(AVX_VNNI_INT8),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(AVX_VNNI_INT8)"
        );
        rt::check!(
            CpuFeatures::IsSupported(AVX) || !CpuFeatures::IsSupported(FMA3),
            V8_Fatal,
            c"!CpuFeatures::IsSupported(AVX) implies !CpuFeatures::IsSupported(FMA3)"
        );
    }
}

pub static AssemblerX64Test_CpuFeatures_ProbeImpl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AssemblerX64Test_CpuFeatures_ProbeImpl_Test_test_info_() {
    *AssemblerX64Test_CpuFeatures_ProbeImpl_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fa1);
        string::ctor_0(t_1.p(), c"AssemblerX64Test".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CpuFeatures_ProbeImpl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            internal_GetTypeId_TestWithIsolate_417_06a64(),
            SuiteApiResolver_TestWithIsolate::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3929,
            ),
            SuiteApiResolver_TestWithIsolate::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/assembler/assembler-x64-unittest.cc".as_ptr(),
                3929,
            ),
            unique_ptr_8fa1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AssemblerX64Test_CpuFeatures_ProbeImpl_Test>>(
                    TestFactoryImpl::<AssemblerX64Test_CpuFeatures_ProbeImpl_Test>::internal_new_59d0f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AssemblerX64Test_CpuFeatures_ProbeImpl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::internal_dtor_c5dbb(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
        );
    }
}
