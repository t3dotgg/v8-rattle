// Copyright 2011 the V8 project authors. All rights reserved.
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
// From test/unittests/assembler/disasm-x64-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrDisasmX64TestAVX512Test, UniquePtrDisasmX64TestDisasmX64CheckOutputAVXTest,
    UniquePtrDisasmX64TestDisasmX64CheckOutputF16CTest, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE2Test,
    UniquePtrDisasmX64TestDisasmX64CheckOutputSSE3Test, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE4_1Test,
    UniquePtrDisasmX64TestDisasmX64CheckOutputSSE4_2Test, UniquePtrDisasmX64TestDisasmX64CheckOutputSSETest,
    UniquePtrDisasmX64TestDisasmX64CheckOutputSSSE3Test, UniquePtrDisasmX64TestDisasmX64CheckOutputTest,
    UniquePtrDisasmX64TestDisasmX64CheckOutputVNNITest, UniquePtrDisasmX64TestDisasmX64Test,
    UniquePtrDisasmX64TestDisasmX64YMMRegisterTest, UniquePtrDisasmX64TestEVEXVectorWTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::Vector;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, external_assembler_buffer};
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::cpu_features::{CpuFeature, CpuFeatures};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::assembler_x64::{
    Assembler, Condition, Immediate, Operand, Operand256, RoundingMode, ScaleFactor,
};
use crate::src::codegen::x64::register_x64::{
    R10, R11, R12, R15, R8, R9, RAX, RBP, RBX, RCX, RDI, RDX, RSI, RSP, Register, XMM0, XMM1, XMM10, XMM11, XMM12,
    XMM14, XMM15, XMM2, XMM3, XMM4, XMM5, XMM6, XMM7, XMM8, XMM9, XMMRegister, YMM0, YMM1, YMM10, YMM11, YMM14, YMM2,
    YMM3, YMM4, YMM5, YMM6, YMM7, YMM8, YMM9,
};
use crate::src::diagnostics::disasm::{Disassembler, NameConverter, UnimplementedOpcodeAction};
use crate::src::execution::frame_constants::StandardFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{HandleScope, Handle_2};
use crate::src::heap::factory::CodeBuilder;
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::shared::copies::src::base::logging::{cmp_eq_impl_str, cmp_eq_impl_string_2};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::InternalTestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_streq, expect_streq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn create_dummy_code(isolate: Ptr<Isolate>) -> Handle_2<Code> {
    rt::local!(buffer, [u8; 128]);
    rt::object!(
        assm = Assembler::construct(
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
    assm.nop();
    let mut desc = CodeDesc::new();
    assm.get_code_isolate(isolate, desc.p());
    let code: Handle_2<Code> = {
        rt::local!(t = CodeBuilder::construct(isolate, desc.p(), CodeKind::FOR_TESTING));
        t.build()
    };
    code
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestAVX512Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestAVX512Test, base: InternalTestWithIsolate);

impl DisasmX64TestAVX512Test {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer, [u8; 128]);
        // vpcmpb $0,(%rdi),%ymm16,%k0         -> 62 f3 7d 20 3f 07 00
        // kmovd  %k0,%eax                    -> c5 fb 93 c0
        // kmovd  %k0,%eax (malformed vex ~R) -> c5 7b 93 c0
        // vpcmpb $0,%ymm17,%ymm16,%k0         -> 62 b3 7d 20 3f c1 00
        rt::memcpy_inline(
            buffer.cast::<rt::c_void>(),
            Ptr::new(b"b\xf3} ?\x07\0\xc5\xfb\x93\xc0\xc5{\x93\xc0b\xb3} ?\xc1\0\0".as_ptr() as *mut rt::c_void),
            22usize,
        );
        rt::local!(converter = NameConverter::construct());
        let d = Disassembler::new(converter, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        rt::local!(out_buffer, array<i8, 128>);
        let mut pc = buffer.cast::<u8>();
        let mut len = d.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 7),
            i32,
            i32,
            c"len",
            c"7",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            88
        );
        expect_streq!(
            out_buffer.data_mut(),
            c"62f37d203f0700       vpcmpb k0,ymm16,[rdi],0x0".p(),
            c"out_buffer.data()",
            c"\"62f37d203f0700       vpcmpb k0,ymm16,[rdi],0x0\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            90
        );
        pc = pc.offset(len as isize);
        len = d.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"len",
            c"4",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            94
        );
        expect_streq!(
            out_buffer.data_mut(),
            c"c5fb93c0             kmovd rax,k0".p(),
            c"out_buffer.data()",
            c"\"c5fb93c0             kmovd rax,k0\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            95
        );
        // Verify resilient decoding of malformed vex prefix (prevent out of bounds
        // read).
        pc = pc.offset(len as isize);
        len = d.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"len",
            c"4",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            101
        );
        expect_streq!(
            out_buffer.data_mut(),
            c"c57b93c0             kmovd rax,k0".p(),
            c"out_buffer.data()",
            c"\"c57b93c0             kmovd rax,k0\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            102
        );
        // Verify decoding of upper EVEX AVX-512 register (ymm17) and vector width.
        pc = pc.offset(len as isize);
        len = d.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 7),
            i32,
            i32,
            c"len",
            c"7",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            107
        );
        expect_streq_2!(
            out_buffer.data_mut(),
            c"62b37d203fc100       vpcmpb k0,ymm16,ymm17,0x0".p(),
            c"out_buffer.data()",
            c"\"62b37d203fc100       vpcmpb k0,ymm16,ymm17,0x0\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            109
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"AVX512".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    69,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                69,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                69,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestAVX512Test>(TestFactoryImpl::<
                    DisasmX64TestAVX512Test,
                >::new_disasm_x64_test_avx512_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DisasmX64TestAVX512Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DISASM_X64_TEST_AVX512_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestAVX512TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestAVX512Test),
    pub delete: unsafe fn(*mut DisasmX64TestAVX512Test),
    pub set_up: unsafe fn(*mut DisasmX64TestAVX512Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestAVX512Test),
    pub test_body: unsafe fn(*mut DisasmX64TestAVX512Test),
    pub setup: unsafe fn(*mut DisasmX64TestAVX512Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_AVX512_TEST_VTABLE: rt::Const<(rt::VTable<DisasmX64TestAVX512TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DisasmX64TestAVX512TestVtable {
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
pub struct DisasmX64TestEVEXVectorWTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestEVEXVectorWTest, base: InternalTestWithIsolate);

impl DisasmX64TestEVEXVectorWTest {
    pub unsafe fn test_body(&self) {
        let mut buffer: [u8; 12] = [
            0x62, 0xf1, 0x7e, 8, 0x2a, /* vcvtlsi2ss xmm0,xmm0,rax */ 0xc0, 0x62, 0xf1, 0xfe, 8, 0x2a,
            /* vcvtqsi2ss xmm0,xmm0,rax */ 0xc0,
        ];
        rt::local!(converter = NameConverter::construct());
        let disassembler = Disassembler::new(converter, UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        rt::local!(out_buffer, array<i8, 128>);
        let mut pc = buffer.p().cast::<u8>();
        let mut len = disassembler.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"len",
            c"6",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            124
        );
        expect_streq!(
            out_buffer.data_mut(),
            c"62f17e082ac0         vcvtlsi2ss xmm0,xmm0,rax".p(),
            c"out_buffer.data()",
            c"\"62f17e082ac0         vcvtlsi2ss xmm0,xmm0,rax\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            126
        );
        pc = pc.offset(len as isize);
        len = disassembler.instruction_decode(Vector::from_array(out_buffer), pc);
        expect_eq!(
            len.p(),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"len",
            c"6",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            130
        );
        expect_streq_2!(
            out_buffer.data_mut(),
            c"62f1fe082ac0         vcvtqsi2ss xmm0,xmm0,rax".p(),
            c"out_buffer.data()",
            c"\"62f1fe082ac0         vcvtqsi2ss xmm0,xmm0,rax\"",
            c"../../test/unittests/assembler/disasm-x64-unittest.cc",
            132
        );
    }
}

pub static DISASM_X64_TEST_EVEX_VECTOR_W_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_evex_vector_w_test_test_info() {
    *DISASM_X64_TEST_EVEX_VECTOR_W_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"EVEXVectorW".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    112,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                112,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                112,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestEVEXVectorWTest>(
                    TestFactoryImpl::<DisasmX64TestEVEXVectorWTest>::new_disasm_x64_test_evex_vector_w_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DisasmX64TestEVEXVectorWTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DISASM_X64_TEST_EVEX_VECTOR_W_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestEVEXVectorWTestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestEVEXVectorWTest),
    pub delete: unsafe fn(*mut DisasmX64TestEVEXVectorWTest),
    pub set_up: unsafe fn(*mut DisasmX64TestEVEXVectorWTest),
    pub tear_down: unsafe fn(*mut DisasmX64TestEVEXVectorWTest),
    pub test_body: unsafe fn(*mut DisasmX64TestEVEXVectorWTest),
    pub setup: unsafe fn(*mut DisasmX64TestEVEXVectorWTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_EVEX_VECTOR_W_TEST_VTABLE: rt::Const<(rt::VTable<DisasmX64TestEVEXVectorWTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DisasmX64TestEVEXVectorWTestVtable {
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
pub struct DisasmX64TestDisasmX64Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64Test {
    pub unsafe fn test_body(&self) {
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate()));
        rt::local!(buffer, [u8; 8192]);
        rt::object!(
            assm = Assembler::construct(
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
        // Some instructions are tested in DisasmX64CheckOutput.

        // Calls

        let mut l1 = Label::new();
        let mut l2 = Label::new();
        assm.bind(l1.p());
        assm.nop();
        assm.call(l1.p());
        assm.call(l2.p());
        assm.nop();
        assm.bind(l2.p());
        assm.call_register(RCX);
        assm.nop();
        let ic = create_dummy_code(self.isolate());
        assm.call_code(ic, RelocInfoMode::CODE_TARGET);
        assm.nop();
        assm.jmp(l1.p(), LabelDistance::Far);
        assm.jmp_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            false,
        );
        assm.jmp_code(ic, RelocInfoMode::CODE_TARGET);
        assm.nop();
        let mut ljcc = Label::new();
        assm.nop();
        // long jumps
        assm.j(Condition::Overflow, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NoOverflow, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Below, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::AboveEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Equal, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NotEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::BelowEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Above, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::SIGN, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NOT_SIGN, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::ParityEven, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::ParityOdd, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Less, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::GreaterEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::LessEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Greater, ljcc.p(), LabelDistance::Far);
        assm.nop();
        assm.bind(ljcc.p());
        // short jumps
        assm.j(Condition::Overflow, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NoOverflow, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Below, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::AboveEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Equal, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NotEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::BelowEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Above, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::SIGN, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::NOT_SIGN, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::ParityEven, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::ParityOdd, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Less, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::GreaterEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::LessEqual, ljcc.p(), LabelDistance::Far);
        assm.j(Condition::Greater, ljcc.p(), LabelDistance::Far);
        // AVX2 instruction
        if CpuFeatures::is_supported(CpuFeature::AVX2) {
            assm.vbroadcastss(XMM1, XMM2);
            assm.vpbroadcastb_xmm_register(XMM0, XMM1);
            assm.vpbroadcastb_xmm_register::<Operand>(XMM0, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vpbroadcastw_xmm_register(XMM0, XMM1);
            assm.vpbroadcastw_xmm_register::<Operand>(XMM0, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vpbroadcastd_xmm_register(XMM0, XMM1);
            assm.vpbroadcastd_xmm_register::<Operand>(XMM0, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vpbroadcastq(XMM0, XMM1);
            assm.vpbroadcastq::<Operand>(XMM0, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
        }
        // FMA3 instruction
        if CpuFeatures::is_supported(CpuFeature::FMA3) {
            assm.vfmadd132sd(XMM9, XMM10, XMM11);
            assm.vfmadd132sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd213sd(XMM9, XMM10, XMM11);
            assm.vfmadd213sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd231sd(XMM9, XMM10, XMM11);
            assm.vfmadd231sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub132sd(XMM9, XMM10, XMM11);
            assm.vfmsub132sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub213sd(XMM9, XMM10, XMM11);
            assm.vfmsub213sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub231sd(XMM9, XMM10, XMM11);
            assm.vfmsub231sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd132sd(XMM9, XMM10, XMM11);
            assm.vfnmadd132sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd213sd(XMM9, XMM10, XMM11);
            assm.vfnmadd213sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd231sd(XMM9, XMM10, XMM11);
            assm.vfnmadd231sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub132sd(XMM9, XMM10, XMM11);
            assm.vfnmsub132sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub213sd(XMM9, XMM10, XMM11);
            assm.vfnmsub213sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub231sd(XMM9, XMM10, XMM11);
            assm.vfnmsub231sd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd132ss(XMM9, XMM10, XMM11);
            assm.vfmadd132ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd213ss(XMM9, XMM10, XMM11);
            assm.vfmadd213ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd231ss(XMM9, XMM10, XMM11);
            assm.vfmadd231ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub132ss(XMM9, XMM10, XMM11);
            assm.vfmsub132ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub213ss(XMM9, XMM10, XMM11);
            assm.vfmsub213ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmsub231ss(XMM9, XMM10, XMM11);
            assm.vfmsub231ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd132ss(XMM9, XMM10, XMM11);
            assm.vfnmadd132ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd213ss(XMM9, XMM10, XMM11);
            assm.vfnmadd213ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd231ss(XMM9, XMM10, XMM11);
            assm.vfnmadd231ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub132ss(XMM9, XMM10, XMM11);
            assm.vfnmsub132ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub213ss(XMM9, XMM10, XMM11);
            assm.vfnmsub213ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmsub231ss(XMM9, XMM10, XMM11);
            assm.vfnmsub231ss_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd132ps(XMM9, XMM10, XMM11);
            assm.vfmadd132ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd213ps(XMM9, XMM10, XMM11);
            assm.vfmadd213ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd231ps(XMM9, XMM10, XMM11);
            assm.vfmadd231ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd132ps(XMM9, XMM10, XMM11);
            assm.vfnmadd132ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd213ps(XMM9, XMM10, XMM11);
            assm.vfnmadd213ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd231ps(XMM9, XMM10, XMM11);
            assm.vfnmadd231ps_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd132pd(XMM9, XMM10, XMM11);
            assm.vfmadd132pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd213pd(XMM9, XMM10, XMM11);
            assm.vfmadd213pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfmadd231pd(XMM9, XMM10, XMM11);
            assm.vfmadd231pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd132pd(XMM9, XMM10, XMM11);
            assm.vfnmadd132pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd213pd(XMM9, XMM10, XMM11);
            assm.vfnmadd213pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.vfnmadd231pd(XMM9, XMM10, XMM11);
            assm.vfnmadd231pd_operand(XMM9, XMM10, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
        }
        // F16C instruction
        if CpuFeatures::is_supported(CpuFeature::F16C) {
            assm.vcvtph2ps_ymm_register(YMM0, XMM1);
            assm.vcvtph2ps(XMM2, XMM3);
            assm.vcvtps2ph(XMM4, YMM5, 0);
            assm.vcvtps2ph_xmm_register(XMM6, XMM7, 0);
        }
        // BMI1 instructions
        if CpuFeatures::is_supported(CpuFeature::BMI1) {
            assm.andnq(RAX, RBX, RCX);
            assm.andnq_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.andnl(RAX, RBX, RCX);
            assm.andnl_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.bextrq(RAX, RBX, RCX);
            assm.bextrq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.bextrl(RAX, RBX, RCX);
            assm.bextrl_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.blsiq(RAX, RBX);
            assm.blsiq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.blsil(RAX, RBX);
            assm.blsil_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.blsmskq(RAX, RBX);
            assm.blsmskq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.blsmskl(RAX, RBX);
            assm.blsmskl_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.blsrq(RAX, RBX);
            assm.blsrq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.blsrl(RAX, RBX);
            assm.blsrl_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.tzcntq(RAX, RBX);
            assm.tzcntq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.tzcntl(RAX, RBX);
            assm.tzcntl_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
        }
        // LZCNT instructions
        if CpuFeatures::is_supported(CpuFeature::LZCNT) {
            assm.lzcntq(RAX, RBX);
            assm.lzcntq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.lzcntl(RAX, RBX);
            assm.lzcntl_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
        }
        // POPCNT instructions
        if CpuFeatures::is_supported(CpuFeature::POPCNT) {
            assm.popcntq(RAX, RBX);
            assm.popcntq_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.popcntl(RAX, RBX);
            assm.popcntl_operand(RAX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
        }
        // BMI2 instructions
        if CpuFeatures::is_supported(CpuFeature::BMI2) {
            assm.bzhiq(RAX, RBX, RCX);
            assm.bzhiq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.bzhil(RAX, RBX, RCX);
            assm.bzhil_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.mulxq(RAX, RBX, RCX);
            assm.mulxq_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.mulxl(RAX, RBX, RCX);
            assm.mulxl_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.pdepq(RAX, RBX, RCX);
            assm.pdepq_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.pdepl(RAX, RBX, RCX);
            assm.pdepl_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.pextq(RAX, RBX, RCX);
            assm.pextq_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.pextl(RAX, RBX, RCX);
            assm.pextl_operand(RAX, RBX, {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            });
            assm.sarxq(RAX, RBX, RCX);
            assm.sarxq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.sarxl(RAX, RBX, RCX);
            assm.sarxl_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.shlxq(RAX, RBX, RCX);
            assm.shlxq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.shlxl(RAX, RBX, RCX);
            assm.shlxl_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.shrxq(RAX, RBX, RCX);
            assm.shrxq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.shrxl(RAX, RBX, RCX);
            assm.shrxl_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                RBX,
            );
            assm.rorxq(RAX, RBX, 63);
            assm.rorxq_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                63,
            );
            assm.rorxl(RAX, RBX, 31);
            assm.rorxl_operand(
                RAX,
                {
                    rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                    *v
                },
                31,
            );
        }
        // xchg.
        assm.xchgb(RAX, {
            rt::local!(v = Operand::construct(RAX, 8));
            *v
        });
        assm.xchgw(RAX, {
            rt::local!(v = Operand::construct(RBX, 8));
            *v
        });
        assm.xchgq(RAX, RAX);
        assm.xchgq(RAX, RBX);
        assm.xchgq(RBX, RBX);
        assm.xchgq::<Operand>(RBX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        // cmpxchg.
        assm.cmpxchgb(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RAX,
        );
        assm.cmpxchgw(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        assm.cmpxchgl(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        assm.cmpxchgq(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        // xadd.
        assm.xaddb(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RAX,
        );
        assm.xaddw(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RAX,
        );
        assm.xaddl(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RAX,
        );
        assm.xaddq(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RAX,
        );
        assm.xaddb(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        assm.xaddw(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        assm.xaddl(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        assm.xaddq(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RAX,
        );
        // lock prefix.
        assm.lock();
        assm.cmpxchgl(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            RBX,
        );
        assm.lock();
        assm.xchgw(RAX, {
            rt::local!(v = Operand::construct(RCX, 8));
            *v
        });
        // Nop instructions
        for i in 0..16i32 {
            assm.nop_with_n(i);
        }
        assm.mfence();
        assm.lfence();
        assm.pause();
        assm.stmxcsr({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        assm.ret(0);
        let mut desc = CodeDesc::new();
        assm.get_code_isolate(self.isolate(), desc.p());
        rt::local!(t = CodeBuilder::construct(self.isolate(), desc.p(), CodeKind::FOR_TESTING));
        t.build();
    }
}

pub static DISASM_X64_TEST_DISASM_X64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0),
            c"DisasmX64".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    135,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                135,
            ),
            SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(),
                135,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64Test>(
                    TestFactoryImpl::<DisasmX64TestDisasmX64Test>::new_disasm_x64_test_disasm_x64_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DisasmX64TestDisasmX64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_TEST_VTABLE: rt::Const<(rt::VTable<DisasmX64TestDisasmX64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DisasmX64TestDisasmX64TestVtable {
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

pub const ASSEMBLER_BUFFER_SIZE: i32 = 8192;

/// Helper to package up all the required classes for disassembling into a
/// buffer using |instruction_decode|.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisassemblerTester {
    pub buffer: [u8; ASSEMBLER_BUFFER_SIZE as usize],
    pub assm: Assembler,
    pub converter: NameConverter,
    pub disasm: Disassembler,
    pub disasm_buffer: array<i8, 128>,
    pub prev_offset: i32,
}

impl DisassemblerTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.converter.destroy();
        self.assm.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.assm.construct(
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
                is_wasm: false,
            }),
            external_assembler_buffer(self.buffer.p().cast(), size_of::<[u8; ASSEMBLER_BUFFER_SIZE as usize]>() as i32),
        );
        self.converter.construct();
        self.m().disasm = Disassembler::new(self.converter.p(), UnimplementedOpcodeAction::AbortOnUnimplementedOpcode);
        self.m().prev_offset = 0;
    }

    #[inline]
    pub unsafe fn instruction_decode(&self, ret: Ptr<string>) {
        self.disasm.instruction_decode(
            Vector::from_array(self.disasm_buffer.p()),
            self.buffer.p().cast::<u8>().offset(self.prev_offset as isize),
        );
        *ret.m() = string::with_value(self.disasm_buffer.data_mut(), rt::zeroed!(allocator<i8>));
    }

    #[inline]
    pub unsafe fn pc_offset(&self) -> i32 { self.assm.pc_offset() }
}

impl rt::Destroy for DisassemblerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut DisassemblerTester) { DisassemblerTester::destroy(&*this) }
}

/// Tests that compares the checks the disassembly output with an expected
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputTest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputTest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = DisassemblerTester::construct());
        // Short immediate instructions
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Immediate>(RAX, Immediate::new(12345678));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48054e61bc00         REX.W add rax,0xbc614e".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48054e61bc00         REX.W add rax,0xbc614e\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.orq_register::<Immediate>(RAX, Immediate::new(12345678));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480d4e61bc00         REX.W or rax,0xbc614e".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480d4e61bc00         REX.W or rax,0xbc614e\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.subq_ps::<Register, Immediate>(RAX, Immediate::new(12345678));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"482d4e61bc00         REX.W sub rax,0xbc614e".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"482d4e61bc00         REX.W sub rax,0xbc614e\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.xorq_register::<Immediate>(RAX, Immediate::new(12345678));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48354e61bc00         REX.W xor rax,0xbc614e".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48354e61bc00         REX.W xor rax,0xbc614e\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andq_register::<Immediate>(RAX, Immediate::new(12345678));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48254e61bc00         REX.W and rax,0xbc614e".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48254e61bc00         REX.W and rax,0xbc614e\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset(); // [rsp+rcx*2);
        t.assm.movq::<Register, Operand>(RBX, {
            rt::local!(v = Operand::construct_with_index(RSP, RCX, ScaleFactor::Times2, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"488b1c4c             REX.W movq rbx,[rsp+rcx*2]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"488b1c4c             REX.W movq rbx,[rsp+rcx*2]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Register>(RDX, RBX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803d3               REX.W addq rdx,rbx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803d3               REX.W addq rdx,rbx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RBX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480313               REX.W addq rdx,[rbx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480313               REX.W addq rdx,[rbx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RBX, 16));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48035310             REX.W addq rdx,[rbx+0x10]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48035310             REX.W addq rdx,[rbx+0x10]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RBX, 1999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480393cf070000       REX.W addq rdx,[rbx+0x7cf]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480393cf070000       REX.W addq rdx,[rbx+0x7cf]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RBX, -4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480353fc             REX.W addq rdx,[rbx-0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480353fc             REX.W addq rdx,[rbx-0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RBX, -1999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48039331f8ffff       REX.W addq rdx,[rbx-0x7cf]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48039331f8ffff       REX.W addq rdx,[rbx-0x7cf]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48031424             REX.W addq rdx,[rsp]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48031424             REX.W addq rdx,[rsp]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 16));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803542410           REX.W addq rdx,[rsp+0x10]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803542410           REX.W addq rdx,[rsp+0x10]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 1999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48039424cf070000     REX.W addq rdx,[rsp+0x7cf]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48039424cf070000     REX.W addq rdx,[rsp+0x7cf]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, -4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48035424fc           REX.W addq rdx,[rsp-0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48035424fc           REX.W addq rdx,[rsp-0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, -1999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803942431f8ffff     REX.W addq rdx,[rsp-0x7cf]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803942431f8ffff     REX.W addq rdx,[rsp-0x7cf]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RSI, {
            rt::local!(v = Operand::construct_with_scale(RCX, ScaleFactor::Times4, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803348d00000000     REX.W addq rsi,[rcx*4+0x0]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803348d00000000     REX.W addq rsi,[rcx*4+0x0]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RSI, {
            rt::local!(v = Operand::construct_with_scale(RCX, ScaleFactor::Times4, 24));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803348d18000000     REX.W addq rsi,[rcx*4+0x18]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803348d18000000     REX.W addq rsi,[rcx*4+0x18]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RSI, {
            rt::local!(v = Operand::construct_with_scale(RCX, ScaleFactor::Times4, -4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803348dfcffffff     REX.W addq rsi,[rcx*4-0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803348dfcffffff     REX.W addq rsi,[rcx*4-0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RSI, {
            rt::local!(v = Operand::construct_with_scale(RCX, ScaleFactor::Times4, -1999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803348d31f8ffff     REX.W addq rsi,[rcx*4-0x7cf]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803348d31f8ffff     REX.W addq rsi,[rcx*4-0x7cf]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDI, {
            rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48037c8d00           REX.W addq rdi,[rbp+rcx*4+0x0]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48037c8d00           REX.W addq rdi,[rbp+rcx*4+0x0]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDI, {
            rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48037c8d0c           REX.W addq rdi,[rbp+rcx*4+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48037c8d0c           REX.W addq rdi,[rbp+rcx*4+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDI, {
            rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, -8));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48037c8df8           REX.W addq rdi,[rbp+rcx*4-0x8]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48037c8df8           REX.W addq rdi,[rbp+rcx*4-0x8]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDI, {
            rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, -3999));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803bc8d61f0ffff     REX.W addq rdi,[rbp+rcx*4-0xf9f]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4803bc8d61f0ffff     REX.W addq rdi,[rbp+rcx*4-0xf9f]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, 12));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883448d0c0c         REX.W addq [rbp+rcx*4+0xc],0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883448d0c0c         REX.W addq [rbp+rcx*4+0xc],0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.bswapl(RAX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc8                 bswapl rax".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc8                 bswapl rax\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.bswapl(R8);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"410fc8               bswapl r8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"410fc8               bswapl r8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.bswapq(RDI);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fcf               REX.W bswapq rdi".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fcf               REX.W bswapq rdi\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.bsrl(RAX, R15);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"410fbdc7             bsrl rax,r15".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"410fbdc7             bsrl rax,r15\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.bsrl_operand(R9, {
            rt::local!(v = Operand::construct_with_scale(RCX, ScaleFactor::Times8, 91919));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440fbd0ccd0f670100   bsrl r9,[rcx*8+0x1670f]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440fbd0ccd0f670100   bsrl r9,[rcx*8+0x1670f]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.nop();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"90                   nop".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"90                   nop\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Immediate>(RBX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883c30c             REX.W addq rbx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883c30c             REX.W addq rbx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andq_register::<Immediate>(RDX, Immediate::new(3));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883e203             REX.W andq rdx,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883e203             REX.W andq rdx,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4823542404           REX.W andq rdx,[rsp+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4823542404           REX.W andq rdx,[rsp+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Register, Immediate>(RDX, Immediate::new(3));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883fa03             REX.W cmpq rdx,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883fa03             REX.W cmpq rdx,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"483b542404           REX.W cmpq rdx,[rsp+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"483b542404           REX.W cmpq rdx,[rsp+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times4, 0));
                *v
            },
            Immediate::new(1000),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48817c8d00e8030000   REX.W cmpq [rbp+rcx*4+0x0],0x3e8".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"48817c8d00e8030000   REX.W cmpq [rbp+rcx*4+0x0],0x3e8\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpb_operand(RBX, {
            rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times2, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"3a5c4d00             cmpb bl,[rbp+rcx*2+0x0]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"3a5c4d00             cmpb bl,[rbp+rcx*2+0x0]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpb_operand_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBP, RCX, ScaleFactor::Times2, 0));
                *v
            },
            RBX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"385c4d00             cmpb [rbp+rcx*2+0x0],bl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"385c4d00             cmpb [rbp+rcx*2+0x0],bl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.orq_register::<Immediate>(RDX, Immediate::new(3));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883ca03             REX.W orq rdx,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883ca03             REX.W orq rdx,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.xorq_register::<Immediate>(RDX, Immediate::new(3));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883f203             REX.W xorq rdx,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883f203             REX.W xorq rdx,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.nop();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"90                   nop".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"90                   nop\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cpuid();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fa2                 cpuid".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fa2                 cpuid\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxbl_operand(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fbe11               movsxbl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fbe11               movsxbl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxbq(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbe11             REX.W movsxbq rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbe11             REX.W movsxbq rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxwl_operand(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fbf11               movsxwl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fbf11               movsxwl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxwq(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbf11             REX.W movsxwq rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbf11             REX.W movsxwq rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxbl::<Operand>(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb611               movzxbl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb611               movzxbl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxwl(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb711               movzxwl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb711               movzxwl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxbq(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb611               movzxbl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb611               movzxbl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxwq::<Operand>(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb711               movzxwl rdx,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb711               movzxwl rdx,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_ps_register(RDX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fafd1             REX.W imulq rdx,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fafd1             REX.W imulq rdx,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shld(RDX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fa5ca             REX.W shld rdx,rcx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fa5ca             REX.W shld rdx,rcx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shrd(RDX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fadca             REX.W shrd rdx,rcx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fadca             REX.W shrd rdx,rcx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq(
            {
                rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
                *v
            },
            Immediate::new(1),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1648764           REX.W shlq [rdi+rax*4+0x64],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1648764           REX.W shlq [rdi+rax*4+0x64],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq(
            {
                rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
                *v
            },
            Immediate::new(6),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c164876406         REX.W shlq [rdi+rax*4+0x64],6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c164876406         REX.W shlq [rdi+rax*4+0x64],6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq(
            {
                rt::local!(v = Operand::construct(R15, 0));
                *v
            },
            Immediate::new(1),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"49d127               REX.W shlq [r15],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"49d127               REX.W shlq [r15],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq(
            {
                rt::local!(v = Operand::construct(R15, 0));
                *v
            },
            Immediate::new(6),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"49c12706             REX.W shlq [r15],6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"49c12706             REX.W shlq [r15],6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_cl({
            rt::local!(v = Operand::construct(R15, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"49d327               REX.W shlq [r15],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"49d327               REX.W shlq [r15],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_cl({
            rt::local!(v = Operand::construct(R15, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"49d327               REX.W shlq [r15],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"49d327               REX.W shlq [r15],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_cl({
            rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d3648764           REX.W shlq [rdi+rax*4+0x64],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d3648764           REX.W shlq [rdi+rax*4+0x64],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_cl({
            rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d3648764           REX.W shlq [rdi+rax*4+0x64],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d3648764           REX.W shlq [rdi+rax*4+0x64],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_register(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1e2               REX.W shlq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1e2               REX.W shlq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_register(RDX, Immediate::new(6));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1e206             REX.W shlq rdx,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1e206             REX.W shlq rdx,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll(
            {
                rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
                *v
            },
            Immediate::new(1),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d1648764             shll [rdi+rax*4+0x64],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d1648764             shll [rdi+rax*4+0x64],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll(
            {
                rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
                *v
            },
            Immediate::new(6),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c164876406           shll [rdi+rax*4+0x64],6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c164876406           shll [rdi+rax*4+0x64],6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll(
            {
                rt::local!(v = Operand::construct(R15, 0));
                *v
            },
            Immediate::new(1),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"41d127               shll [r15],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"41d127               shll [r15],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll(
            {
                rt::local!(v = Operand::construct(R15, 0));
                *v
            },
            Immediate::new(6),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"41c12706             shll [r15],6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"41c12706             shll [r15],6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_cl({
            rt::local!(v = Operand::construct(R15, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"41d327               shll [r15],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"41d327               shll [r15],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_cl({
            rt::local!(v = Operand::construct(R15, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"41d327               shll [r15],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"41d327               shll [r15],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_cl({
            rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d3648764             shll [rdi+rax*4+0x64],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d3648764             shll [rdi+rax*4+0x64],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_cl({
            rt::local!(v = Operand::construct_with_index(RDI, RAX, ScaleFactor::Times4, 100));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d3648764             shll [rdi+rax*4+0x64],cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d3648764             shll [rdi+rax*4+0x64],cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_register(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d1e2                 shll rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d1e2                 shll rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shll_register(RDX, Immediate::new(6));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c1e206               shll rdx,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c1e206               shll rdx,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btq(
            {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            },
            RCX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fa30a             REX.W bt [rdx],rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fa30a             REX.W bt [rdx],rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btq_register(R11, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"490fa3cb             REX.W bt r11,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"490fa3cb             REX.W bt r11,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btl(RAX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fa3c8               bt rax,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fa3c8               bt rax,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btsq(
            {
                rt::local!(v = Operand::construct(RDX, 0));
                *v
            },
            RCX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fab0a             REX.W bts [rdx],rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fab0a             REX.W bts [rdx],rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btsq(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 0));
                *v
            },
            RCX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fab0c8b           REX.W bts [rbx+rcx*4],rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fab0c8b           REX.W bts [rbx+rcx*4],rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btsl(RAX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fabc8               bts rax,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fabc8               bts rax,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btsq_register(RCX, Immediate::new(13));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbae90d           REX.W bts rcx,13".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbae90d           REX.W bts rcx,13\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.btrq(RCX, Immediate::new(13));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbaf10d           REX.W btr rcx,13".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbaf10d           REX.W btr rcx,13\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_immediate(Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"6a0c                 push 0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"6a0c                 push 0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_immediate(Immediate::new(23456));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"68a05b0000           push 0x5ba0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"68a05b0000           push 0x5ba0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq(RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"51                   push rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"51                   push rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq(RSI);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"56                   push rsi".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"56                   push rsi\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_operand({
            rt::local!(v = Operand::construct(RBP, StandardFrameConstants::FUNCTION_OFFSET));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ff75f0               push [rbp-0x10]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ff75f0               push [rbp-0x10]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ff348b               push [rbx+rcx*4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ff348b               push [rbx+rcx*4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ff348b               push [rbx+rcx*4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ff348b               push [rbx+rcx*4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ffb48b10270000       push [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ffb48b10270000       push [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.popq(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"5a                   pop rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"5a                   pop rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.popq(RAX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"58                   pop rax".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"58                   pop rax\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.popq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"8f048b               pop [rbx+rcx*4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"8f048b               pop [rbx+rcx*4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 16));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803542410           REX.W addq rdx,[rsp+0x10]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803542410           REX.W addq rdx,[rsp+0x10]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Register>(RDX, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4803d1               REX.W addq rdx,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4803d1               REX.W addq rdx,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movb(RDX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"8a11                 movb dl,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"8a11                 movb dl,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movb_immediate(RCX, Immediate::new(6));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"b106                 movb cl,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"b106                 movb cl,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movb_operand(
            {
                rt::local!(v = Operand::construct(RSP, 16));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"88542410             movb [rsp+0x10],dl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"88542410             movb [rsp+0x10],dl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movw_operand(
            {
                rt::local!(v = Operand::construct(RSP, 16));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"6689542410           movw [rsp+0x10],rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"6689542410           movw [rsp+0x10],rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.nop();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"90                   nop".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"90                   nop\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxwq(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbf54240c         REX.W movsxwq rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbf54240c         REX.W movsxwq rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxbq(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fbe54240c         REX.W movsxbq rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fbe54240c         REX.W movsxbq rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsxlq_operand(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"486354240c           REX.W movsxlq rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"486354240c           REX.W movsxlq rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxwq::<Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb754240c           movzxwl rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb754240c           movzxwl rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movzxbq(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fb654240c           movzxbl rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fb654240c           movzxbl rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.nop();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"90                   nop".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"90                   nop\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movq::<Register, Immediate>(RDX, Immediate::new(1234567));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c7c287d61200       REX.W movq rdx,0x12d687".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c7c287d61200       REX.W movq rdx,0x12d687\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"488b54240c           REX.W movq rdx,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"488b54240c           REX.W movq rdx,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movq::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12345),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c7848b1027000039300000 REX.W movq [rbx+rcx*4+0x2710],0x3039".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"48c7848b1027000039300000 REX.W movq [rbx+rcx*4+0x2710],0x3039\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movq::<Operand, Register>(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4889948b10270000     REX.W movq [rbx+rcx*4+0x2710],rdx".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4889948b10270000     REX.W movq [rbx+rcx*4+0x2710],rdx\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.nop();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"90                   nop".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"90                   nop\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.decb(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"feca                 decb dl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"feca                 decb dl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.decb_operand({
            rt::local!(v = Operand::construct(RAX, 10));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"fe480a               decb [rax+0xa]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"fe480a               decb [rax+0xa]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.decb_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"fe8c8b10270000       decb [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"fe8c8b10270000       decb [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.decq(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48ffca               REX.W decq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48ffca               REX.W decq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cdq();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"99                   cdql".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"99                   cdql\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.repstosl();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3ab                 rep stosl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3ab                 rep stosl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.repstosq();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f348ab               REX.W rep stosq".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f348ab               REX.W rep stosq\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.idivq(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f7fa               REX.W idivq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f7fa               REX.W idivq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.mull(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f7e2                 mull rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f7e2                 mull rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.mulq(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f7e2               REX.W mulq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f7e2               REX.W mulq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negb(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f6da                 negb rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f6da                 negb rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negb(R10);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"41f6da               negb r10".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"41f6da               negb r10\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negw(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66f7da               negw rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66f7da               negw rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negl(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f7da                 negl rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f7da                 negl rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negq(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f7da               REX.W negq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f7da               REX.W negq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negb_operand({
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f65c240c             negb [rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f65c240c             negb [rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negw_operand({
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66f75c240c           negw [rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66f75c240c           negw [rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negl_operand({
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f75c240c             negl [rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f75c240c             negl [rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.negb_operand({
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f65c240c             negb [rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f65c240c             negb [rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.notq_register(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f7d2               REX.W notq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f7d2               REX.W notq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.testq::<Operand, Register>(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4885948b10270000     REX.W testq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4885948b10270000     REX.W testq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f7ac8b10270000     REX.W imulq [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f7ac8b10270000     REX.W imulq [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        let mut imul_rip = Label::new();
        t.assm.bind(imul_rip.p());
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq(Operand::new(imul_rip.p(), 0));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f72df9ffffff       REX.W imulq [rip+0xfffffff9]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f72df9ffffff       REX.W imulq [rip+0xfffffff9]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq({
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f729               REX.W imulq [rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f729               REX.W imulq [rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f72c24             REX.W imulq [rsp]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f72c24             REX.W imulq [rsp]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq({
            rt::local!(v = Operand::construct_with_index(RCX, RDI, ScaleFactor::Times1, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f72c39             REX.W imulq [rcx+rdi*1]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f72c39             REX.W imulq [rcx+rdi*1]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq({
            rt::local!(v = Operand::construct_with_scale(RDI, ScaleFactor::Times2, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48f72c7d00000000     REX.W imulq [rdi*2+0x0]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48f72c7d00000000     REX.W imulq [rdi*2+0x0]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps_register(RDX, RCX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"486bd10c             REX.W imulq rdx,rcx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"486bd10c             REX.W imulq rdx,rcx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps_register(RDX, RCX, Immediate::new(1000));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4869d1e8030000       REX.W imulq rdx,rcx,0x3e8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4869d1e8030000       REX.W imulq rdx,rcx,0x3e8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_ps(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480faf948b10270000   REX.W imulq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"480faf948b10270000   REX.W imulq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps(
            RDX,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"486b948b102700000c   REX.W imulq rdx,[rbx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"486b948b102700000c   REX.W imulq rdx,[rbx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps(
            RDX,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(1000),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4869948b10270000e8030000 REX.W imulq rdx,[rbx+rcx*4+0x2710],0x3e8".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4869948b10270000e8030000 REX.W imulq rdx,[rbx+rcx*4+0x2710],0x3e8\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.imull_register_with_2_ps_register(R15, RCX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"446bf90c             imull r15,rcx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"446bf90c             imull r15,rcx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imull_register_with_2_ps_register(R15, RCX, Immediate::new(1000));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4469f9e8030000       imull r15,rcx,0x3e8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4469f9e8030000       imull r15,rcx,0x3e8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imull_register_with_ps(R15, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440fafbc8b10270000   imull r15,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440fafbc8b10270000   imull r15,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imull_register_with_2_ps(
            R15,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"446bbc8b102700000c   imull r15,[rbx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"446bbc8b102700000c   imull r15,[rbx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.imull_register_with_2_ps(
            R15,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(1000),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4469bc8b10270000e8030000 imull r15,[rbx+rcx*4+0x2710],0x3e8".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4469bc8b10270000e8030000 imull r15,[rbx+rcx*4+0x2710],0x3e8\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.incq::<Register>(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48ffc2               REX.W incq rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48ffc2               REX.W incq rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.incq::<Operand>({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48ff848b10270000     REX.W incq [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48ff848b10270000     REX.W incq [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pushq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ffb48b10270000       push [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ffb48b10270000       push [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.popq_operand({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"8f848b10270000       pop [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"8f848b10270000       pop [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.jmp_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            false,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ffa48b10270000       jmp [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ffa48b10270000       jmp [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.leaq(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"488d948b10270000     REX.W leaq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"488d948b10270000     REX.W leaq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.orq_register::<Immediate>(RDX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881ca39300000       REX.W orq rdx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881ca39300000       REX.W orq rdx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.orq_register::<Operand>(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480b948b10270000     REX.W orq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"480b948b10270000     REX.W orq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.rclq(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1d2               REX.W rclq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1d2               REX.W rclq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.rclq(RDX, Immediate::new(7));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1d207             REX.W rclq rdx,7".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1d207             REX.W rclq rdx,7\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.rcrq(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1da               REX.W rcrq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1da               REX.W rcrq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.rcrq(RDX, Immediate::new(7));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1da07             REX.W rcrq rdx,7".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1da07             REX.W rcrq rdx,7\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.sarq_register(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1fa               REX.W sarq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1fa               REX.W sarq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.sarq_register(RDX, Immediate::new(6));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1fa06             REX.W sarq rdx,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1fa06             REX.W sarq rdx,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.sarq_cl_register(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d3fa               REX.W sarq rdx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d3fa               REX.W sarq rdx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.sbbq_register(RDX, RBX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"481bd3               REX.W sbbq rdx,rbx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"481bd3               REX.W sbbq rdx,rbx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shld(RDX, RBX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fa5da             REX.W shld rdx,rbx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fa5da             REX.W shld rdx,rbx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_register(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1e2               REX.W shlq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1e2               REX.W shlq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_register(RDX, Immediate::new(6));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1e206             REX.W shlq rdx,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1e206             REX.W shlq rdx,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shlq_cl_register(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d3e2               REX.W shlq rdx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d3e2               REX.W shlq rdx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shrd(RDX, RBX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480fadda             REX.W shrd rdx,rbx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480fadda             REX.W shrd rdx,rbx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shrq_register(RDX, Immediate::new(1));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d1ea               REX.W shrq rdx,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d1ea               REX.W shrq rdx,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shrq_register(RDX, Immediate::new(7));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48c1ea07             REX.W shrq rdx,7".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48c1ea07             REX.W shrq rdx,7\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shrq_cl_register(RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"48d3ea               REX.W shrq rdx,cl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"48d3ea               REX.W shrq rdx,cl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Immediate>(RBX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883c30c             REX.W addq rbx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883c30c             REX.W addq rbx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct_with_index(RDX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883848a102700000c   REX.W addq [rdx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4883848a102700000c   REX.W addq [rdx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.andq_register::<Immediate>(RBX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881e339300000       REX.W andq rbx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881e339300000       REX.W andq rbx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Register, Immediate>(RBX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881fb39300000       REX.W cmpq rbx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881fb39300000       REX.W cmpq rbx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Register, Immediate>(RBX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883fb0c             REX.W cmpq rbx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883fb0c             REX.W cmpq rbx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpq::<Operand, Immediate>(
            {
                rt::local!(v = Operand::construct_with_index(RDX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883bc8a102700000c   REX.W cmpq [rdx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4883bc8a102700000c   REX.W cmpq [rdx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpb(RAX, Immediate::new(100));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"3c64                 cmpb al,0x64".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"3c64                 cmpb al,0x64\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.orq_register::<Immediate>(RBX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881cb39300000       REX.W orq rbx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881cb39300000       REX.W orq rbx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.subq_ps::<Register, Immediate>(RBX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883eb0c             REX.W subq rbx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883eb0c             REX.W subq rbx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.subq(
            {
                rt::local!(v = Operand::construct_with_index(RDX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            Immediate::new(12),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883ac8a102700000c   REX.W subq [rdx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"4883ac8a102700000c   REX.W subq [rdx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.subb(RAX, Immediate::new(128));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"2c80                 subb al,0x80".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"2c80                 subb al,0x80\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.xorq_register::<Immediate>(RBX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881f339300000       REX.W xorq rbx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881f339300000       REX.W xorq rbx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps_register(RDX, RCX, Immediate::new(12));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"486bd10c             REX.W imulq rdx,rcx,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"486bd10c             REX.W imulq rdx,rcx,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.imulq_register_with_2_ps_register(RDX, RCX, Immediate::new(1000));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4869d1e8030000       REX.W imulq rdx,rcx,0x3e8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4869d1e8030000       REX.W imulq rdx,rcx,0x3e8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cld();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"fc                   cldl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"fc                   cldl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.subq_ps::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"482b948b10270000     REX.W subq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"482b948b10270000     REX.W subq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.subq_ps::<Register, Register>(RDX, RBX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"482bd3               REX.W subq rdx,rbx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"482bd3               REX.W subq rdx,rbx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.testq_register::<Immediate>(RDX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66f7c23930           testw rdx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66f7c23930           testw rdx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.testq::<Operand, Register>(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times8, 10000));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"488594cb10270000     REX.W testq rdx,[rbx+rcx*8+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"488594cb10270000     REX.W testq rdx,[rbx+rcx*8+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.testb_operand_register(
            {
                rt::local!(v = Operand::construct_with_index(RCX, RBX, ScaleFactor::Times2, 1000));
                *v
            },
            RDX,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"849459e8030000       testb dl,[rcx+rbx*2+0x3e8]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"849459e8030000       testb dl,[rcx+rbx*2+0x3e8]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.testb_operand(
            {
                rt::local!(v = Operand::construct(RAX, -20));
                *v
            },
            Immediate::new(0x9A),
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f640ec9a             testb [rax-0x14],0x9a".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f640ec9a             testb [rax-0x14],0x9a\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.xorq_register::<Immediate>(RDX, Immediate::new(12345));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881f239300000       REX.W xorq rdx,0x3039".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881f239300000       REX.W xorq rdx,0x3039\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.xorq::<Register, Operand>(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times8, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"483394cb10270000     REX.W xorq rdx,[rbx+rcx*8+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"483394cb10270000     REX.W xorq rdx,[rbx+rcx*8+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.hlt();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f4                   hltl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f4                   hltl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.int3();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"cc                   int3l".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"cc                   int3l\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ret(0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c3                   retl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c3                   retl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ret(8);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c20800               ret 0x8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c20800               ret 0x8\" == t.InstructionDecode()");
        // 0xD9 instructions
        t.m().prev_offset = t.pc_offset();
        t.assm.fld(1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9c1                 fld st1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9c1                 fld st1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fld1();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9e8                 fld1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9e8                 fld1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fldz();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9ee                 fldz".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9ee                 fldz\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fldpi();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9eb                 fldpi".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9eb                 fldpi\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fabs();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9e1                 fabs".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9e1                 fabs\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fchs();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9e0                 fchs".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9e0                 fchs\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fprem();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9f8                 fprem".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9f8                 fprem\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fprem1();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9f5                 fprem1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9f5                 fprem1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fincstp();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9f7                 fincstp".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9f7                 fincstp\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ftst();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9e4                 ftst".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9e4                 ftst\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fxch(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9cb                 fxch st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9cb                 fxch st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fld_s({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9848b10270000       fld_s [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9848b10270000       fld_s [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fstp_s({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d99c8b10270000       fstp_s [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d99c8b10270000       fstp_s [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ffree(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ddc3                 ffree st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ddc3                 ffree st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fld_d({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dd848b10270000       fld_d [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dd848b10270000       fld_d [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fstp_d({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dd9c8b10270000       fstp_d [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dd9c8b10270000       fstp_d [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fild_s({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"db848b10270000       fild_s [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"db848b10270000       fild_s [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fistp_s({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"db9c8b10270000       fistp_s [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"db9c8b10270000       fistp_s [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fild_d({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dfac8b10270000       fild_d [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dfac8b10270000       fild_d [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fistp_d({
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dfbc8b10270000       fistp_d [rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dfbc8b10270000       fistp_d [rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fnstsw_ax();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dfe0                 fnstsw_ax".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dfe0                 fnstsw_ax\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.stmxcsr({
            rt::local!(v = Operand::construct(RSP, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fae1c24             stmxcsr [rsp]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fae1c24             stmxcsr [rsp]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fadd(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dcc3                 fadd st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dcc3                 fadd st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fsub(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dceb                 fsub st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dceb                 fsub st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fmul(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dccb                 fmul st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dccb                 fmul st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fdiv(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dcfb                 fdiv st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dcfb                 fdiv st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.faddp(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dec3                 faddp st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dec3                 faddp st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fsubp(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"deeb                 fsubp st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"deeb                 fsubp st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fmulp(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"decb                 fmulp st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"decb                 fmulp st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fdivp(3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"defb                 fdivp st3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"defb                 fdivp st3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fcompp();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"ded9                 fcompp".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"ded9                 fcompp\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fwait();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"9b                   fwaitl".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"9b                   fwaitl\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.frndint();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"d9fc                 frndint".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"d9fc                 frndint\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.fninit();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"dbe3                 fninit".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"dbe3                 fninit\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Overflow, RAX, {
            rt::local!(v = Operand::construct(RAX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4000             REX.W cmovoq rax,[rax]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4000             REX.W cmovoq rax,[rax]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::NoOverflow, RAX, {
            rt::local!(v = Operand::construct(RAX, 1));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f414001           REX.W cmovnoq rax,[rax+0x1]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f414001           REX.W cmovnoq rax,[rax+0x1]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Below, RAX, {
            rt::local!(v = Operand::construct(RAX, 2));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f424002           REX.W cmovcq rax,[rax+0x2]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f424002           REX.W cmovcq rax,[rax+0x2]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::AboveEqual, RAX, {
            rt::local!(v = Operand::construct(RAX, 3));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f434003           REX.W cmovncq rax,[rax+0x3]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f434003           REX.W cmovncq rax,[rax+0x3]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Equal, RAX, {
            rt::local!(v = Operand::construct(RBX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4403             REX.W cmovzq rax,[rbx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4403             REX.W cmovzq rax,[rbx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::NotEqual, RAX, {
            rt::local!(v = Operand::construct(RBX, 1));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f454301           REX.W cmovnzq rax,[rbx+0x1]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f454301           REX.W cmovnzq rax,[rbx+0x1]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::BelowEqual, RAX, {
            rt::local!(v = Operand::construct(RBX, 2));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f464302           REX.W cmovnaq rax,[rbx+0x2]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f464302           REX.W cmovnaq rax,[rbx+0x2]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Above, RAX, {
            rt::local!(v = Operand::construct(RBX, 3));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f474303           REX.W cmovaq rax,[rbx+0x3]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f474303           REX.W cmovaq rax,[rbx+0x3]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::SIGN, RAX, {
            rt::local!(v = Operand::construct(RCX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4801             REX.W cmovsq rax,[rcx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4801             REX.W cmovsq rax,[rcx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::NOT_SIGN, RAX, {
            rt::local!(v = Operand::construct(RCX, 1));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f494101           REX.W cmovnsq rax,[rcx+0x1]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f494101           REX.W cmovnsq rax,[rcx+0x1]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::ParityEven, RAX, {
            rt::local!(v = Operand::construct(RCX, 2));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4a4102           REX.W cmovpeq rax,[rcx+0x2]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4a4102           REX.W cmovpeq rax,[rcx+0x2]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::ParityOdd, RAX, {
            rt::local!(v = Operand::construct(RCX, 3));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4b4103           REX.W cmovpoq rax,[rcx+0x3]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4b4103           REX.W cmovpoq rax,[rcx+0x3]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Less, RAX, {
            rt::local!(v = Operand::construct(RDX, 0));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4c02             REX.W cmovlq rax,[rdx]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4c02             REX.W cmovlq rax,[rdx]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::GreaterEqual, RAX, {
            rt::local!(v = Operand::construct(RDX, 1));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4d4201           REX.W cmovgeq rax,[rdx+0x1]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4d4201           REX.W cmovgeq rax,[rdx+0x1]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::LessEqual, RAX, {
            rt::local!(v = Operand::construct(RDX, 2));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4e4202           REX.W cmovleq rax,[rdx+0x2]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4e4202           REX.W cmovleq rax,[rdx+0x2]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmovq_operand(Condition::Greater, RAX, {
            rt::local!(v = Operand::construct(RDX, 3));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"480f4f4203           REX.W cmovgq rax,[rdx+0x3]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"480f4f4203           REX.W cmovgq rax,[rdx+0x3]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpb(R8, Immediate::new(3));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4180f803             cmpb r8l,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4180f803             cmpb r8l,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpw_register(RDX, Immediate::new(0x810));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"6681fa1008           cmpw rdx,0x810".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"6681fa1008           cmpw rdx,0x810\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andb(R10, Immediate::new(8));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4180e208             andb r10l,0x8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4180e208             andb r10l,0x8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andl_register::<Immediate>(R9, Immediate::new(0x3fff));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4181e1ff3f0000       andl r9,0x3fff".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4181e1ff3f0000       andl r9,0x3fff\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.andl_register::<Immediate>(R11, Immediate::new(0xf));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4183e30f             andl r11,0xf".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4183e30f             andl r11,0xf\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Immediate>(RSP, Immediate::new(0x18));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4883c418             REX.W addq rsp,0x18".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4883c418             REX.W addq rsp,0x18\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.addq::<Register, Immediate>(RCX, Immediate::new(0xcd));
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"4881c1cd000000       REX.W addq rcx,0xcd".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"4881c1cd000000       REX.W addq rcx,0xcd\" == t.InstructionDecode()");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutput".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 433)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 433), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 433), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputTest>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputTest>::new_disasm_x64_test_disasm_x64_check_output_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_TEST_VTABLE));
        // Tests that compares the checks the disassembly output with an expected
        // string.
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputTestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputTestVtable {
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

/// This compares just the disassemble instruction (without the hex).
/// Requires a |std::string actual| to be in scope.
/// Hard coded offset of 21, the hex part is 20 bytes, plus a space. If and when
/// the padding changes, this should be adjusted.
pub const HEX_OFFSET: i32 = 21;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSETest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSETest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSETest {
    pub unsafe fn test_body(&self) {
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttss2si(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30f2c948b10270000   cvttss2sil rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f30f2c948b10270000   cvttss2sil rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttss2si_xmm_register(RDX, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30f2cd1             cvttss2sil rdx,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f30f2cd1             cvttss2sil rdx,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtqsi2ss(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f2a8c8b10270000 REX.W cvtsi2ss xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f3480f2a8c8b10270000 REX.W cvtsi2ss xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtqsi2ss_register(XMM1, RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f2aca           REX.W cvtsi2ss xmm1,rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3480f2aca           REX.W cvtsi2ss xmm1,rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttps2dq_xmm_register(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f5bc1           REX.W cvttps2dq xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3480f5bc1           REX.W cvttps2dq xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttps2dq(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f5b848b10270000 REX.W cvttps2dq xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f3480f5b848b10270000 REX.W cvttps2dq xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movaps(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f28c1               movaps xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f28c1               movaps xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movaps_operand(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f28848b10270000     movaps xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f28848b10270000     movaps xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqa_xmm_register(XMM0, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f6f44240c       REX.W movdqa xmm0,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66480f6f44240c       REX.W movdqa xmm0,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqa(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f7f44240c       REX.W movdqa [rsp+0xc],xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66480f7f44240c       REX.W movdqa [rsp+0xc],xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqu_xmm_register(XMM0, {
            rt::local!(v = Operand::construct(RSP, 12));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f6f44240c       REX.W movdqu xmm0,[rsp+0xc]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3480f6f44240c       REX.W movdqu xmm0,[rsp+0xc]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqu(
            {
                rt::local!(v = Operand::construct(RSP, 12));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f7f44240c       REX.W movdqu [rsp+0xc],xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3480f7f44240c       REX.W movdqu [rsp+0xc],xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqu_2_xmm_registers(XMM1, XMM0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3480f6fc8           REX.W movdqu xmm1,xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3480f6fc8           REX.W movdqu xmm1,xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movhlps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f12e9               movhlps xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f12e9               movhlps xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movlps(XMM8, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440f12848b10270000   movlps xmm8,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440f12848b10270000   movlps xmm8,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movlps_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM9,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440f138c8b10270000   movlps [rbx+rcx*4+0x2710],xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440f138c8b10270000   movlps [rbx+rcx*4+0x2710],xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movlhps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f16e9               movlhps xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f16e9               movlhps xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movhps(XMM8, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440f16848b10270000   movhps xmm8,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440f16848b10270000   movhps xmm8,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movhps_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM9,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"440f178c8b10270000   movhps [rbx+rcx*4+0x2710],xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"440f178c8b10270000   movhps [rbx+rcx*4+0x2710],xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shufps(XMM0, XMM9, 0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"410fc6c100           shufps xmm0,xmm9,0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"410fc6c100           shufps xmm0,xmm9,0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.shufps(XMM7, XMM10, 0xff);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"410fc6faff           shufps xmm7,xmm10,255".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"410fc6faff           shufps xmm7,xmm10,255\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqss(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30fc2c100           cmpeqss xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f30fc2c100           cmpeqss xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqsd(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20fc2c100           cmpeqsd xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20fc2c100           cmpeqsd xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomiss(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f2ec1               ucomiss xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f2ec1               ucomiss xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomiss_operand(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f2e848b10270000     ucomiss xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0f2e848b10270000     ucomiss xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movmskps(RDX, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"410f50d1             movmskps rdx,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"410f50d1             movmskps rdx,xmm9\" == t.InstructionDecode()");
        rt::scoped!(string, exp = string::new());
        exp.assign_str_2(c"unpcklps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.unpcklps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"unpcklps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.unpcklps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andnps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andnps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andnps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andnps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"orps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.orps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"orps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.orps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"xorps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.xorps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"xorps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.xorps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"rsqrtps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.rsqrtps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"rsqrtps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.rsqrtps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"rcpps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.rcpps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"rcpps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.rcpps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtps2pd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2pd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtps2pd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2pd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtdq2ps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtdq2ps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtdq2ps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtdq2ps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtss2sd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtss2sd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtss2sd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtss2sd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_sse_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSE".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 867)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 867), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 867), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSETest>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSETest>::new_disasm_x64_test_disasm_x64_check_output_sse_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSETest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSETestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSETest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSETestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSETestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputSSE2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSE2Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSE2Test {
    pub unsafe fn test_body(&self) {
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        rt::scoped!(string, exp = string::new());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtdq2pd(XMM3, XMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30fe6dc             cvtdq2pd xmm3,xmm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f30fe6dc             cvtdq2pd xmm3,xmm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttsd2si(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f2c948b10270000   cvttsd2sil rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f20f2c948b10270000   cvttsd2sil rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttsd2si_xmm_register(RDX, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f2cd1             cvttsd2sil rdx,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f2cd1             cvttsd2sil rdx,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttsd2siq(RDX, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2480f2cd1           REX.W cvttsd2siq rdx,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f2480f2cd1           REX.W cvttsd2siq rdx,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttsd2siq_operand(RDX, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2480f2c948b10270000 REX.W cvttsd2siq rdx,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f2480f2c948b10270000 REX.W cvttsd2siq rdx,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtlsi2sd(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f2a8c8b10270000   cvtsi2sd xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f20f2a8c8b10270000   cvtsi2sd xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtlsi2sd_register(XMM1, RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f2aca             cvtsi2sd xmm1,rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f2aca             cvtsi2sd xmm1,rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtqsi2sd(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2480f2a8c8b10270000 REX.W cvtsi2sd xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f2480f2a8c8b10270000 REX.W cvtsi2sd xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtqsi2sd_register(XMM1, RDX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2480f2aca           REX.W cvtsi2sd xmm1,rdx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f2480f2aca           REX.W cvtsi2sd xmm1,rdx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtss2sd(XMM1, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3410f5ac9           cvtss2sd xmm1,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3410f5ac9           cvtss2sd xmm1,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtss2sd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30f5a8c8b10270000   cvtss2sd xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f30f5a8c8b10270000   cvtss2sd xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtsd2si(RDX, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2410f2dd1           cvtsd2sil rdx,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f2410f2dd1           cvtsd2sil rdx,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtsd2siq(RDX, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2490f2dd1           REX.W cvtsd2siq rdx,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f2490f2dd1           REX.W cvtsd2siq rdx,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsd_xmm_register_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f108c8b10270000   movsd xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f108c8b10270000   movsd xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movsd(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f118c8b10270000   movsd [rbx+rcx*4+0x2710],xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f118c8b10270000   movsd [rbx+rcx*4+0x2710],xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movupd(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f10848b10270000   movupd xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f10848b10270000   movupd xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movupd_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f11848b10270000   movupd [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f11848b10270000   movupd [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqa_xmm_register(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f6f848b10270000 REX.W movdqa xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"66480f6f848b10270000 REX.W movdqa xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqa(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f7f848b10270000 REX.W movdqa [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"66480f7f848b10270000 REX.W movdqa [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movdqa_2_xmm_registers(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f7fc8           REX.W movdqa xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66480f7fc8           REX.W movdqa xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomisd(XMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f2ec1             ucomisd xmm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f2ec1             ucomisd xmm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomisd_operand(XMM8, {
            rt::local!(v = Operand::construct_with_index(RBX, RDX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f2e849310270000 ucomisd xmm8,[rbx+rdx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"66440f2e849310270000 ucomisd xmm8,[rbx+rdx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpltsd(XMM3, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f2410fc2db01         cmpltsd xmm3,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f2410fc2db01         cmpltsd xmm3,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movmskpd(RDX, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66410f50d1           movmskpd rdx,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66410f50d1           movmskpd rdx,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovmskb(RDX, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66410fd7d1           pmovmskb r9,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66410fd7d1           pmovmskb r9,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqd(XMM1, XMM0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f76c8             pcmpeqd xmm1,xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f76c8             pcmpeqd xmm1,xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckldq(XMM1, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66410f62cb           punpckldq xmm1,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66410f62cb           punpckldq xmm1,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckldq_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f626a04           punpckldq xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f626a04           punpckldq xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhdq(XMM8, XMM15);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66450f6ac7           punpckhdq xmm8,xmm15".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66450f6ac7           punpckhdq xmm8,xmm15\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pshuflw(XMM2, XMM4, 3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f70d403           pshuflw xmm2,xmm4,3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f70d403           pshuflw xmm2,xmm4,3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pshuflw_operand(
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            0xff,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f70948b10270000ff pshuflw xmm2,[rbx+rcx*4+0x2710],255".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f20f70948b10270000ff pshuflw xmm2,[rbx+rcx*4+0x2710],255\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.pshufhw(XMM1, XMM9, 6);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f3410f70c906         pshufhw xmm1,xmm9,6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f3410f70c906         pshufhw xmm1,xmm9,6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pshufhw_operand(
            XMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            0xff,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30f708c8b10270000ff pshufhw xmm1,[rbx+rcx*4+0x2710],255".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"f30f708c8b10270000ff pshufhw xmm1,[rbx+rcx*4+0x2710],255\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrw(XMM2, RCX, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc4d101           pinsrw xmm2,rcx,0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc4d101           pinsrw xmm2,rcx,0x1\" == t.InstructionDecode()");
        exp.assign_str_2(c"andpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andnpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andnpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"andnpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.andnpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"orpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.orpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"orpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.orpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"xorpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.xorpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"xorpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.xorpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklbw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklbw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklbw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklbw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklwd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklwd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklwd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklwd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckldq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckldq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckldq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckldq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packsswb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packsswb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packsswb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packsswb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packuswb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packuswb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packuswb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packuswb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhbw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhbw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhbw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhbw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhwd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhwd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhwd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhwd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhdq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhdq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhdq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhdq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packssdw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packssdw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packssdw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packssdw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklqdq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklqdq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpcklqdq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpcklqdq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhqdq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhqdq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"punpckhqdq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.punpckhqdq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmullw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmullw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmullw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmullw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubusb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubusb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubusb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubusb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubusw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubusw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubusw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubusw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminub xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminub(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminub xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminub_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pand xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pand(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pand xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pand_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddusb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddusb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddusb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddusb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddusw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddusw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddusw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddusw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxub xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxub(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxub xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxub_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pandn xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pandn(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pandn xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pandn_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pavgb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pavgb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pavgb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pavgb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pavgw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pavgw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pavgw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pavgw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhuw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhuw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhuw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhuw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubsb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubsb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubsb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubsb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubsw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubsw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubsw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubsw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"por xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.por(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"por xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.por_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddsb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddsb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddsb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddsb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddsw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddsw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddsw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddsw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pxor xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pxor(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pxor xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pxor_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmuludq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuludq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmuludq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuludq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaddwd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaddwd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaddwd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaddwd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psubq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psubq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddb xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddb(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddb xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddb_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"paddd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.paddd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrld xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrld(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrld xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrld_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psraw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psraw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psraw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psraw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrad xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrad(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrad xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrad_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllw xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllw(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllw xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllw_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pslld xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pslld(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pslld xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pslld_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"ucomisd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomisd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"ucomisd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.ucomisd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtpd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtpd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtpd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtpd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtpd2ps xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtpd2ps(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtpd2ps xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtpd2ps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtps2dq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2dq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtps2dq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2dq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvttpd2dq xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttpd2dq(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvttpd2dq xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvttpd2dq_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"sqrtsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.sqrtsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"addsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.addsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"mulsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.mulsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtsd2ss xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtsd2ss(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"cvtsd2ss xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtsd2ss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"subsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.subsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"minsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.minsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"divsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.divsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxsd xmm1,xmm0".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxsd(XMM1, XMM0);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"maxsd xmm1,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.maxsd_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlw xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlw_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrld xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrld_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrlq xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrlq_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psraw xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psraw_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psrad xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psrad_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllw xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllw_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pslld xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pslld_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psllq xmm3,35".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psllq_u8(XMM3, 0xA3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_sse2_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSE2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 933)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 933), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 933), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE2Test>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSE2Test>::new_disasm_x64_test_disasm_x64_check_output_sse2_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSE2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSE2TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE2_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSE2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSE2TestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputSSE3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSE3Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSE3Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE3) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        t.m().prev_offset = t.pc_offset();
        t.assm.haddps(XMM1, XMM0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f7cc8             haddps xmm1,xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f7cc8             haddps xmm1,xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.haddps_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f7c8c8b10270000   haddps xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f7c8c8b10270000   haddps xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.lddqu(XMM1, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20ff04a04           lddqu xmm1,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20ff04a04           lddqu xmm1,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movddup_operand(XMM1, {
            rt::local!(v = Operand::construct(RAX, 5));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f124805           movddup xmm1,[rax+0x5]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f124805           movddup xmm1,[rax+0x5]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movddup(XMM1, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f20f12ca             movddup xmm1,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f20f12ca             movddup xmm1,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movshdup(XMM1, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"f30f16ca             movshdup xmm1,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"f30f16ca             movshdup xmm1,xmm2\" == t.InstructionDecode()");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_sse3_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSE3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1007)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1007), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1007), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE3Test>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSE3Test>::new_disasm_x64_test_disasm_x64_check_output_sse3_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSE3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSE3TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE3_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSE3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSE3TestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputSSSE3Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSSE3Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSSE3Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSSE3) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        rt::scoped!(string, exp = string::new());
        t.m().prev_offset = t.pc_offset();
        t.assm.palignr_xmm_register(XMM5, XMM1, 5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3a0fe905         palignr xmm5,xmm1,0x5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3a0fe905         palignr xmm5,xmm1,0x5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.palignr(
            XMM5,
            {
                rt::local!(v = Operand::construct(RDX, 4));
                *v
            },
            5,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3a0f6a0405       palignr xmm5,[rdx+0x4],0x5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3a0f6a0405       palignr xmm5,[rdx+0x4],0x5\" == t.InstructionDecode()");
        exp.assign_str_2(c"pshufb xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pshufb(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pshufb xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pshufb_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"phaddw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.phaddw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"phaddw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.phaddw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"phaddd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.phaddd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"phaddd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.phaddd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaddubsw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaddubsw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaddubsw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaddubsw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignb xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignb(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignb xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignb_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"psignd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.psignd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhrsw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhrsw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulhrsw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulhrsw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsb xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsb(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsb xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsb_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pabsd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pabsd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSSE3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_ssse3_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSSE3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSSE3".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1026)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1026), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1026), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSSE3Test>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSSE3Test>::new_disasm_x64_test_disasm_x64_check_output_ssse3_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSSE3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSSE3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSSE3TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSSE3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSSE3_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSSE3TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSSE3TestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputSSE4_1Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSE4_1Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSE4_1Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_1) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        rt::scoped!(string, exp = string::new());
        t.m().prev_offset = t.pc_offset();
        t.assm.insertps(XMM5, XMM1, 123);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3a21e97b         insertps xmm5,xmm1,0x7b".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3a21e97b         insertps xmm5,xmm1,0x7b\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrq(R12, XMM0, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66490f3a16c401       REX.W pextrq r12,xmm0,1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66490f3a16c401       REX.W pextrq r12,xmm0,1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrb(XMM9, R9, 0xf);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66450f3a20c90f       pinsrb xmm9,r9,15".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66450f3a20c90f       pinsrb xmm9,r9,15\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrb_operand(
            XMM9,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            0xf,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a208c8b102700000f pinsrb xmm9,[rbx+rcx*4+0x2710],15".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"66440f3a208c8b102700000f pinsrb xmm9,[rbx+rcx*4+0x2710],15\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrd(XMM9, R9, 0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66450f3a22c900       pinsrd xmm9,r9,0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66450f3a22c900       pinsrd xmm9,r9,0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrd_operand(
            XMM5,
            {
                rt::local!(v = Operand::construct(RAX, 4));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3a22680401       pinsrd xmm5,[rax+0x4],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3a22680401       pinsrd xmm5,[rax+0x4],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrq(XMM9, R9, 0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"664d0f3a22c900       REX.W pinsrq xmm9,r9,0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"664d0f3a22c900       REX.W pinsrq xmm9,r9,0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pinsrq_operand(
            XMM5,
            {
                rt::local!(v = Operand::construct(RAX, 4));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66480f3a22680401     REX.W pinsrq xmm5,[rax+0x4],1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66480f3a22680401     REX.W pinsrq xmm5,[rax+0x4],1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pblendw_xmm_register(XMM5, XMM1, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3a0ee901         pblendw xmm5,xmm1,0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3a0ee901         pblendw xmm5,xmm1,0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pblendw(
            XMM9,
            {
                rt::local!(v = Operand::construct(RAX, 4));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a0e480401     pblendw xmm9,[rax+0x4],0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a0e480401     pblendw xmm9,[rax+0x4],0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpps(XMM5, XMM1, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e901             cmpps xmm5,xmm1,lt".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e901             cmpps xmm5,xmm1,lt\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpps_operand(
            XMM5,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000001   cmpps xmm5,[rbx+rcx*4+0x2710],lt".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000001   cmpps xmm5,[rbx+rcx*4+0x2710],lt\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e900             cmpps xmm5,xmm1,eq".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e900             cmpps xmm5,xmm1,eq\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000000   cmpps xmm5,[rbx+rcx*4+0x2710],eq".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000000   cmpps xmm5,[rbx+rcx*4+0x2710],eq\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpltps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e901             cmpps xmm5,xmm1,lt".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e901             cmpps xmm5,xmm1,lt\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpltps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000001   cmpps xmm5,[rbx+rcx*4+0x2710],lt".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000001   cmpps xmm5,[rbx+rcx*4+0x2710],lt\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpleps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e902             cmpps xmm5,xmm1,le".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e902             cmpps xmm5,xmm1,le\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpleps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000002   cmpps xmm5,[rbx+rcx*4+0x2710],le".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000002   cmpps xmm5,[rbx+rcx*4+0x2710],le\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpunordps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e903             cmpps xmm5,xmm1,unord".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e903             cmpps xmm5,xmm1,unord\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpunordps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000003   cmpps xmm5,[rbx+rcx*4+0x2710],unord".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000003   cmpps xmm5,[rbx+rcx*4+0x2710],unord\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpneqps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e904             cmpps xmm5,xmm1,neq".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e904             cmpps xmm5,xmm1,neq\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpneqps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000004   cmpps xmm5,[rbx+rcx*4+0x2710],neq".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000004   cmpps xmm5,[rbx+rcx*4+0x2710],neq\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnltps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e905             cmpps xmm5,xmm1,nlt".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e905             cmpps xmm5,xmm1,nlt\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnltps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000005   cmpps xmm5,[rbx+rcx*4+0x2710],nlt".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000005   cmpps xmm5,[rbx+rcx*4+0x2710],nlt\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnleps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2e906             cmpps xmm5,xmm1,nle".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0fc2e906             cmpps xmm5,xmm1,nle\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnleps_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0fc2ac8b1027000006   cmpps xmm5,[rbx+rcx*4+0x2710],nle".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"0fc2ac8b1027000006   cmpps xmm5,[rbx+rcx*4+0x2710],nle\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmppd(XMM5, XMM1, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e901           cmppd xmm5,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e901           cmppd xmm5,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmppd_operand(
            XMM5,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000001 cmppd xmm5,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000001 cmppd xmm5,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e900           cmppd xmm5,xmm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e900           cmppd xmm5,xmm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpeqpd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000000 cmppd xmm5,[rbx+rcx*4+0x2710],(eq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000000 cmppd xmm5,[rbx+rcx*4+0x2710],(eq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpltpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e901           cmppd xmm5,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e901           cmppd xmm5,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpltpd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000001 cmppd xmm5,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000001 cmppd xmm5,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmplepd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e902           cmppd xmm5,xmm1,(le)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e902           cmppd xmm5,xmm1,(le)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmplepd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000002 cmppd xmm5,[rbx+rcx*4+0x2710],(le)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000002 cmppd xmm5,[rbx+rcx*4+0x2710],(le)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpunordpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e903           cmppd xmm5,xmm1,(unord)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e903           cmppd xmm5,xmm1,(unord)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpunordpd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000003 cmppd xmm5,[rbx+rcx*4+0x2710],(unord)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000003 cmppd xmm5,[rbx+rcx*4+0x2710],(unord)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpneqpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e904           cmppd xmm5,xmm1,(neq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e904           cmppd xmm5,xmm1,(neq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpneqpd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000004 cmppd xmm5,[rbx+rcx*4+0x2710],(neq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000004 cmppd xmm5,[rbx+rcx*4+0x2710],(neq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnltpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e905           cmppd xmm5,xmm1,(nlt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e905           cmppd xmm5,xmm1,(nlt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnltpd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000005 cmppd xmm5,[rbx+rcx*4+0x2710],(nlt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000005 cmppd xmm5,[rbx+rcx*4+0x2710],(nlt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnlepd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2e906           cmppd xmm5,xmm1,(nle)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fc2e906           cmppd xmm5,xmm1,(nle)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cmpnlepd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fc2ac8b1027000006 cmppd xmm5,[rbx+rcx*4+0x2710],(nle)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"660fc2ac8b1027000006 cmppd xmm5,[rbx+rcx*4+0x2710],(nle)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.movups(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f10e9               movups xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f10e9               movups xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movups_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f106a04             movups xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f106a04             movups xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.movups_operand_operand(
            {
                rt::local!(v = Operand::construct(RDX, 4));
                *v
            },
            XMM5,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f116a04             movups [rdx+0x4],xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f116a04             movups [rdx+0x4],xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulld(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3840e9           pmulld xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3840e9           pmulld xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulld_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f38406a04         pmulld xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f38406a04         pmulld xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmullw(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fd5e9             pmullw xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fd5e9             pmullw xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmullw_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660fd56a04           pmullw xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660fd56a04           pmullw xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuludq(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660ff4e9             pmuludq xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660ff4e9             pmuludq xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuludq_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660ff46a04           pmuludq xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660ff46a04           pmuludq xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.psrldq(XMM5, 123);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f73dd7b           psrlq xmm5,123".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f73dd7b           psrlq xmm5,123\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pshufd(XMM5, XMM1, 3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f70e903           pshufd xmm5,xmm1,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f70e903           pshufd xmm5,xmm1,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2dq(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f5be9             cvtps2dq xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f5be9             cvtps2dq xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtps2dq_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f5b6a04           cvtps2dq xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f5b6a04           cvtps2dq xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtdq2ps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f5be9               cvtdq2ps xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f5be9               cvtdq2ps xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.cvtdq2ps_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"0f5b6a04             cvtdq2ps xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"0f5b6a04             cvtdq2ps xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.pblendvb(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3810e9           pblendvb xmm5,xmm1,<xmm0>".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3810e9           pblendvb xmm5,xmm1,<xmm0>\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.blendvps(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3814e9           blendvps xmm5,xmm1,<xmm0>".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3814e9           blendvps xmm5,xmm1,<xmm0>\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.blendvps_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f38146a04         blendvps xmm5,[rdx+0x4],<xmm0>".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f38146a04         blendvps xmm5,[rdx+0x4],<xmm0>\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.blendvpd(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f3815e9           blendvpd xmm5,xmm1,<xmm0>".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f3815e9           blendvpd xmm5,xmm1,<xmm0>\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.blendvpd_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"660f38156a04         blendvpd xmm5,[rdx+0x4],<xmm0>".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"660f38156a04         blendvpd xmm5,[rdx+0x4],<xmm0>\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundps(XMM8, XMM3, RoundingMode::RoundUp);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a08c30a       roundps xmm8,xmm3,0x2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a08c30a       roundps xmm8,xmm3,0x2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundpd(XMM8, XMM3, RoundingMode::RoundToNearest);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a09c308       roundpd xmm8,xmm3,0x0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a09c308       roundpd xmm8,xmm3,0x0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundss(XMM8, XMM3, RoundingMode::RoundDown);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a0ac309       roundss xmm8,xmm3,0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a0ac309       roundss xmm8,xmm3,0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundss_operand(
            XMM8,
            {
                rt::local!(v = Operand::construct(RDX, 11));
                *v
            },
            RoundingMode::RoundDown,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a0a420b09     roundss xmm8,[rdx+0xb],0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a0a420b09     roundss xmm8,[rdx+0xb],0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundsd(XMM8, XMM3, RoundingMode::RoundDown);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a0bc309       roundsd xmm8,xmm3,0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a0bc309       roundsd xmm8,xmm3,0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.roundsd_operand(
            XMM8,
            {
                rt::local!(v = Operand::construct(RDX, 11));
                *v
            },
            RoundingMode::RoundDown,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"66440f3a0b420b09     roundsd xmm8,[rdx+0xb],0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"66440f3a0b420b09     roundsd xmm8,[rdx+0xb],0x1\" == t.InstructionDecode()");
        exp.assign_str_2(c"pmuldq xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuldq(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmuldq xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmuldq_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqq xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqq(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpeqq xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpeqq_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packusdw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packusdw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"packusdw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.packusdw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsb xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsb(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsb xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsb_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminsd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminsd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminuw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminuw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminuw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminuw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminud xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminud(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pminud xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pminud_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsb xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsb(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsb xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsb_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxsd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxsd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxuw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxuw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxuw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxuw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxud xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxud(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmaxud xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmaxud_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulld xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulld(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmulld xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmulld_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"ptest xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.ptest(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"ptest xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.ptest_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxbw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxbw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxbw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxbw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxwd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxwd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxwd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxwd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxdq xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxdq(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovsxdq xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovsxdq_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxbw xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxbw(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxbw xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxbw_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxbd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxbd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxbd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxbd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxwd xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxwd(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxwd xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxwd_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxdq xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxdq(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pmovzxdq xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pmovzxdq_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"extractps rbx,xmm15,3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.extractps_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"extractps [rax+0xa],xmm0,1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.extractps(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM0,
            1,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrb rbx,xmm15,3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrb_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrb [rax+0xa],xmm0,1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrb(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM0,
            1,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrw rbx,xmm15,3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrw_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrw [rax+0xa],xmm0,1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrw(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM0,
            1,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrd rbx,xmm15,3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrd_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pextrd [rax+0xa],xmm0,1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pextrd(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM0,
            1,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_sse4_1_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSE4_1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1049)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1049), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1049), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE4_1Test>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSE4_1Test>::new_disasm_x64_test_disasm_x64_check_output_sse4_1_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSE4_1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSE4_1TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_1_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSE4_1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSE4_1TestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputSSE4_2Test {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputSSE4_2Test, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputSSE4_2Test {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::SSE4_2) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        rt::scoped!(string, exp = string::new());
        exp.assign_str_2(c"pcmpgtq xmm5,xmm1".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtq(XMM5, XMM1);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"pcmpgtq xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.pcmpgtq_operand(XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_sse4_2_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputSSE4_2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1186)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1186), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputSSE4_2Test>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputSSE4_2Test>::new_disasm_x64_test_disasm_x64_check_output_sse4_2_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputSSE4_2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputSSE4_2TestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputSSE4_2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_SSE4_2_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputSSE4_2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputSSE4_2TestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputAVXTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputAVXTest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputAVXTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        rt::scoped!(string, actual = string::new());
        rt::scoped!(string, exp = string::new());
        exp.assign_str_2(c"vsqrtps xmm9,xmm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtps(XMM9, XMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtps xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtps_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtps ymm9,ymm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtps_ymm_register(YMM9, YMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtps ymm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtps_ymm_register_operand(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrsqrtps xmm9,xmm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrsqrtps(XMM9, XMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrsqrtps xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrsqrtps_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrsqrtps ymm9,ymm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrsqrtps_ymm_register(YMM9, YMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrsqrtps ymm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrsqrtps_ymm_register_operand(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrcpps xmm9,xmm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrcpps(XMM9, XMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrcpps xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrcpps_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrcpps ymm9,ymm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrcpps_ymm_register(YMM9, YMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vrcpps ymm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vrcpps_ymm_register_operand(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2pd xmm9,xmm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2pd(XMM9, XMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2pd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2pd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2pd ymm9,ymm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2pd_ymm_register(YMM9, YMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2pd ymm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2pd_ymm_register_operand(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtdq2ps xmm9,xmm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2ps(XMM9, XMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtdq2ps xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2ps_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtdq2ps ymm9,ymm5".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2ps_ymm_register(YMM9, YMM5);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtdq2ps ymm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2ps_ymm_register_operand(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vunpcklps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vunpcklps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vunpcklps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vunpcklps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vunpcklps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vunpcklps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vunpcklps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vunpcklps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxps xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxps(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxps xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxps_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxps ymm9,ymm5,ymm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxps_ymm_register(YMM9, YMM5, YMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxps ymm9,ymm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxps_ymm_register_operand(YMM9, YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vucomisd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomisd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vucomisd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomisd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtpd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtpd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtpd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtpd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtpd2ps xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtpd2ps(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtpd2ps xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtpd2ps_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2dq xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2dq(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtps2dq xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2dq_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvttpd2dq xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttpd2dq(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvttpd2dq xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttpd2dq_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtss2sd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtss2sd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtss2sd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtss2sd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vandnpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vandnpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vorpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vorpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vxorpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vxorpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxpd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxpd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxpd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxpd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklbw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklbw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklbw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklbw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklwd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklwd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklwd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklwd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckldq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckldq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckldq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckldq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpacksswb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpacksswb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpacksswb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpacksswb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackuswb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackuswb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackuswb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackuswb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhbw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhbw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhbw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhbw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhwd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhwd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhwd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhwd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhdq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhdq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhdq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhdq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackssdw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackssdw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackssdw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackssdw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklqdq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklqdq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpcklqdq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpcklqdq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhqdq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhqdq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpunpckhqdq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpunpckhqdq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmullw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmullw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmullw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmullw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubusb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubusb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubusb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubusb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubusw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubusw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubusw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubusw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminub xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminub(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminub xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminub_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpand xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpand(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpand xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpand_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddusb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddusb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddusb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddusb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddusw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddusw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddusw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddusw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxub xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxub(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxub xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxub_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpandn xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpandn(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpandn xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpandn_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpavgb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpavgb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpavgb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpavgb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpavgw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpavgw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpavgw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpavgw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhuw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhuw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhuw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhuw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubsb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubsb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubsb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubsb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpor xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpor(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpor xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpor_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddsb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddsb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddsb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddsb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpxor xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpxor(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpxor xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpxor_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmuludq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmuludq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmuludq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmuludq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaddwd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaddwd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaddwd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaddwd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsubq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsubq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpaddd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpaddd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrld xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrld(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrld xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrld_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsraw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsraw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsraw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsraw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrad xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrad(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrad xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrad_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpslld xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpslld(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpslld xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpslld_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsqrtsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vaddsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vaddsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmulsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmulsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtsd2ss xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtsd2ss(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vcvtsd2ss xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtsd2ss_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vsubsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vsubsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vminsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vminsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vdivsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vdivsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vmaxsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vmaxsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpshufb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpshufb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vphaddw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vphaddw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vphaddw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vphaddw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vphaddd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vphaddd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vphaddd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vphaddd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaddubsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaddubsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaddubsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaddubsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsignd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsignd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhrsw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhrsw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulhrsw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulhrsw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmuldq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmuldq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmuldq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmuldq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpeqq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackusdw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackusdw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpackusdw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpackusdw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminuw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminuw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminuw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminuw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminud xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminud(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpminud xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpminud_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsb xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsb(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsb xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsb_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsd xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsd(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxsd xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxsd_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxuw xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxuw(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxuw xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxuw_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxud xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxud(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmaxud xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmaxud_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulld xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulld(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmulld xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmulld_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtq xmm9,xmm5,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtq(XMM9, XMM5, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpcmpgtq xmm9,xmm5,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpgtq_operand(XMM9, XMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsb xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsb(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsb xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsb_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsw xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsw(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsw xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsw_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpabsd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vptest xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vptest(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vptest xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vptest_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxbw xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxbw(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxbw xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxbw_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxwd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxwd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxwd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxwd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxdq xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxdq(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovsxdq xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxdq_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxbw xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbw(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxbw xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbw_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxbd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxbd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxwd xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxwd(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxwd xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxwd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxdq xmm9,xmm2".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxdq(XMM9, XMM2);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpmovzxdq xmm9,[rbx+rcx*4+0x2710]".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxdq_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlw xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlw_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrld xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrld_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrlq xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrlq_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsraw xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsraw_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsrad xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsrad_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllw xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllw_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpslld xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpslld_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpsllq xmm9,xmm2,21".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpsllq_u8(XMM9, XMM2, 21);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vextractps rbx,xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vextractps_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vextractps [rax+0xa],xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vextractps(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM15,
            3,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpextrb bl,xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpextrb_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpextrb [rax+0xa],xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpextrb(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM15,
            3,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpextrw rbx,xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpextrw_register(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        exp.assign_str_2(c"vpextrw [rax+0xa],xmm15,0x3".p());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpextrw(
            {
                rt::local!(v = Operand::construct(RAX, 10));
                *v
            },
            XMM15,
            3,
        );
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_string_2(exp.p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"exp == actual");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpextrq(RBX, XMM15, 3);
        {
            rt::object!(string, t_2 = t.instruction_decode());
            actual.assign_move(t_2);
        }
        actual.assign_move(Ptr::to(
            &mut rt::scoped(string::with_str_str(
                actual.p(),
                HEX_OFFSET as usize,
                actual.size().wrapping_sub(HEX_OFFSET as usize),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        let _cmp = cmp_eq_impl_str(c"vpextrq rbx,xmm15,0x3".p(), actual.p());
        rt::check!(_cmp, v8_fatal, c"\"vpextrq rbx,xmm15,0x3\" == actual");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovss_xmm_register(XMM6, XMM14, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c58a10f2             vmovss xmm6,xmm14,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c58a10f2             vmovss xmm6,xmm14,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovss(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57a108c8b10270000   vmovss xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c57a108c8b10270000   vmovss xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovss_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa11848b10270000   vmovss [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fa11848b10270000   vmovss [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovss(XMM9, {
            rt::local!(v = Operand::construct_with_index(R11, RCX, ScaleFactor::Times8, -10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4417a108ccbf0d8ffff vmovss xmm9,[r11+rcx*8-0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4417a108ccbf0d8ffff vmovss xmm9,[r11+rcx*8-0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovss_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, R9, ScaleFactor::Times4, 10000));
                *v
            },
            XMM1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4a17a118c8b10270000 vmovss [rbx+r9*4+0x2710],xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4a17a118c8b10270000 vmovss [rbx+r9*4+0x2710],xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqss(XMM9, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c532c2c900           vcmpss xmm9,xmm9,xmm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c532c2c900           vcmpss xmm9,xmm9,xmm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqsd(XMM9, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c533c2c900           vcmpsd xmm9,xmm9,xmm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c533c2c900           vcmpsd xmm9,xmm9,xmm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomiss(XMM9, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5782ec9             vucomiss xmm9,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5782ec9             vucomiss xmm9,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomiss_operand(XMM8, {
            rt::local!(v = Operand::construct_with_index(RBX, RDX, ScaleFactor::Times2, 10981));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5782e8453e52a0000   vucomiss xmm8,[rbx+rdx*2+0x2ae5]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5782e8453e52a0000   vucomiss xmm8,[rbx+rdx*2+0x2ae5]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovd(XMM5, RDI);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f96eef             vmovd xmm5,rdi".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f96eef             vmovd xmm5,rdi\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovd_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5796e8c8b10270000   vmovd xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5796e8c8b10270000   vmovd xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovd_register(R9, XMM6);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1797ef1           vmovd r9,xmm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1797ef1           vmovd r9,xmm6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovq(XMM5, RDI);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e1f96eef           vmovq xmm5,rdi".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e1f96eef           vmovq xmm5,rdi\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovq_operand(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c461f96e8c8b10270000 vmovq xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c461f96e8c8b10270000 vmovq xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovq_register(R9, XMM6);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1f97ef1           vmovq r9,xmm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1f97ef1           vmovq r9,xmm6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovsd_xmm_register(XMM6, XMM14, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c58b10f2             vmovsd xmm6,xmm14,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c58b10f2             vmovsd xmm6,xmm14,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovsd(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57b108c8b10270000   vmovsd xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c57b108c8b10270000   vmovsd xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovsd_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fb11848b10270000   vmovsd [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fb11848b10270000   vmovsd [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqa_xmm_register(XMM4, XMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f96fe5             vmovdqa xmm4,xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f96fe5             vmovdqa xmm4,xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqa(XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f96fa48b10270000   vmovdqa xmm4,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f96fa48b10270000   vmovdqa xmm4,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqa_2_ymm_registers(YMM4, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd6fe5             vmovdqa ymm4,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fd6fe5             vmovdqa ymm4,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqa(XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f96fa48b10270000   vmovdqa xmm4,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f96fa48b10270000   vmovdqa xmm4,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu(XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57a6f8c8b10270000   vmovdqu xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c57a6f8c8b10270000   vmovdqu xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa7f848b10270000   vmovdqu [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fa7f848b10270000   vmovdqu [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu_xmm_register(XMM4, XMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa7fec             vmovdqu xmm4,xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fa7fec             vmovdqu xmm4,xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu_ymm_register(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57e6f8c8b10270000   vmovdqu ymm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c57e6f8c8b10270000   vmovdqu ymm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu_operand_ymm_register(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            YMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fe7f848b10270000   vmovdqu [rbx+rcx*4+0x2710],ymm0".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fe7f848b10270000   vmovdqu [rbx+rcx*4+0x2710],ymm0\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqu_2_ymm_registers(YMM4, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fe7fec             vmovdqu ymm4,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fe7fec             vmovdqu ymm4,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovhlps(XMM1, XMM3, XMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5e012cd             vmovhlps xmm1,xmm3,xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5e012cd             vmovhlps xmm1,xmm3,xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovlps_xmm_register(XMM8, XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c53012848b10270000   vmovlps xmm8,xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c53012848b10270000   vmovlps xmm8,xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovlps(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM9,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c578138c8b10270000   vmovlps [rbx+rcx*4+0x2710],xmm9".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c578138c8b10270000   vmovlps [rbx+rcx*4+0x2710],xmm9\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovlhps(XMM1, XMM3, XMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5e016cd             vmovlhps xmm1,xmm3,xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5e016cd             vmovlhps xmm1,xmm3,xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovhps_xmm_register(XMM8, XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c53016848b10270000   vmovhps xmm8,xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c53016848b10270000   vmovhps xmm8,xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovhps(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM12,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57817a48b10270000   vmovhps [rbx+rcx*4+0x2710],xmm12".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c57817a48b10270000   vmovhps [rbx+rcx*4+0x2710],xmm12\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vroundps(XMM9, XMM2, RoundingMode::RoundUp);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4637908ca0a         vroundps xmm9,xmm2,0xa".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4637908ca0a         vroundps xmm9,xmm2,0xa\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vroundpd(XMM9, XMM2, RoundingMode::RoundToNearest);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4637909ca08         vroundpd xmm9,xmm2,0x8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4637909ca08         vroundpd xmm9,xmm2,0x8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vroundss(XMM9, XMM1, XMM2, RoundingMode::RoundDown);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c463710aca09         vroundss xmm9,xmm1,xmm2,0x9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c463710aca09         vroundss xmm9,xmm1,xmm2,0x9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vroundsd(XMM8, XMM3, XMM0, RoundingMode::RoundDown);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c463610bc009         vroundsd xmm8,xmm3,xmm0,0x9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c463610bc009         vroundsd xmm8,xmm3,xmm0,0x9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomisd(XMM9, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5792ec9             vucomisd xmm9,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5792ec9             vucomisd xmm9,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vucomisd_operand(XMM8, {
            rt::local!(v = Operand::construct_with_index(RBX, RDX, ScaleFactor::Times2, 10981));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5792e8453e52a0000   vucomisd xmm8,[rbx+rdx*2+0x2ae5]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5792e8453e52a0000   vucomisd xmm8,[rbx+rdx*2+0x2ae5]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2pd(XMM9, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4417ae6cb           vcvtdq2pd xmm9,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4417ae6cb           vcvtdq2pd xmm9,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtss2sd(XMM4, XMM9, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1325ae3           vcvtss2sd xmm4,xmm9,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1325ae3           vcvtss2sd xmm4,xmm9,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtss2sd_operand(XMM4, XMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times1, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5b25aa40b10270000   vcvtss2sd xmm4,xmm9,[rbx+rcx*1+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5b25aa40b10270000   vcvtss2sd xmm4,xmm9,[rbx+rcx*1+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttps2dq(XMM4, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c17a5be3           vcvttps2dq xmm4,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c17a5be3           vcvttps2dq xmm4,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtlsi2sd(XMM5, XMM9, RCX);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5b32ae9             vcvtlsi2sd xmm5,xmm9,rcx".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5b32ae9             vcvtlsi2sd xmm5,xmm9,rcx\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtlsi2sd_operand(XMM9, XMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, R9, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c421632a8c8b10270000 vcvtlsi2sd xmm9,xmm3,[rbx+r9*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c421632a8c8b10270000 vcvtlsi2sd xmm9,xmm3,[rbx+r9*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtqsi2sd(XMM5, XMM9, R11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1b32aeb           vcvtqsi2sd xmm5,xmm9,r11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1b32aeb           vcvtqsi2sd xmm5,xmm9,r11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttsd2si(R9, XMM6);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57b2cce             vcvttsd2si r9,xmm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c57b2cce             vcvttsd2si r9,xmm6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttsd2si_operand(RAX, {
            rt::local!(v = Operand::construct_with_index(RBX, R9, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4a17b2c848b10270000 vcvttsd2si rax,[rbx+r9*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4a17b2c848b10270000 vcvttsd2si rax,[rbx+r9*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttsd2siq(RDI, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1fb2cf9           vcvttsd2siq rdi,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1fb2cf9           vcvttsd2siq rdi,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttsd2siq_operand(R8, {
            rt::local!(v = Operand::construct_with_index(R9, RBX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c441fb2c849910270000 vcvttsd2siq r8,[r9+rbx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c441fb2c849910270000 vcvttsd2siq r8,[r9+rbx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtsd2si(RDI, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c17b2df9           vcvtsd2si rdi,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c17b2df9           vcvtsd2si rdi,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovaps(XMM10, XMM11);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4417828d3           vmovaps xmm10,xmm11".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4417828d3           vmovaps xmm10,xmm11\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovaps_operand(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f828848b10270000   vmovaps xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f828848b10270000   vmovaps xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovapd(XMM7, XMM0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f928f8             vmovapd xmm7,xmm0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f928f8             vmovapd xmm7,xmm0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovupd(XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f910848b10270000   vmovupd xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f910848b10270000   vmovupd xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovupd_operand(
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            XMM0,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f911848b10270000   vmovupd [rbx+rcx*4+0x2710],xmm0".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f911848b10270000   vmovupd [rbx+rcx*4+0x2710],xmm0\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovmskpd(R9, XMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57950cc             vmovmskpd r9,xmm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c57950cc             vmovmskpd r9,xmm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovmskb(R10, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c44179d7d1           vpmovmskb r10,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c44179d7d1           vpmovmskb r10,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vzeroupper();
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f877               vzeroupper".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f877               vzeroupper\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovups(XMM5, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f810e9             vmovups xmm5,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f810e9             vmovups xmm5,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovups_operand(XMM5, {
            rt::local!(v = Operand::construct(RDX, 4));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f8106a04           vmovups xmm5,[rdx+0x4]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f8106a04           vmovups xmm5,[rdx+0x4]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovups_operand_operand(
            {
                rt::local!(v = Operand::construct(RDX, 4));
                *v
            },
            XMM5,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f8116a04           vmovups [rdx+0x4],xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f8116a04           vmovups [rdx+0x4],xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps(XMM0, XMM1, XMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c1737cc1           vhaddps xmm0,xmm1,xmm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c1737cc1           vhaddps xmm0,xmm1,xmm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps_operand(XMM0, XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f37c848b10270000   vhaddps xmm0,xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f37c848b10270000   vhaddps xmm0,xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps_ymm_register(YMM0, YMM1, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f77cc2             vhaddps ymm0,ymm1,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f77cc2             vhaddps ymm0,ymm1,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps_ymm_register_operand(YMM0, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f77c848b10270000   vhaddps ymm0,ymm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f77c848b10270000   vhaddps ymm0,ymm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqd(XMM0, XMM15, XMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c58176c5             vpcmpeqd xmm0,xmm15,xmm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c58176c5             vpcmpeqd xmm0,xmm15,xmm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpcmpeqd_operand(XMM15, XMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57976bc8b10270000   vpcmpeqd xmm15,xmm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c57976bc8b10270000   vpcmpeqd xmm15,xmm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpps(XMM5, XMM4, XMM1, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e901           vcmpps xmm5,xmm4,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e901           vcmpps xmm5,xmm4,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpps_operand(
            XMM5,
            XMM4,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000001 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000001 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e900           vcmpps xmm5,xmm4,xmm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e900           vcmpps xmm5,xmm4,xmm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000000 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(eq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000000 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(eq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpltps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e901           vcmpps xmm5,xmm4,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e901           vcmpps xmm5,xmm4,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpltps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000001 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000001 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpleps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e902           vcmpps xmm5,xmm4,xmm1,(le)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e902           vcmpps xmm5,xmm4,xmm1,(le)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpleps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000002 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(le)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000002 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(le)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpunordps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e903           vcmpps xmm5,xmm4,xmm1,(unord)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e903           vcmpps xmm5,xmm4,xmm1,(unord)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpunordps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000003 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(unord)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000003 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(unord)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpneqps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e904           vcmpps xmm5,xmm4,xmm1,(neq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e904           vcmpps xmm5,xmm4,xmm1,(neq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpneqps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000004 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(neq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000004 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(neq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnltps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e905           vcmpps xmm5,xmm4,xmm1,(nlt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e905           vcmpps xmm5,xmm4,xmm1,(nlt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnltps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000005 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(nlt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000005 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(nlt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnleps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e906           vcmpps xmm5,xmm4,xmm1,(nle)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e906           vcmpps xmm5,xmm4,xmm1,(nle)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnleps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b1027000006 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(nle)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b1027000006 vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(nle)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpgeps(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2e90d           vcmpps xmm5,xmm4,xmm1,(ge)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d8c2e90d           vcmpps xmm5,xmm4,xmm1,(ge)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpgeps_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d8c2ac8b102700000d vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(ge)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d8c2ac8b102700000d vcmpps xmm5,xmm4,[rbx+rcx*4+0x2710],(ge)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmppd(XMM5, XMM4, XMM1, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e901           vcmppd xmm5,xmm4,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e901           vcmppd xmm5,xmm4,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmppd_operand(
            XMM5,
            XMM4,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000001 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000001 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqpd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e900           vcmppd xmm5,xmm4,xmm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e900           vcmppd xmm5,xmm4,xmm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqpd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000000 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(eq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000000 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(eq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpltpd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e901           vcmppd xmm5,xmm4,xmm1,(lt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e901           vcmppd xmm5,xmm4,xmm1,(lt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpltpd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000001 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000001 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmplepd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e902           vcmppd xmm5,xmm4,xmm1,(le)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e902           vcmppd xmm5,xmm4,xmm1,(le)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmplepd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000002 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(le)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000002 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(le)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpunordpd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e903           vcmppd xmm5,xmm4,xmm1,(unord)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e903           vcmppd xmm5,xmm4,xmm1,(unord)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpunordpd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000003 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(unord)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000003 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(unord)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpneqpd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e904           vcmppd xmm5,xmm4,xmm1,(neq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e904           vcmppd xmm5,xmm4,xmm1,(neq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpneqpd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000004 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(neq)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000004 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(neq)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnltpd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e905           vcmppd xmm5,xmm4,xmm1,(nlt)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e905           vcmppd xmm5,xmm4,xmm1,(nlt)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnltpd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000005 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(nlt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000005 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(nlt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnlepd(XMM5, XMM4, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2e906           vcmppd xmm5,xmm4,xmm1,(nle)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5d9c2e906           vcmppd xmm5,xmm4,xmm1,(nle)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnlepd_operand(XMM5, XMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5d9c2ac8b1027000006 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(nle)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5d9c2ac8b1027000006 vcmppd xmm5,xmm4,[rbx+rcx*4+0x2710],(nle)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vinsertps(XMM1, XMM2, XMM3, 1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e36921cb01         vinsertps xmm1,xmm2,xmm3,0x1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e36921cb01         vinsertps xmm1,xmm2,xmm3,0x1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vinsertps_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            1,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e369218c8b1027000001 vinsertps xmm1,xmm2,[rbx+rcx*4+0x2710],0x1".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e369218c8b1027000001 vinsertps xmm1,xmm2,[rbx+rcx*4+0x2710],0x1\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vlddqu(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fbf08c8b10270000   vlddqu xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fbf08c8b10270000   vlddqu xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrb(XMM1, XMM2, RAX, 12);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e36920c80c         vpinsrb xmm1,xmm2,al,0xc".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e36920c80c         vpinsrb xmm1,xmm2,al,0xc\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrb_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            12,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e369208c8b102700000c vpinsrb xmm1,xmm2,[rbx+rcx*4+0x2710],0xc".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e369208c8b102700000c vpinsrb xmm1,xmm2,[rbx+rcx*4+0x2710],0xc\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrw(XMM1, XMM2, RAX, 5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5e9c4c805           vpinsrw xmm1,xmm2,rax,0x5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5e9c4c805           vpinsrw xmm1,xmm2,rax,0x5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrw_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            5,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5e9c48c8b1027000005 vpinsrw xmm1,xmm2,[rbx+rcx*4+0x2710],0x5".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5e9c48c8b1027000005 vpinsrw xmm1,xmm2,[rbx+rcx*4+0x2710],0x5\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrd(XMM1, XMM2, RAX, 2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e36922c802         vpinsrd xmm1,xmm2,rax,0x2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e36922c802         vpinsrd xmm1,xmm2,rax,0x2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrd_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            2,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e369228c8b1027000002 vpinsrd xmm1,xmm2,[rbx+rcx*4+0x2710],0x2".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e369228c8b1027000002 vpinsrd xmm1,xmm2,[rbx+rcx*4+0x2710],0x2\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrq(XMM1, XMM2, RAX, 9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3e922c809         vpinsrq xmm1,xmm2,rax,0x9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3e922c809         vpinsrq xmm1,xmm2,rax,0x9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpinsrq_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            9,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3e9228c8b1027000009 vpinsrq xmm1,xmm2,[rbx+rcx*4+0x2710],0x9".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e3e9228c8b1027000009 vpinsrq xmm1,xmm2,[rbx+rcx*4+0x2710],0x9\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufd(XMM1, XMM2, 85);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f970ca55           vpshufd xmm1,xmm2,0x55".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f970ca55           vpshufd xmm1,xmm2,0x55\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufd_operand(
            XMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f9708c8b1027000055 vpshufd xmm1,[rbx+rcx*4+0x2710],0x55".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f9708c8b1027000055 vpshufd xmm1,[rbx+rcx*4+0x2710],0x55\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshuflw(XMM1, XMM2, 85);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fb70ca55           vpshuflw xmm1,xmm2,0x55".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fb70ca55           vpshuflw xmm1,xmm2,0x55\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshuflw_operand(
            XMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fb708c8b1027000055 vpshuflw xmm1,[rbx+rcx*4+0x2710],0x55".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fb708c8b1027000055 vpshuflw xmm1,[rbx+rcx*4+0x2710],0x55\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufhw(XMM1, XMM2, 85);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa70ca55           vpshufhw xmm1,xmm2,0x55".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fa70ca55           vpshufhw xmm1,xmm2,0x55\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpshufhw_operand(
            XMM1,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            85,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa708c8b1027000055 vpshufhw xmm1,[rbx+rcx*4+0x2710],0x55".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fa708c8b1027000055 vpshufhw xmm1,[rbx+rcx*4+0x2710],0x55\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vshufps(XMM3, XMM2, XMM3, 3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5e8c6db03           vshufps xmm3,xmm2,xmm3,0x3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5e8c6db03           vshufps xmm3,xmm2,xmm3,0x3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpblendw(XMM1, XMM2, XMM3, 23);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3690ecb17         vpblendw xmm1,xmm2,xmm3,0x17".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3690ecb17         vpblendw xmm1,xmm2,xmm3,0x17\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpblendw_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            23,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3690e8c8b1027000017 vpblendw xmm1,xmm2,[rbx+rcx*4+0x2710],0x17".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e3690e8c8b1027000017 vpblendw xmm1,xmm2,[rbx+rcx*4+0x2710],0x17\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpalignr(XMM1, XMM2, XMM3, 4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3690fcb04         vpalignr xmm1,xmm2,xmm3,0x4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3690fcb04         vpalignr xmm1,xmm2,xmm3,0x4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpalignr_operand(
            XMM1,
            XMM2,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            4,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3690f8c8b1027000004 vpalignr xmm1,xmm2,[rbx+rcx*4+0x2710],0x4".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e3690f8c8b1027000004 vpalignr xmm1,xmm2,[rbx+rcx*4+0x2710],0x4\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpblendvb(XMM1, XMM2, XMM3, XMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3694ccb40         vpblendvb xmm1,xmm2,xmm3,xmm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3694ccb40         vpblendvb xmm1,xmm2,xmm3,xmm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vblendvps(XMM1, XMM2, XMM3, XMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3694acb40         vblendvps xmm1,xmm2,xmm3,xmm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3694acb40         vblendvps xmm1,xmm2,xmm3,xmm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vblendvpd(XMM1, XMM2, XMM3, XMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3694bcb40         vblendvpd xmm1,xmm2,xmm3,xmm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3694bcb40         vblendvpd xmm1,xmm2,xmm3,xmm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovddup(XMM1, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fb12ca             vmovddup xmm1,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fb12ca             vmovddup xmm1,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovddup_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fb128c8b10270000   vmovddup xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fb128c8b10270000   vmovddup xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovshdup(XMM1, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fa16ca             vmovshdup xmm1,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fa16ca             vmovshdup xmm1,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vbroadcastss_operand(XMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e279188c8b10270000 vbroadcastss xmm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e279188c8b10270000 vbroadcastss xmm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_AVX_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_avx_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_AVX_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputAVX".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1204)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1204), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1204), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputAVXTest>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputAVXTest>::new_disasm_x64_test_disasm_x64_check_output_avx_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputAVXTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_AVX_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputAVXTestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputAVXTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_AVX_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputAVXTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputAVXTestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputVNNITest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputVNNITest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputVNNITest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX_VNNI) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        t.m().prev_offset = t.pc_offset();
        t.assm.vpdpbusd(XMM1, XMM2, XMM3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e26950cb           vpdpbusd xmm1,xmm2,xmm3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e26950cb           vpdpbusd xmm1,xmm2,xmm3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpdpbusd_ymm_register(YMM8, YMM11, YMM7);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4622550c7           vpdpbusd ymm8,ymm11,ymm7".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4622550c7           vpdpbusd ymm8,ymm11,ymm7\" == t.InstructionDecode()");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_VNNI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_vnni_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_VNNI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputVNNI".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1539)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1539), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1539), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputVNNITest>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputVNNITest>::new_disasm_x64_test_disasm_x64_check_output_vnni_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputVNNITest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_VNNI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputVNNITestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputVNNITest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_VNNI_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputVNNITestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputVNNITestVtable {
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
pub struct DisasmX64TestDisasmX64CheckOutputF16CTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64CheckOutputF16CTest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64CheckOutputF16CTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::F16C) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        let _actual = rt::scoped(string::new());
        let _exp = rt::scoped(string::new());
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtph2ps_ymm_register(YMM0, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d13c1           vcvtph2ps ymm0,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d13c1           vcvtph2ps ymm0,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtph2ps(XMM2, XMM3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27913d3           vcvtph2ps xmm2,xmm3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27913d3           vcvtph2ps xmm2,xmm3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2ph(XMM4, YMM5, 0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e37d1dec00         vcvtps2ph xmm4,ymm5,0x0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e37d1dec00         vcvtps2ph xmm4,ymm5,0x0\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2ph_xmm_register(XMM6, XMM7, 0);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3791dfe00         vcvtps2ph xmm6,xmm7,0x0".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3791dfe00         vcvtps2ph xmm6,xmm7,0x0\" == t.InstructionDecode()");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_F16_C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_check_output_f16_c_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_F16_C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64CheckOutputF16C".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1552)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1552), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1552), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64CheckOutputF16CTest>(TestFactoryImpl::<DisasmX64TestDisasmX64CheckOutputF16CTest>::new_disasm_x64_test_disasm_x64_check_output_f16_c_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64CheckOutputF16CTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_F16_C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64CheckOutputF16CTestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64CheckOutputF16CTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_CHECK_OUTPUT_F16_C_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64CheckOutputF16CTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64CheckOutputF16CTestVtable {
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
pub struct DisasmX64TestDisasmX64YMMRegisterTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(DisasmX64TestDisasmX64YMMRegisterTest, base: InternalTestWithIsolate);

impl DisasmX64TestDisasmX64YMMRegisterTest {
    pub unsafe fn test_body(&self) {
        if !CpuFeatures::is_supported(CpuFeature::AVX) {
            return;
        }
        rt::object!(t = DisassemblerTester::construct());
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd132ps_ymm_register(YMM1, YMM2, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e26d98cc           vfmadd132ps ymm1,ymm2,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e26d98cc           vfmadd132ps ymm1,ymm2,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd213ps_ymm_register(YMM3, YMM5, YMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c255a8d9           vfmadd213ps ymm3,ymm5,ymm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c255a8d9           vfmadd213ps ymm3,ymm5,ymm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd231ps_ymm_register(YMM1, YMM3, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e265b8cd           vfmadd231ps ymm1,ymm3,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e265b8cd           vfmadd231ps ymm1,ymm3,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd132ps_ymm_register(YMM1, YMM2, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e26d9ccc           vfnmadd132ps ymm1,ymm2,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e26d9ccc           vfnmadd132ps ymm1,ymm2,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd213ps_ymm_register(YMM3, YMM5, YMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c255acd9           vfnmadd213ps ymm3,ymm5,ymm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c255acd9           vfnmadd213ps ymm3,ymm5,ymm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd231ps_ymm_register(YMM1, YMM3, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e265bccd           vfnmadd231ps ymm1,ymm3,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e265bccd           vfnmadd231ps ymm1,ymm3,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd132pd_ymm_register(YMM1, YMM2, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e2ed98cc           vfmadd132pd ymm1,ymm2,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e2ed98cc           vfmadd132pd ymm1,ymm2,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd213pd_ymm_register(YMM3, YMM5, YMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c2d5a8d9           vfmadd213pd ymm3,ymm5,ymm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c2d5a8d9           vfmadd213pd ymm3,ymm5,ymm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfmadd231pd_ymm_register(YMM1, YMM3, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e2e5b8cd           vfmadd231pd ymm1,ymm3,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e2e5b8cd           vfmadd231pd ymm1,ymm3,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd132pd_ymm_register(YMM1, YMM2, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e2ed9ccc           vfnmadd132pd ymm1,ymm2,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e2ed9ccc           vfnmadd132pd ymm1,ymm2,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd213pd_ymm_register(YMM3, YMM5, YMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c2d5acd9           vfnmadd213pd ymm3,ymm5,ymm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c2d5acd9           vfnmadd213pd ymm3,ymm5,ymm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vfnmadd231pd_ymm_register(YMM1, YMM3, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e2e5bccd           vfnmadd231pd ymm1,ymm3,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e2e5bccd           vfnmadd231pd ymm1,ymm3,ymm5\" == t.InstructionDecode()");
        // Short immediate instructions
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovdqa_2_ymm_registers(YMM0, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd6fc1             vmovdqa ymm0,ymm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fd6fc1             vmovdqa ymm0,ymm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps_ymm_register(YMM0, YMM1, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f77cc2             vhaddps ymm0,ymm1,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f77cc2             vhaddps ymm0,ymm1,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vhaddps_ymm_register_operand(YMM0, YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f77c848b10270000   vhaddps ymm0,ymm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5f77c848b10270000   vhaddps ymm0,ymm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vbroadcastss_ymm_register(YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d18bc8b10270000 vbroadcastss ymm7,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d18bc8b10270000 vbroadcastss ymm7,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vbroadcastsd(YMM6, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d19b48b10270000 vbroadcastsd ymm6,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d19b48b10270000 vbroadcastsd ymm6,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovddup_ymm_register(YMM3, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ff12da             vmovddup ymm3,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5ff12da             vmovddup ymm3,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovddup_ymm_register_operand(YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ff12a48b10270000   vmovddup ymm4,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5ff12a48b10270000   vmovddup ymm4,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vmovshdup_ymm_register(YMM1, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fe16ca             vmovshdup ymm1,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fe16ca             vmovshdup ymm1,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vshufps_ymm_register(YMM3, YMM1, YMM2, 115);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5f4c6da73           vshufps ymm3,ymm1,ymm2,0x73".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5f4c6da73           vshufps ymm3,ymm1,ymm2,0x73\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2pd_ymm_register(YMM1, XMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fee6ca             vcvtdq2pd ymm1,xmm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fee6ca             vcvtdq2pd ymm1,xmm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtdq2pd_ymm_register_operand(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fee68c8b10270000   vcvtdq2pd ymm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fee68c8b10270000   vcvtdq2pd ymm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttps2dq_ymm_register(YMM3, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fe5bda             vcvttps2dq ymm3,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fe5bda             vcvttps2dq ymm3,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        {
            rt::local!(t_2, Operand256);
            t.assm.vcvttps2dq_ymm_register_operand(
                YMM3,
                ({
                    t_2.construct(RBX, RCX, ScaleFactor::Times4, 10000);
                    t_2
                })
                .base,
            );
        }
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fe5b9c8b10270000   vcvttps2dq ymm3,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fe5b9c8b10270000   vcvttps2dq ymm3,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vperm2f128(YMM1, YMM2, YMM3, 2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e36d06cb02         vperm2f128 ymm1,ymm2,ymm3,0x2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e36d06cb02         vperm2f128 ymm1,ymm2,ymm3,0x2\" == t.InstructionDecode()");
        // vcmp
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpeqps_ymm_register(YMM5, YMM4, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5dcc2e900           vcmpps ymm5,ymm4,ymm1,(eq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5dcc2e900           vcmpps ymm5,ymm4,ymm1,(eq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpltpd_ymm_register_operand(YMM5, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ddc2ac8b1027000001 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(lt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5ddc2ac8b1027000001 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(lt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmplepd_ymm_register(YMM5, YMM4, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ddc2e902           vcmppd ymm5,ymm4,ymm1,(le)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5ddc2e902           vcmppd ymm5,ymm4,ymm1,(le)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpunordps_ymm_register_operand(YMM5, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5dcc2ac8b1027000003 vcmpps ymm5,ymm4,[rbx+rcx*4+0x2710],(unord)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5dcc2ac8b1027000003 vcmpps ymm5,ymm4,[rbx+rcx*4+0x2710],(unord)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpneqps_ymm_register(YMM5, YMM4, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5dcc2e904           vcmpps ymm5,ymm4,ymm1,(neq)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5dcc2e904           vcmpps ymm5,ymm4,ymm1,(neq)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnltpd_ymm_register(YMM5, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ddc2ac8b1027000005 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(nlt)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5ddc2ac8b1027000005 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(nlt)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpnlepd_ymm_register(YMM5, YMM4, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5ddc2ac8b1027000006 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(nle)".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5ddc2ac8b1027000006 vcmppd ymm5,ymm4,[rbx+rcx*4+0x2710],(nle)\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcmpgeps_ymm_register(YMM5, YMM4, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5dcc2e90d           vcmpps ymm5,ymm4,ymm1,(ge)".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5dcc2e90d           vcmpps ymm5,ymm4,ymm1,(ge)\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vptest_ymm_register(YMM7, YMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d17f9           vptest ymm7,ymm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d17f9           vptest ymm7,ymm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vptest_ymm_register_operand(YMM10, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4627d17948b10270000 vptest ymm10,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4627d17948b10270000 vptest ymm10,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        // SSE2_UNOP
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtpd_ymm_register(YMM1, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd51ca             vsqrtpd ymm1,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fd51ca             vsqrtpd ymm1,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vsqrtpd_ymm_register_operand(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd518c8b10270000   vsqrtpd ymm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fd518c8b10270000   vsqrtpd ymm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtpd2ps_ymm_register(XMM3, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd5adc             vcvtpd2ps xmm3,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fd5adc             vcvtpd2ps xmm3,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtpd2ps_operand256(XMM4, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd5aa48b10270000   vcvtpd2ps xmm4,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fd5aa48b10270000   vcvtpd2ps xmm4,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2dq_ymm_register(YMM3, YMM4);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd5bdc             vcvtps2dq ymm3,ymm4".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c5fd5bdc             vcvtps2dq ymm3,ymm4\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvtps2dq_ymm_register_operand(YMM5, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c5fd5bac8b10270000   vcvtps2dq ymm5,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c5fd5bac8b10270000   vcvtps2dq ymm5,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttpd2dq_ymm_register(XMM7, YMM8);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c17de6f8           vcvttpd2dq xmm7,ymm8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c17de6f8           vcvttpd2dq xmm7,ymm8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vcvttpd2dq_operand256(XMM9, {
            rt::local!(v = Operand256::construct(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c57de68c8b10270000   vcvttpd2dq xmm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c57de68c8b10270000   vcvttpd2dq xmm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        if !CpuFeatures::is_supported(CpuFeature::AVX2) {
            return;
        }
        // Short immediate instructions
        t.m().prev_offset = t.pc_offset();
        t.assm.vbroadcastss_ymm_register_xmm_register(YMM2, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d18d1           vbroadcastss ymm2,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d18d1           vbroadcastss ymm2,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vbroadcastsd_xmm_register(YMM6, XMM1);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d19f1           vbroadcastsd ymm6,xmm1".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d19f1           vbroadcastsd ymm6,xmm1\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpbroadcastb::<Operand>(YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d789c8b10270000 vpbroadcastb ymm3,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d789c8b10270000 vpbroadcastb ymm3,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpbroadcastw::<XMMRegister>(YMM2, XMM3);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d79d3           vpbroadcastw ymm2,xmm3".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d79d3           vpbroadcastw ymm2,xmm3\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpbroadcastd::<XMMRegister>(YMM7, XMM8);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c27d58f8           vpbroadcastd ymm7,xmm8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c27d58f8           vpbroadcastd ymm7,xmm8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpbroadcastd::<Operand>(YMM9, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4627d588c8b10270000 vpbroadcastd ymm9,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4627d588c8b10270000 vpbroadcastd ymm9,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsb_ymm_register(YMM1, YMM2);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d1cca           vpabsb ymm1,ymm2".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d1cca           vpabsb ymm1,ymm2\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsb_ymm_register_operand(YMM3, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d1c9c8b10270000 vpabsb ymm3,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d1c9c8b10270000 vpabsb ymm3,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsw_ymm_register(YMM6, YMM5);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d1df5           vpabsw ymm6,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d1df5           vpabsw ymm6,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpabsd_ymm_register(YMM7, YMM10);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4c27d1efa           vpabsd ymm7,ymm10".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4c27d1efa           vpabsd ymm7,ymm10\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovmskb_ymm_register(R10, YMM9);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4417dd7d1           vpmovmskb r10,ymm9".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4417dd7d1           vpmovmskb r10,ymm9\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpermq_ymm_register(YMM5, YMM3, 0xD8);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e3fd00ebd8         vpermq ymm5,ymm3,0xd8".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e3fd00ebd8         vpermq ymm5,ymm3,0xd8\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpermq(
            YMM8,
            {
                rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
                *v
            },
            0x1E,
        );
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c463fd00848b102700001e vpermq ymm8,[rbx+rcx*4+0x2710],0x1e".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c463fd00848b102700001e vpermq ymm8,[rbx+rcx*4+0x2710],0x1e\" == t.InstructionDecode()"
        );
        // SSE4_UNOP
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxbw_ymm_register_xmm_register(YMM6, YMM5.base);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d20f5           vpmovsxbw ymm6,ymm5".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4e27d20f5           vpmovsxbw ymm6,ymm5\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxwd_ymm_register(YMM1, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d238c8b10270000 vpmovsxwd ymm1,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d238c8b10270000 vpmovsxwd ymm1,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovsxdq_ymm_register_xmm_register(YMM14, YMM6.base);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4627d25f6           vpmovsxdq ymm14,ymm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4627d25f6           vpmovsxdq ymm14,ymm6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbw_ymm_register(YMM0, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d30848b10270000 vpmovzxbw ymm0,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d30848b10270000 vpmovzxbw ymm0,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxbd_ymm_register_xmm_register(YMM14, YMM6.base);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4627d31f6           vpmovzxbd ymm14,ymm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4627d31f6           vpmovzxbd ymm14,ymm6\" == t.InstructionDecode()");
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxwd_ymm_register(YMM7, {
            rt::local!(v = Operand::construct_with_index(RBX, RCX, ScaleFactor::Times4, 10000));
            *v
        });
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4e27d33bc8b10270000 vpmovzxwd ymm7,[rbx+rcx*4+0x2710]".p(), t_2)
        };
        rt::check!(
            _cmp,
            v8_fatal,
            c"\"c4e27d33bc8b10270000 vpmovzxwd ymm7,[rbx+rcx*4+0x2710]\" == t.InstructionDecode()"
        );
        t.m().prev_offset = t.pc_offset();
        t.assm.vpmovzxdq_ymm_register_xmm_register(YMM8, YMM6.base);
        let _cmp: bool = {
            rt::object!(string, t_2 = t.instruction_decode());
            cmp_eq_impl_str(c"c4627d35c6           vpmovzxdq ymm8,ymm6".p(), t_2)
        };
        rt::check!(_cmp, v8_fatal, c"\"c4627d35c6           vpmovzxdq ymm8,ymm6\" == t.InstructionDecode()");
    }
}

pub static DISASM_X64_TEST_DISASM_X64_YMM_REGISTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_disasm_x64_test_disasm_x64_ymm_register_test_test_info() {
    *DISASM_X64_TEST_DISASM_X64_YMM_REGISTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DisasmX64Test".p(), rt::zeroed!(allocator<i8>))).0), c"DisasmX64YMMRegister".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1569)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1569), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/assembler/disasm-x64-unittest.cc".p(), 1569), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDisasmX64TestDisasmX64YMMRegisterTest>(TestFactoryImpl::<DisasmX64TestDisasmX64YMMRegisterTest>::new_disasm_x64_test_disasm_x64_ymm_register_test())).0).release().cast())
    };
}

impl DisasmX64TestDisasmX64YMMRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DISASM_X64_TEST_DISASM_X64_YMM_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisasmX64TestDisasmX64YMMRegisterTestVtable {
    pub destroy: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest),
    pub delete: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest),
    pub set_up: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest),
    pub tear_down: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest),
    pub test_body: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest),
    pub setup: unsafe fn(*mut DisasmX64TestDisasmX64YMMRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISASM_X64_TEST_DISASM_X64_YMM_REGISTER_TEST_VTABLE: rt::Const<(
    rt::VTable<DisasmX64TestDisasmX64YMMRegisterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DisasmX64TestDisasmX64YMMRegisterTestVtable {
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
