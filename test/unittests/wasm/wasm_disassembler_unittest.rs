// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-disassembler-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_172b, unique_ptr_24b8, unique_ptr_2f08, unique_ptr_34e2, unique_ptr_398e,
    unique_ptr_4688, unique_ptr_6c32, unique_ptr_8909, unique_ptr_97fa, unique_ptr_OffsetsProvider, unique_ptr_a683,
    unique_ptr_acd3, unique_ptr_de9a,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_i32};
use crate::lib::regex::{ECMAScript, match_default, regex, regex_replace_regex_traits_i8_febd};
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::vector::{base_ArrayVector_T_243_66e3b, base_Vector_d161b};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::module_decoder::DecodeWasmModuleForDisassembler;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::wasm_disassembler_impl::{AllocateOffsetsProvider, Indentation, ModuleDisassembler};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmDisassemblerTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTest),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_vtable {
            destroy: WasmDisassemblerTest::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WasmDisassemblerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

/// Code that is shared for all tests, the only difference is the input module
/// and expected disassembler output.
pub unsafe fn CheckDisassemblerOutput(module_bytes: base_Vector_d161b<u8>, expected_output: *mut basic_string<i8>) {
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    let mut offsets = AllocateOffsetsProvider();
    let _offsets = rt::guard(&raw mut offsets);
    rt::local!(module_result, Result_<shared_ptr<WasmModule>>);
    DecodeWasmModuleForDisassembler(module_result, module_bytes, offsets.get() as *mut ITracer);
    let _module_result = rt::guard(module_result);
    {
        let mut gtest_are_ = AssertionResultExpectation {
            assertion_result: AssertionResult::new_bool_0(Result_::<shared_ptr<WasmModule>>::ok(module_result)),
            expected_result: true,
        };
        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_4, AssertHelper);
                Message::ctor(t_1.p());
                let a_3 = Message::op_shl_u32(
                    Message::op_shl_i8_array_ref::<12>(
                        Message::op_shl_string(
                            Message::op_shl_i8_array_ref::<17>(
                                t_1.live(),
                                c"Decoding error: ".as_ptr() as *const [i8; 17],
                            ),
                            WasmError::message(Result_::<shared_ptr<WasmModule>>::error_const(module_result)),
                        ),
                        c" at offset ".as_ptr() as *const [i8; 12],
                    ),
                    WasmError::offset(Result_::<shared_ptr<WasmModule>>::error_const(module_result)),
                ) as *const Message;
                AssertHelper::ctor_string_view(
                    t_4.p(),
                    TestPartResult::kFatalFailure,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                        __size_: 55,
                        _of: std::marker::PhantomData,
                    },
                    30,
                    <basic_string<i8>>::to_string_view({
                        GetBoolAssertionFailureMessage(
                            t_5.p(),
                            &raw const gtest_are_.assertion_result,
                            c"module_result.ok()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_5.live()
                    }),
                );
                AssertHelper::op_assign(t_4.live(), a_3);
            }
            return;
        }
    }
    let module = (*Result_::<shared_ptr<WasmModule>>::value_const(module_result)).get();
    let wire_bytes = ModuleWireBytes::new(module_bytes);
    rt::local!(names, NamesProvider);
    NamesProvider::ctor(names, module, module_bytes);
    let _names = rt::guard(names);
    rt::local!(output_sb, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(output_sb);
    let _output_sb = rt::guard(output_sb);
    let kNoOffsets = false;
    rt::local!(md, ModuleDisassembler);
    ModuleDisassembler::ctor(
        md,
        output_sb,
        module,
        names,
        wire_bytes,
        allocator,
        unique_ptr_OffsetsProvider::new(&raw mut offsets),
        std::ptr::null_mut::<vector_i32>(),
    );
    let _md = rt::guard(md);
    let max_mb: usize = 100; // Even 1 would be enough.
    ModuleDisassembler::PrintModule(md, Indentation::new(0, 2), max_mb);
    rt::local!(output, ostringstream);
    ostringstream::ctor(output);
    let _output = rt::guard(output);
    MultiLineStringBuilder::WriteTo(output_sb, output as *mut ostream, kNoOffsets, std::ptr::null_mut::<vector_BigO>());
    // Remove comment lines from expected output since they cannot be recovered
    // by a disassembler.
    // They were also used as part of the C++/WAT polyglot trick described below.
    rt::local!(comment_regex, regex);
    regex::ctor_i8_ptr(comment_regex, c" *;;[^\\n]*\\n?".as_ptr(), ECMAScript);
    let _comment_regex = rt::guard(comment_regex);
    {
        rt::temp!(t_6, basic_string<i8>);
        regex_replace_regex_traits_i8_febd(t_6.p(), expected_output, comment_regex, rt::EMPTY.as_ptr(), match_default);
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(expected_output, t_6.live());
    }
    let mut output_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t_7, basic_string<i8>);
        ostringstream::str__const(t_7.p(), output);
        regex_replace_regex_traits_i8_febd(
            &raw mut output_str,
            t_7.live(),
            comment_regex,
            rt::EMPTY.as_ptr(),
            match_default,
        );
    }
    let _output_str = rt::guard(&raw mut output_str);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_string_string(
            &raw mut gtest_ar,
            c"expected_output".as_ptr(),
            c"output_str".as_ptr(),
            expected_output,
            &raw const output_str,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_8, Message);
                rt::temp!(t_10, AssertHelper);
                Message::ctor(t_8.p());
                let a_9 = t_8.live() as *const Message;
                AssertHelper::ctor(
                    t_10.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                    56,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_10.live(), a_9);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Mvp_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Mvp_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Mvp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Mvp_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Mvp_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Mvp_Test_vtable {
            destroy: WasmDisassemblerTest_Mvp_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Mvp_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Mvp_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Mvp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // If you want to extend this test (and the other tests below):
        // 1. Modify the included .wat.inc file(s), e.g., add more instructions.
        // 2. Convert the Wasm text file to a Wasm binary with `wat2wasm`.
        // 3. Convert the Wasm binary to an array init expression with
        // `wami --full-hexdump` and paste it into the included file below.
        // One liner example (Linux):
        // wat2wasm wasm-disassembler-unittest-mvp.wat.inc --output=-
        // | wami --full-hexdump
        // | head -n-1 | tail -n+2 > wasm-disassembler-unittest-mvp.wasm.inc
        // Little trick: polyglot C++/WebAssembly text file.
        // We want to include the expected disassembler text output as a string into
        // this test (instead of reading it from the file at runtime, which would make
        // it dependent on the current working directory).
        // At the same time, we want the included file itself to be valid WAT, such
        // that it can be processed e.g. by wat2wasm to build the module bytes above.
        // For that to work, we abuse that ;; starts a line comment in WAT, but at
        // the same time, ;; in C++ are just two empty statements, which are no
        // harm when including the file here either.
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; Imports.\n  (global $env.imported_global (;0;) (import \"env\" \"imported_global\") i32)\n  (func $env.imported_function (;0;) (import \"env\" \"imported_function\"))\n  ;; Table and memory sections.\n  (table $table0 4 funcref)\n  (memory $memory0 0 1)\n  ;; Non-imported globals: mutable, non-mutable, exported.\n  (global $global1 (mut i32) (i32.const 0))\n  (global $global2 i32 (global.get $env.imported_global))\n  (global $exported_global (;3;) (export \"exported_global\") i64 (i64.const 0))\n  ;; Element section for table initialization.\n  (elem $elem0 (i32.const 0) (ref func) (ref.func $env.imported_function) (ref.func $func1) (ref.func $func1) (ref.func $func3))\n  ;; Instructions on globals, locals, parameters.\n  (func $func1 (param $var0 i32)\n    (local $var1 i64)\n    local.get $var0\n    local.tee $var0\n    local.set $var0\n    local.get $var1\n    local.tee $var1\n    local.set $var1\n    global.get $global1\n    global.set $global1\n  )\n  ;; i32 operations.\n  (func $func2 (result i32)\n    ;; Comparisons and constant literals.\n    i32.const 0\n    i32.eqz\n    i32.const 1\n    i32.eq\n    i32.const -1\n    i32.ne\n    i32.const 2147483647\n    i32.lt_s\n    i32.const -2147483648\n    i32.lt_u\n    i32.const 0\n    i32.gt_s\n    i32.const 0\n    i32.gt_u\n    i32.const 0\n    i32.le_s\n    i32.const 0\n    i32.le_u\n    i32.const 0\n    i32.ge_s\n    i32.const 0\n    i32.ge_u\n    ;; Bitcounting.\n    i32.clz\n    i32.ctz\n    i32.popcnt\n    ;; Arithmetic and logic.\n    i32.const 0\n    i32.add\n    i32.const 0\n    i32.sub\n    i32.const 0\n    i32.mul\n    i32.const 0\n    i32.div_s\n    i32.const 0\n    i32.div_u\n    i32.const 0\n    i32.rem_s\n    i32.const 0\n    i32.rem_u\n    i32.const 0\n    i32.and\n    i32.const 0\n    i32.or\n    i32.const 0\n    i32.xor\n    i32.const 0\n    i32.shl\n    i32.const 0\n    i32.shr_s\n    i32.const 0\n    i32.shr_u\n    i32.const 0\n    i32.rotl\n    i32.const 0\n    i32.rotr\n    drop\n    ;; Conversions.\n    i64.const 0\n    i32.wrap_i64\n    drop\n    f32.const 0.0\n    i32.trunc_f32_s\n    drop\n    f32.const 0.0\n    i32.trunc_f32_u\n    drop\n    f64.const 0.0\n    i32.trunc_f64_s\n    drop\n    f64.const 0.0\n    i32.trunc_f64_u\n    drop\n    f32.const 0.0\n    i32.reinterpret_f32\n    i32.extend8_s\n    i32.extend16_s\n  )\n  ;; i64 operations.\n  (func $func3 (result i64)\n    ;; Comparisons and constant literals.\n    i64.const 0\n    i64.eqz\n    drop\n    i64.const 1\n    i64.const -1\n    i64.eq\n    drop\n    i64.const -9223372036854775808\n    i64.const 9223372036854775807\n    i64.ne\n    drop\n    i64.const 0\n    i64.const 0\n    i64.lt_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.lt_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.gt_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.gt_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.le_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.le_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.ge_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.ge_u\n    drop\n    ;; Bitcounting.\n    i64.const 0\n    i64.clz\n    i64.ctz\n    i64.popcnt\n    ;; Arithmetic and logic.\n    i64.const 0\n    i64.add\n    i64.const 0\n    i64.sub\n    i64.const 0\n    i64.mul\n    i64.const 0\n    i64.div_s\n    i64.const 0\n    i64.div_u\n    i64.const 0\n    i64.rem_s\n    i64.const 0\n    i64.rem_u\n    i64.const 0\n    i64.and\n    i64.const 0\n    i64.or\n    i64.const 0\n    i64.xor\n    i64.const 0\n    i64.shl\n    i64.const 0\n    i64.shr_s\n    i64.const 0\n    i64.shr_u\n    i64.const 0\n    i64.rotl\n    i64.const 0\n    i64.rotr\n    drop\n    ;; Conversions.\n    i32.const 0\n    i64.extend_i32_s\n    drop\n    i32.const 0\n    i64.extend_i32_u\n    drop\n    f32.const 0.0\n    i64.trunc_f32_s\n    drop\n    f32.const 0.0\n    i64.trunc_f32_u\n    drop\n    f64.const 0.0\n    i64.trunc_f64_s\n    drop\n    f64.const 0.0\n    i64.trunc_f64_u\n    drop\n    f64.const 0.0\n    i64.reinterpret_f64\n    i64.extend8_s\n    i64.extend16_s\n    i64.extend32_s\n  )\n  ;; f32 operations.\n  (func $func4 (result f32)\n    ;; Comparisons and constant literals.\n    f32.const 0.0\n    f32.const -0.0\n    f32.eq\n    drop\n    f32.const 1\n    f32.const -1\n    f32.ne\n    drop\n    f32.const inf\n    f32.const -inf\n    f32.lt\n    drop\n    f32.const nan\n    f32.const -nan\n    f32.gt\n    drop\n    ;; Non-canonical NaN encodings.\n    f32.const +nan:0x1\n    f32.const +nan:0xfffff\n    f32.le\n    drop\n    ;; TODO(dlehmann): Change to `0.1`, once `ImmediatesPrinter` is improved to\n    ;; print floats as shortest round-trippable decimal representation.\n    f32.const 0.100000001\n    f32.const 1234567.5\n    f32.ge\n    drop\n    ;; Arithmetic.\n    f32.const 0.0\n    f32.abs\n    f32.neg\n    f32.ceil\n    f32.floor\n    f32.trunc\n    f32.nearest\n    f32.sqrt\n    f32.const 0.0\n    f32.add\n    f32.const 0.0\n    f32.sub\n    f32.const 0.0\n    f32.mul\n    f32.const 0.0\n    f32.div\n    f32.const 0.0\n    f32.min\n    f32.const 0.0\n    f32.max\n    f32.const 0.0\n    f32.copysign\n    drop\n    ;; Conversions.\n    i32.const 0\n    f32.convert_i32_s\n    drop\n    i32.const 0\n    f32.convert_i32_u\n    drop\n    i64.const 0\n    f32.convert_i64_s\n    drop\n    i64.const 0\n    f32.convert_i64_u\n    drop\n    f64.const 0.0\n    f32.demote_f64\n    drop\n    i32.const 0\n    f32.reinterpret_i32\n  )\n  ;; f64 operations.\n  (func $func5 (result f64)\n    ;; Comparisons and constant literals.\n    f64.const 0.0\n    f64.const -0.0\n    f64.eq\n    drop\n    f64.const 1\n    f64.const -1\n    f64.ne\n    drop\n    f64.const inf\n    f64.const -inf\n    f64.lt\n    drop\n    f64.const nan\n    f64.const -nan\n    f64.gt\n    drop\n    ;; Non-canonical NaN encodings.\n    f64.const +nan:0x1\n    f64.const +nan:0xfffffffffffff\n    f64.le\n    drop\n    f64.const 0.1\n    f64.const 1234567.5\n    f64.ge\n    drop\n    ;; Arithmetic.\n    f64.const 0.0\n    f64.abs\n    f64.neg\n    f64.ceil\n    f64.floor\n    f64.trunc\n    f64.nearest\n    f64.sqrt\n    f64.const 0.0\n    f64.add\n    f64.const 0.0\n    f64.sub\n    f64.const 0.0\n    f64.mul\n    f64.const 0.0\n    f64.div\n    f64.const 0.0\n    f64.min\n    f64.const 0.0\n    f64.max\n    f64.const 0.0\n    f64.copysign\n    drop\n    ;; Conversions.\n    i32.const 0\n    f64.convert_i32_s\n    drop\n    i32.const 0\n    f64.convert_i32_u\n    drop\n    i64.const 0\n    f64.convert_i64_s\n    drop\n    i64.const 0\n    f64.convert_i64_u\n    drop\n    f32.const 0.0\n    f64.promote_f32\n    drop\n    i64.const 0\n    f64.reinterpret_i64\n  )\n  ;; Control-flow.\n  (func $func6\n    ;; Calls and return.\n    call $func7\n    i64.const 0\n    i32.const 0\n    call_indirect (param i64) (result f64)\n    return\n    ;; Blocks and loops, with and without block type.\n    block $label0\n      loop $label1\n        block (result i64)\n          loop $label2 (result i64)\n            ;; Branches\n            br $label0\n            i32.const 0\n            br_if $label1\n            i32.const 0\n            br_table $label0 $label1 $label1 $label2\n            i64.const 0\n          end $label2\n        end\n        drop\n      end $label1\n    end $label0\n    ;; Select and if.\n    i64.const 0\n    i64.const 1\n    i32.const 0\n    select\n    drop\n    i32.const 0\n    if (result i64)\n      i64.const 0\n    else\n      i64.const 1\n    end\n    drop\n  )\n  ;; Memory operations.\n  (func $func7\n    ;; Loads.\n    i32.const 0\n    i32.load\n    drop\n    i32.const 0\n    ;; Non-default memargs.\n    i64.load offset=3\n    drop\n    i32.const 0\n    f32.load align=2\n    drop\n    i32.const 0\n    f64.load offset=3 align=4\n    drop\n    i32.const 0\n    i32.load8_s\n    drop\n    i32.const 0\n    i32.load8_u\n    drop\n    i32.const 0\n    i32.load16_s\n    drop\n    i32.const 0\n    i32.load16_u\n    drop\n    i32.const 0\n    i64.load8_s\n    drop\n    i32.const 0\n    i64.load8_u\n    drop\n    i32.const 0\n    i64.load16_s\n    drop\n    i32.const 0\n    i64.load16_u\n    drop\n    i32.const 0\n    i64.load32_s\n    drop\n    i32.const 0\n    i64.load32_u\n    drop\n    ;; Stores.\n    i32.const 0\n    i32.const 0\n    i32.store\n    i32.const 0\n    i64.const 0\n    i64.store\n    i32.const 0\n    f32.const 0.0\n    f32.store\n    i32.const 0\n    f64.const 0.0\n    f64.store\n    i32.const 0\n    i32.const 0\n    i32.store8\n    i32.const 0\n    i32.const 0\n    i32.store16\n    i32.const 0\n    i64.const 0\n    i64.store8\n    i32.const 0\n    i64.const 0\n    i64.store16\n    i32.const 0\n    i64.const 0\n    i64.store32\n    ;; Other memory instructions.\n    memory.size\n    memory.grow\n    drop\n  )\n  ;; Other instructions. (Also an exported function.)\n  (func $exported_function (;8;) (export \"exported_function\")\n    nop\n    unreachable\n  )\n  ;; Data and element sections.\n  (data (global.get $env.imported_global) \"foo\\0a\\00\")\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 1187>(WasmDisassemblerTest_Mvp_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Mvp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Mvp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Mvp_Test_test_info_() {
    *WasmDisassemblerTest_Mvp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4688);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Mvp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                59,
            ),
            unique_ptr_4688::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Mvp_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Mvp_Test,
                >::internal_new_24ea3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Mvp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// If you want to extend this test (and the other tests below):
/// 1. Modify the included .wat.inc file(s), e.g., add more instructions.
/// 2. Convert the Wasm text file to a Wasm binary with `wat2wasm`.
/// 3. Convert the Wasm binary to an array init expression with
/// `wami --full-hexdump` and paste it into the included file below.
/// One liner example (Linux):
/// wat2wasm wasm-disassembler-unittest-mvp.wat.inc --output=-
/// | wami --full-hexdump
/// | head -n-1 | tail -n+2 > wasm-disassembler-unittest-mvp.wasm.inc
pub static WasmDisassemblerTest_Mvp_Test_TestBody_module_bytes: rt::Const<[u8; 1187]> = rt::Const::new([
    0, 97, 115, 109, 1, 0, 0, 0, 1, 29, 7, 96, 0, 0, 96, 1, 127, 0, 96, 0, 1, 127, 96, 0, 1, 126, 96, 0, 1, 125, 96, 0,
    1, 124, 96, 1, 126, 1, 124, 2, 48, 2, 3, 101, 110, 118, 15, 105, 109, 112, 111, 114, 116, 101, 100, 95, 103, 108,
    111, 98, 97, 108, 3, 127, 0, 3, 101, 110, 118, 17, 105, 109, 112, 111, 114, 116, 101, 100, 95, 102, 117, 110, 99,
    116, 105, 111, 110, 0, 0, 3, 9, 8, 1, 2, 3, 4, 5, 0, 0, 0, 4, 4, 1, 112, 0, 4, 5, 4, 1, 1, 0, 1, 6, 16, 3, 127, 1,
    65, 0, 11, 127, 0, 35, 0, 11, 126, 0, 66, 0, 11, 7, 39, 2, 15, 101, 120, 112, 111, 114, 116, 101, 100, 95, 103,
    108, 111, 98, 97, 108, 3, 3, 17, 101, 120, 112, 111, 114, 116, 101, 100, 95, 102, 117, 110, 99, 116, 105, 111, 110,
    0, 8, 9, 10, 1, 0, 65, 0, 11, 4, 0, 1, 1, 3, 10, 220, 7, 8, 20, 1, 1, 126, 32, 0, 34, 0, 33, 0, 32, 1, 34, 1, 33,
    1, 35, 1, 36, 1, 11, 140, 1, 0, 65, 0, 69, 65, 1, 70, 65, 127, 71, 65, 255, 255, 255, 255, 7, 72, 65, 128, 128,
    128, 128, 120, 73, 65, 0, 74, 65, 0, 75, 65, 0, 76, 65, 0, 77, 65, 0, 78, 65, 0, 79, 103, 104, 105, 65, 0, 106, 65,
    0, 107, 65, 0, 108, 65, 0, 109, 65, 0, 110, 65, 0, 111, 65, 0, 112, 65, 0, 113, 65, 0, 114, 65, 0, 115, 65, 0, 116,
    65, 0, 117, 65, 0, 118, 65, 0, 119, 65, 0, 120, 26, 66, 0, 167, 26, 67, 0, 0, 0, 0, 168, 26, 67, 0, 0, 0, 0, 169,
    26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 170, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 171, 26, 67, 0, 0, 0, 0, 188, 192, 193, 11,
    192, 1, 0, 66, 0, 80, 26, 66, 1, 66, 127, 81, 26, 66, 128, 128, 128, 128, 128, 128, 128, 128, 128, 127, 66, 255,
    255, 255, 255, 255, 255, 255, 255, 255, 0, 82, 26, 66, 0, 66, 0, 83, 26, 66, 0, 66, 0, 84, 26, 66, 0, 66, 0, 85,
    26, 66, 0, 66, 0, 86, 26, 66, 0, 66, 0, 87, 26, 66, 0, 66, 0, 88, 26, 66, 0, 66, 0, 89, 26, 66, 0, 66, 0, 90, 26,
    66, 0, 121, 122, 123, 66, 0, 124, 66, 0, 125, 66, 0, 126, 66, 0, 127, 66, 0, 128, 66, 0, 129, 66, 0, 130, 66, 0,
    131, 66, 0, 132, 66, 0, 133, 66, 0, 134, 66, 0, 135, 66, 0, 136, 66, 0, 137, 66, 0, 138, 26, 65, 0, 172, 26, 65, 0,
    173, 26, 67, 0, 0, 0, 0, 174, 26, 67, 0, 0, 0, 0, 175, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 176, 26, 68, 0, 0, 0, 0, 0,
    0, 0, 0, 177, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 189, 194, 195, 196, 11, 159, 1, 0, 67, 0, 0, 0, 0, 67, 0, 0, 0, 128,
    91, 26, 67, 0, 0, 128, 63, 67, 0, 0, 128, 191, 92, 26, 67, 0, 0, 128, 127, 67, 0, 0, 128, 255, 93, 26, 67, 0, 0,
    192, 127, 67, 0, 0, 192, 255, 94, 26, 67, 1, 0, 128, 127, 67, 255, 255, 143, 127, 95, 26, 67, 205, 204, 204, 61,
    67, 60, 180, 150, 73, 96, 26, 67, 0, 0, 0, 0, 139, 140, 141, 142, 143, 144, 145, 67, 0, 0, 0, 0, 146, 67, 0, 0, 0,
    0, 147, 67, 0, 0, 0, 0, 148, 67, 0, 0, 0, 0, 149, 67, 0, 0, 0, 0, 150, 67, 0, 0, 0, 0, 151, 67, 0, 0, 0, 0, 152,
    26, 65, 0, 178, 26, 65, 0, 179, 26, 66, 0, 180, 26, 66, 0, 181, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 182, 26, 65, 0,
    190, 11, 235, 1, 0, 68, 0, 0, 0, 0, 0, 0, 0, 0, 68, 0, 0, 0, 0, 0, 0, 0, 128, 97, 26, 68, 0, 0, 0, 0, 0, 0, 240,
    63, 68, 0, 0, 0, 0, 0, 0, 240, 191, 98, 26, 68, 0, 0, 0, 0, 0, 0, 240, 127, 68, 0, 0, 0, 0, 0, 0, 240, 255, 99, 26,
    68, 0, 0, 0, 0, 0, 0, 248, 127, 68, 0, 0, 0, 0, 0, 0, 248, 255, 100, 26, 68, 1, 0, 0, 0, 0, 0, 240, 127, 68, 255,
    255, 255, 255, 255, 255, 255, 127, 101, 26, 68, 154, 153, 153, 153, 153, 153, 185, 63, 68, 0, 0, 0, 128, 135, 214,
    50, 65, 102, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 153, 154, 155, 156, 157, 158, 159, 68, 0, 0, 0, 0, 0, 0, 0, 0, 160,
    68, 0, 0, 0, 0, 0, 0, 0, 0, 161, 68, 0, 0, 0, 0, 0, 0, 0, 0, 162, 68, 0, 0, 0, 0, 0, 0, 0, 0, 163, 68, 0, 0, 0, 0,
    0, 0, 0, 0, 164, 68, 0, 0, 0, 0, 0, 0, 0, 0, 165, 68, 0, 0, 0, 0, 0, 0, 0, 0, 166, 26, 65, 0, 183, 26, 65, 0, 184,
    26, 66, 0, 185, 26, 66, 0, 186, 26, 67, 0, 0, 0, 0, 187, 26, 66, 0, 191, 11, 60, 0, 16, 7, 66, 0, 65, 0, 17, 6, 0,
    15, 2, 64, 3, 64, 2, 126, 3, 126, 12, 3, 65, 0, 13, 2, 65, 0, 14, 3, 3, 2, 2, 0, 66, 0, 11, 11, 26, 11, 11, 66, 0,
    66, 1, 65, 0, 27, 26, 65, 0, 4, 126, 66, 0, 5, 66, 1, 11, 26, 11, 164, 1, 0, 65, 0, 40, 2, 0, 26, 65, 0, 41, 3, 3,
    26, 65, 0, 42, 1, 0, 26, 65, 0, 43, 2, 3, 26, 65, 0, 44, 0, 0, 26, 65, 0, 45, 0, 0, 26, 65, 0, 46, 1, 0, 26, 65, 0,
    47, 1, 0, 26, 65, 0, 48, 0, 0, 26, 65, 0, 49, 0, 0, 26, 65, 0, 50, 1, 0, 26, 65, 0, 51, 1, 0, 26, 65, 0, 52, 2, 0,
    26, 65, 0, 53, 2, 0, 26, 65, 0, 65, 0, 54, 2, 0, 65, 0, 66, 0, 55, 3, 0, 65, 0, 67, 0, 0, 0, 0, 56, 2, 0, 65, 0,
    68, 0, 0, 0, 0, 0, 0, 0, 0, 57, 3, 0, 65, 0, 65, 0, 58, 0, 0, 65, 0, 65, 0, 59, 1, 0, 65, 0, 66, 0, 60, 0, 0, 65,
    0, 66, 0, 61, 1, 0, 65, 0, 66, 0, 62, 2, 0, 63, 0, 64, 0, 26, 11, 4, 0, 1, 0, 11, 11, 11, 1, 0, 35, 0, 11, 5, 102,
    111, 111, 10, 0,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Names_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Names_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Names_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Names_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Names_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Names_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Names_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Names_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Names_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Names_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Names_Test_vtable {
            destroy: WasmDisassemblerTest_Names_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Names_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Names_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Names_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // You can create a binary with a custom name section from the text format via
        // `wat2wasm --debug-names`.
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; TODO(jkummerow): This type name is missing from the disassembler ouput.\n  ;; (type $type_with_name (;0;) (func (param f32)))\n  (global $imported_global_with_name (;0;) (import \"env\" \"imported_global\") i32)\n  (func $imported_function_with_name (;0;) (import \"env\" \"imported_function\"))\n  (table $table_with_name (;0;) 0 funcref)\n  (memory $memory_with_name (;0;) 0)\n  (global $global_with_name (;1;) i32 (i32.const 0))\n  (global $exported_global_with_name (;2;) (export \"exported_global\") i32 (i32.const 0))\n  (elem $elem_with_name (;0;) (ref func) (ref.func $function_with_name))\n  (func $function_with_name (;1;) (param $param_with_name_1 (;0;) i32) (param $param_with_name_2 (;1;) i32) (param $param_with_name_3 (;2;) i64)\n    local.get $param_with_name_1\n    drop\n    local.get $param_with_name_2\n    drop\n    local.get $param_with_name_3\n    drop\n  )\n  (func $exported_function_with_name (;2;) (export \"exported_function\")\n    ;; Local variables.\n    (local $local_with_name_1 i32)\n    (local $local_with_name_2 i32)\n    (local $local_with_name_3 i64)\n    local.get $local_with_name_1\n    drop\n    local.get $local_with_name_2\n    drop\n    local.get $local_with_name_3\n    drop\n  )\n  ;; TODO(jkummerow): Functions with a named type are printed with their type\n  ;; inline instead of as follows.\n  ;; (func $another_function (;3;) (type $type_with_name)\n  ;; )\n  ;; For compatibility with the legacy DevTools behavior, we don't print data\n  ;; segment names. If we change that, uncomment the following line.\n  ;; (data $data_with_name (;0;) (i32.const 0) \"foo\\0a\\00\")\n  (data (i32.const 0) \"foo\\0a\\00\")\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 538>(WasmDisassemblerTest_Names_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Names_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Names_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Names_Test_test_info_() {
    *WasmDisassemblerTest_Names_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f08);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Names".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    88,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                88,
            ),
            unique_ptr_2f08::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Names_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Names_Test,
                >::internal_new_a2d40(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Names_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// You can create a binary with a custom name section from the text format via
/// `wat2wasm --debug-names`.
pub static WasmDisassemblerTest_Names_Test_TestBody_module_bytes: rt::Const<[u8; 538]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x0a, 2, 0x60, 0, 0, 0x60, 3, 0x7f, 0x7f, 0x7e, 0, 2, 0x30, 2, 3, 0x65, 0x6e,
    0x76, 0x0f, 0x69, 0x6d, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x67, 0x6c, 0x6f, 0x62, 0x61, 0x6c, 3, 0x7f, 0,
    3, 0x65, 0x6e, 0x76, 0x11, 0x69, 0x6d, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x66, 0x75, 0x6e, 0x63, 0x74,
    0x69, 0x6f, 0x6e, 0, 0, 3, 3, 2, 1, 0, 4, 4, 1, 0x70, 0, 0, 5, 3, 1, 0, 0, 6, 0x0b, 2, 0x7f, 0, 0x41, 0, 0x0b,
    0x7f, 0, 0x41, 0, 0x0b, 7, 0x27, 2, 0x0f, 0x65, 0x78, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x67, 0x6c, 0x6f,
    0x62, 0x61, 0x6c, 3, 2, 0x11, 0x65, 0x78, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x66, 0x75, 0x6e, 0x63, 0x74,
    0x69, 0x6f, 0x6e, 0, 2, 9, 5, 1, 1, 0, 1, 1, 0x0a, 0x1d, 2, 0x0b, 0, 0x20, 0, 0x1a, 0x20, 1, 0x1a, 0x20, 2, 0x1a,
    0x0b, 0x0f, 2, 2, 0x7f, 1, 0x7e, 0x20, 0, 0x1a, 0x20, 1, 0x1a, 0x20, 2, 0x1a, 0x0b, 0x0b, 0x0b, 1, 0, 0x41, 0,
    0x0b, 5, 0x66, 0x6f, 0x6f, 0x0a, 0, 0, 0xd8, 2, 4, 0x6e, 0x61, 0x6d, 0x65, 1, 0x4f, 3, 0, 0x1b, 0x69, 0x6d, 0x70,
    0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x66, 0x75, 0x6e, 0x63, 0x74, 0x69, 0x6f, 0x6e, 0x5f, 0x77, 0x69, 0x74, 0x68,
    0x5f, 0x6e, 0x61, 0x6d, 0x65, 1, 0x12, 0x66, 0x75, 0x6e, 0x63, 0x74, 0x69, 0x6f, 0x6e, 0x5f, 0x77, 0x69, 0x74,
    0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 2, 0x1b, 0x65, 0x78, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x66, 0x75,
    0x6e, 0x63, 0x74, 0x69, 0x6f, 0x6e, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 2, 0x79, 3, 0, 0,
    1, 3, 0, 0x11, 0x70, 0x61, 0x72, 0x61, 0x6d, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 0x5f,
    0x31, 1, 0x11, 0x70, 0x61, 0x72, 0x61, 0x6d, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 0x5f,
    0x32, 2, 0x11, 0x70, 0x61, 0x72, 0x61, 0x6d, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 0x5f,
    0x33, 2, 3, 0, 0x11, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65,
    0x5f, 0x31, 1, 0x11, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65,
    0x5f, 0x32, 2, 0x11, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65,
    0x5f, 0x33, 5, 0x12, 1, 0, 0x0f, 0x74, 0x61, 0x62, 0x6c, 0x65, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61,
    0x6d, 0x65, 6, 0x13, 1, 0, 0x10, 0x6d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e,
    0x61, 0x6d, 0x65, 7, 0x49, 3, 0, 0x19, 0x69, 0x6d, 0x70, 0x6f, 0x72, 0x74, 0x65, 0x64, 0x5f, 0x67, 0x6c, 0x6f,
    0x62, 0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 1, 0x10, 0x67, 0x6c, 0x6f, 0x62,
    0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65, 2, 0x19, 0x65, 0x78, 0x70, 0x6f, 0x72,
    0x74, 0x65, 0x64, 0x5f, 0x67, 0x6c, 0x6f, 0x62, 0x61, 0x6c, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d,
    0x65, 8, 0x11, 1, 0, 0x0e, 0x65, 0x6c, 0x65, 0x6d, 0x5f, 0x77, 0x69, 0x74, 0x68, 0x5f, 0x6e, 0x61, 0x6d, 0x65,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_InvalidNameSection_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_InvalidNameSection_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_InvalidNameSection_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_InvalidNameSection_Test_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTest_InvalidNameSection_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_InvalidNameSection_Test_vtable {
        destroy: WasmDisassemblerTest_InvalidNameSection_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_InvalidNameSection_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_InvalidNameSection_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_InvalidNameSection_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            expected,
            c"(module\n  (table $x (;0;) 0 funcref)\n)\n".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _expected = rt::guard(expected);
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 196>(
                    WasmDisassemblerTest_InvalidNameSection_Test_TestBody_module_bytes.p(),
                ),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_InvalidNameSection_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_InvalidNameSection_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_InvalidNameSection_Test_test_info_() {
    *WasmDisassemblerTest_InvalidNameSection_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24b8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidNameSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                99,
            ),
            unique_ptr_24b8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_InvalidNameSection_Test>>(
                    TestFactoryImpl::<WasmDisassemblerTest_InvalidNameSection_Test>::internal_new_0b811(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_InvalidNameSection_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_InvalidNameSection_Test_TestBody_module_bytes: rt::Const<[u8; 196]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 4, 4, 1, 0x70, 0, 0, 0, 0xb3, 1, 4, 0x6e, 0x61, 0x6d, 0x65, 1, 4, 1, 0, 1, 0x78,
    2, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 3, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 4, 4, 1, 0, 1,
    0x78, 5, 4, 1, 0, 1, 0x78, 6, 4, 1, 0, 1, 0x78, 7, 4, 1, 0, 1, 0x78, 8, 4, 1, 0, 1, 0x78, 9, 4, 1, 0, 1, 0x78,
    0x0a, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 0x0b, 4, 1, 0, 1, 0x78, 1, 4, 1, 0, 1, 0x78, 2, 0x0b, 2, 0, 1,
    0, 1, 0x78, 1, 1, 0, 1, 0x78, 3, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 4, 4, 1, 0, 1, 0x78, 5, 4, 1, 0, 1,
    0x78, 6, 4, 1, 0, 1, 0x78, 7, 4, 1, 0, 1, 0x78, 8, 4, 1, 0, 1, 0x78, 9, 4, 1, 0, 1, 0x78, 0x0a, 0x0b, 2, 0, 1, 0,
    1, 0x78, 1, 1, 0, 1, 0x78, 0x0b, 4, 1, 0, 1, 0x78,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Simd_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Simd_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Simd_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Simd_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Simd_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Simd_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Simd_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Simd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Simd_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Simd_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Simd_Test_vtable {
            destroy: WasmDisassemblerTest_Simd_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Simd_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Simd_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Simd_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $memory0 0)\n  ;; Function with SIMD type and constant.\n  (func $func0 (result v128)\n    ;; We always print v128 constants as hexadecimal 4*i32.\n    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000\n  )\n  (func $func1\n    ;; SIMD load and stores.\n    i32.const 0\n    v128.load\n    drop\n    i32.const 0\n    ;; Non-default memargs.\n    v128.load8x8_s offset=3\n    drop\n    i32.const 0\n    v128.load8x8_u align=2\n    drop\n    i32.const 0\n    v128.load16x4_s offset=3 align=4\n    drop\n    i32.const 0\n    v128.load16x4_u\n    drop\n    i32.const 0\n    v128.load32x2_s\n    drop\n    i32.const 0\n    v128.load32x2_u\n    drop\n    i32.const 0\n    v128.load8_splat\n    drop\n    i32.const 0\n    v128.load16_splat\n    drop\n    i32.const 0\n    v128.load32_splat\n    drop\n    i32.const 0\n    v128.load64_splat\n    drop\n    i32.const 0\n    v128.load32_zero\n    drop\n    i32.const 0\n    v128.load64_zero\n    drop\n    i32.const 0\n    ;; Call function instead of repeating large immediate(s) all the time.\n    call $func0\n    v128.store\n    i32.const 0\n    call $func0\n    v128.load8_lane 0\n    drop\n    i32.const 0\n    call $func0\n    v128.load16_lane 1\n    drop\n    i32.const 0\n    call $func0\n    v128.load32_lane 3\n    drop\n    i32.const 0\n    call $func0\n    v128.load64_lane 0\n    drop\n    i32.const 0\n    call $func0\n    v128.store16_lane 0\n    i32.const 0\n    call $func0\n    v128.store32_lane 1\n    i32.const 0\n    call $func0\n    v128.store64_lane 0\n    ;; Other SIMD instructions.\n    call $func0\n    call $func0\n    i8x16.shuffle 0 1 2 3 0 1 2 3 0 1 2 3 0 1 2 3\n    call $func0\n    i8x16.swizzle\n    drop\n    ;; splat\n    i32.const 0\n    i8x16.splat\n    drop\n    i32.const 0\n    i16x8.splat\n    drop\n    i32.const 0\n    i32x4.splat\n    drop\n    i64.const 0\n    i64x2.splat\n    drop\n    f32.const 0.0\n    f32x4.splat\n    drop\n    f64.const 0.0\n    f64x2.splat\n    drop\n    ;; extract_lane and replace_lane\n    call $func0\n    i8x16.extract_lane_s 0\n    drop\n    call $func0\n    i8x16.extract_lane_u 0\n    drop\n    call $func0\n    i16x8.extract_lane_s 0\n    drop\n    call $func0\n    i16x8.extract_lane_u 0\n    drop\n    call $func0\n    i32x4.extract_lane 0\n    drop\n    call $func0\n    i64x2.extract_lane 0\n    drop\n    call $func0\n    f32x4.extract_lane 0\n    drop\n    call $func0\n    f64x2.extract_lane 0\n    drop\n    call $func0\n    i32.const 0\n    i8x16.replace_lane 0\n    i32.const 0\n    i16x8.replace_lane 0\n    i32.const 0\n    i32x4.replace_lane 0\n    i64.const 0\n    i64x2.replace_lane 0\n    f32.const 0.0\n    f32x4.replace_lane 0\n    f64.const 0.0\n    f64x2.replace_lane 0\n    ;; Comparisons: i8\n    call $func0\n    i8x16.eq\n    call $func0\n    i8x16.ne\n    call $func0\n    i8x16.lt_s\n    call $func0\n    i8x16.lt_u\n    call $func0\n    i8x16.gt_s\n    call $func0\n    i8x16.gt_u\n    call $func0\n    i8x16.le_s\n    call $func0\n    i8x16.le_u\n    call $func0\n    i8x16.ge_s\n    call $func0\n    i8x16.ge_u\n    ;; Comparisons: i16\n    call $func0\n    i16x8.eq\n    call $func0\n    i16x8.ne\n    call $func0\n    i16x8.lt_s\n    call $func0\n    i16x8.lt_u\n    call $func0\n    i16x8.gt_s\n    call $func0\n    i16x8.gt_u\n    call $func0\n    i16x8.le_s\n    call $func0\n    i16x8.le_u\n    call $func0\n    i16x8.ge_s\n    call $func0\n    i16x8.ge_u\n    ;; Comparisons: i32\n    call $func0\n    i32x4.eq\n    call $func0\n    i32x4.ne\n    call $func0\n    i32x4.lt_s\n    call $func0\n    i32x4.lt_u\n    call $func0\n    i32x4.gt_s\n    call $func0\n    i32x4.gt_u\n    call $func0\n    i32x4.le_s\n    call $func0\n    i32x4.le_u\n    call $func0\n    i32x4.ge_s\n    call $func0\n    i32x4.ge_u\n    ;; Comparisons: i64\n    call $func0\n    i64x2.eq\n    call $func0\n    i64x2.ne\n    call $func0\n    i64x2.lt_s\n    call $func0\n    i64x2.gt_s\n    call $func0\n    i64x2.le_s\n    call $func0\n    i64x2.ge_s\n    ;; Comparisons: f32\n    call $func0\n    f32x4.eq\n    call $func0\n    f32x4.ne\n    call $func0\n    f32x4.lt\n    call $func0\n    f32x4.gt\n    call $func0\n    f32x4.le\n    call $func0\n    f32x4.ge\n    ;; Comparisons: f64\n    call $func0\n    f64x2.eq\n    call $func0\n    f64x2.ne\n    call $func0\n    f64x2.lt\n    call $func0\n    f64x2.gt\n    call $func0\n    f64x2.le\n    call $func0\n    f64x2.ge\n    ;; Bitwise operations.\n    v128.not\n    call $func0\n    v128.and\n    call $func0\n    v128.andnot\n    call $func0\n    v128.or\n    call $func0\n    v128.xor\n    call $func0\n    call $func0\n    v128.bitselect\n    v128.any_true\n    drop\n    ;; Floating-point demotion and promotions.\n    call $func0\n    f32x4.demote_f64x2_zero\n    f64x2.promote_low_f32x4\n    ;; i8 operations.\n    i8x16.abs\n    i8x16.neg\n    i8x16.popcnt\n    i8x16.all_true\n    drop\n    call $func0\n    i8x16.bitmask\n    drop\n    call $func0\n    call $func0\n    i8x16.narrow_i16x8_s\n    call $func0\n    i8x16.narrow_i16x8_u\n    i32.const 0\n    i8x16.shl\n    i32.const 0\n    i8x16.shr_s\n    i32.const 0\n    i8x16.shr_u\n    call $func0\n    i8x16.add\n    call $func0\n    i8x16.add_sat_s\n    call $func0\n    i8x16.add_sat_u\n    call $func0\n    i8x16.sub\n    call $func0\n    i8x16.sub_sat_s\n    call $func0\n    i8x16.sub_sat_u\n    call $func0\n    i8x16.min_s\n    call $func0\n    i8x16.min_u\n    call $func0\n    i8x16.max_s\n    call $func0\n    i8x16.max_u\n    call $func0\n    i8x16.avgr_u\n    ;; i16 operations.\n    i16x8.abs\n    i16x8.neg\n    call $func0\n    i16x8.q15mulr_sat_s\n    i16x8.all_true\n    drop\n    call $func0\n    i16x8.bitmask\n    drop\n    call $func0\n    call $func0\n    i16x8.narrow_i32x4_s\n    call $func0\n    i16x8.narrow_i32x4_u\n    i16x8.extend_low_i8x16_s\n    i16x8.extend_high_i8x16_s\n    i16x8.extend_low_i8x16_u\n    i16x8.extend_high_i8x16_u\n    i32.const 0\n    i16x8.shl\n    i32.const 0\n    i16x8.shr_s\n    i32.const 0\n    i16x8.shr_u\n    call $func0\n    i16x8.add\n    call $func0\n    i16x8.add_sat_s\n    call $func0\n    i16x8.add_sat_u\n    call $func0\n    i16x8.sub\n    call $func0\n    i16x8.sub_sat_s\n    call $func0\n    i16x8.sub_sat_u\n    call $func0\n    i16x8.mul\n    call $func0\n    i16x8.min_s\n    call $func0\n    i16x8.min_u\n    call $func0\n    i16x8.max_s\n    call $func0\n    i16x8.max_u\n    call $func0\n    i16x8.avgr_u\n    ;; i32 operations.\n    i32x4.abs\n    i32x4.neg\n    i32x4.all_true\n    drop\n    call $func0\n    i32x4.bitmask\n    drop\n    call $func0\n    i32x4.extend_low_i16x8_s\n    i32x4.extend_high_i16x8_s\n    i32x4.extend_low_i16x8_u\n    i32x4.extend_high_i16x8_u\n    i32.const 0\n    i32x4.shl\n    i32.const 0\n    i32x4.shr_s\n    i32.const 0\n    i32x4.shr_u\n    call $func0\n    i32x4.add\n    call $func0\n    i32x4.sub\n    call $func0\n    i32x4.mul\n    call $func0\n    i32x4.min_s\n    call $func0\n    i32x4.min_u\n    call $func0\n    i32x4.max_s\n    call $func0\n    i32x4.max_u\n    call $func0\n    i32x4.dot_i16x8_s\n    ;; i64 operations.\n    i64x2.abs\n    i64x2.neg\n    i64x2.all_true\n    drop\n    call $func0\n    i64x2.bitmask\n    drop\n    call $func0\n    i64x2.extend_low_i32x4_s\n    i64x2.extend_high_i32x4_s\n    i64x2.extend_low_i32x4_u\n    i64x2.extend_high_i32x4_u\n    i32.const 0\n    i64x2.shl\n    i32.const 0\n    i64x2.shr_s\n    i32.const 0\n    i64x2.shr_u\n    call $func0\n    i64x2.add\n    call $func0\n    i64x2.sub\n    call $func0\n    i64x2.mul\n    ;; f32 operations.\n    f32x4.ceil\n    f32x4.floor\n    f32x4.trunc\n    f32x4.nearest\n    f32x4.abs\n    f32x4.neg\n    f32x4.sqrt\n    call $func0\n    f32x4.add\n    call $func0\n    f32x4.sub\n    call $func0\n    f32x4.mul\n    call $func0\n    f32x4.div\n    call $func0\n    f32x4.min\n    call $func0\n    f32x4.max\n    call $func0\n    f32x4.pmin\n    call $func0\n    f32x4.pmax\n    ;; f64 operations.\n    f64x2.ceil\n    f64x2.floor\n    f64x2.trunc\n    f64x2.nearest\n    f64x2.abs\n    f64x2.neg\n    f64x2.sqrt\n    call $func0\n    f64x2.add\n    call $func0\n    f64x2.sub\n    call $func0\n    f64x2.mul\n    call $func0\n    f64x2.div\n    call $func0\n    f64x2.min\n    call $func0\n    f64x2.max\n    call $func0\n    f64x2.pmin\n    call $func0\n    f64x2.pmax\n    ;; Extended integer arithmetic.\n    i16x8.extadd_pairwise_i8x16_s\n    i16x8.extadd_pairwise_i8x16_u\n    i32x4.extadd_pairwise_i16x8_s\n    i32x4.extadd_pairwise_i16x8_u\n    call $func0\n    i16x8.extmul_low_i8x16_s\n    call $func0\n    i16x8.extmul_high_i8x16_s\n    call $func0\n    i16x8.extmul_low_i8x16_u\n    call $func0\n    i16x8.extmul_high_i8x16_u\n    call $func0\n    i32x4.extmul_low_i16x8_s\n    call $func0\n    i32x4.extmul_high_i16x8_s\n    call $func0\n    i32x4.extmul_low_i16x8_u\n    call $func0\n    i32x4.extmul_high_i16x8_u\n    call $func0\n    i64x2.extmul_low_i32x4_s\n    call $func0\n    i64x2.extmul_high_i32x4_s\n    call $func0\n    i64x2.extmul_low_i32x4_u\n    call $func0\n    i64x2.extmul_high_i32x4_u\n    ;; Conversions.\n    i32x4.trunc_sat_f32x4_s\n    i32x4.trunc_sat_f32x4_u\n    f32x4.convert_i32x4_s\n    f32x4.convert_i32x4_u\n    i32x4.trunc_sat_f64x2_s_zero\n    i32x4.trunc_sat_f64x2_u_zero\n    f64x2.convert_low_i32x4_s\n    f64x2.convert_low_i32x4_u\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 1164>(WasmDisassemblerTest_Simd_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Simd_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Simd_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Simd_Test_test_info_() {
    *WasmDisassemblerTest_Simd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8909);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Simd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    110,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                110,
            ),
            unique_ptr_8909::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Simd_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Simd_Test,
                >::internal_new_533fa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Simd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_Simd_Test_TestBody_module_bytes: rt::Const<[u8; 1164]> = rt::Const::new([
    0, 97, 115, 109, 1, 0, 0, 0, 1, 8, 2, 96, 0, 1, 123, 96, 0, 0, 3, 3, 2, 0, 1, 5, 3, 1, 0, 0, 10, 237, 8, 2, 20, 0,
    253, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 11, 213, 8, 0, 65, 0, 253, 0, 4, 0, 26, 65, 0, 253, 1, 3,
    3, 26, 65, 0, 253, 2, 1, 0, 26, 65, 0, 253, 3, 2, 3, 26, 65, 0, 253, 4, 3, 0, 26, 65, 0, 253, 5, 3, 0, 26, 65, 0,
    253, 6, 3, 0, 26, 65, 0, 253, 7, 0, 0, 26, 65, 0, 253, 8, 1, 0, 26, 65, 0, 253, 9, 2, 0, 26, 65, 0, 253, 10, 3, 0,
    26, 65, 0, 253, 92, 2, 0, 26, 65, 0, 253, 93, 3, 0, 26, 65, 0, 16, 0, 253, 11, 4, 0, 65, 0, 16, 0, 253, 84, 0, 0,
    0, 26, 65, 0, 16, 0, 253, 85, 1, 0, 1, 26, 65, 0, 16, 0, 253, 86, 2, 0, 3, 26, 65, 0, 16, 0, 253, 87, 3, 0, 0, 26,
    65, 0, 16, 0, 253, 89, 1, 0, 0, 65, 0, 16, 0, 253, 90, 2, 0, 1, 65, 0, 16, 0, 253, 91, 3, 0, 0, 16, 0, 16, 0, 253,
    13, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 16, 0, 253, 14, 26, 65, 0, 253, 15, 26, 65, 0, 253, 16, 26, 65,
    0, 253, 17, 26, 66, 0, 253, 18, 26, 67, 0, 0, 0, 0, 253, 19, 26, 68, 0, 0, 0, 0, 0, 0, 0, 0, 253, 20, 26, 16, 0,
    253, 21, 0, 26, 16, 0, 253, 22, 0, 26, 16, 0, 253, 24, 0, 26, 16, 0, 253, 25, 0, 26, 16, 0, 253, 27, 0, 26, 16, 0,
    253, 29, 0, 26, 16, 0, 253, 31, 0, 26, 16, 0, 253, 33, 0, 26, 16, 0, 65, 0, 253, 23, 0, 65, 0, 253, 26, 0, 65, 0,
    253, 28, 0, 66, 0, 253, 30, 0, 67, 0, 0, 0, 0, 253, 32, 0, 68, 0, 0, 0, 0, 0, 0, 0, 0, 253, 34, 0, 16, 0, 253, 35,
    16, 0, 253, 36, 16, 0, 253, 37, 16, 0, 253, 38, 16, 0, 253, 39, 16, 0, 253, 40, 16, 0, 253, 41, 16, 0, 253, 42, 16,
    0, 253, 43, 16, 0, 253, 44, 16, 0, 253, 45, 16, 0, 253, 46, 16, 0, 253, 47, 16, 0, 253, 48, 16, 0, 253, 49, 16, 0,
    253, 50, 16, 0, 253, 51, 16, 0, 253, 52, 16, 0, 253, 53, 16, 0, 253, 54, 16, 0, 253, 55, 16, 0, 253, 56, 16, 0,
    253, 57, 16, 0, 253, 58, 16, 0, 253, 59, 16, 0, 253, 60, 16, 0, 253, 61, 16, 0, 253, 62, 16, 0, 253, 63, 16, 0,
    253, 64, 16, 0, 253, 214, 1, 16, 0, 253, 215, 1, 16, 0, 253, 216, 1, 16, 0, 253, 217, 1, 16, 0, 253, 218, 1, 16, 0,
    253, 219, 1, 16, 0, 253, 65, 16, 0, 253, 66, 16, 0, 253, 67, 16, 0, 253, 68, 16, 0, 253, 69, 16, 0, 253, 70, 16, 0,
    253, 71, 16, 0, 253, 72, 16, 0, 253, 73, 16, 0, 253, 74, 16, 0, 253, 75, 16, 0, 253, 76, 253, 77, 16, 0, 253, 78,
    16, 0, 253, 79, 16, 0, 253, 80, 16, 0, 253, 81, 16, 0, 16, 0, 253, 82, 253, 83, 26, 16, 0, 253, 94, 253, 95, 253,
    96, 253, 97, 253, 98, 253, 99, 26, 16, 0, 253, 100, 26, 16, 0, 16, 0, 253, 101, 16, 0, 253, 102, 65, 0, 253, 107,
    65, 0, 253, 108, 65, 0, 253, 109, 16, 0, 253, 110, 16, 0, 253, 111, 16, 0, 253, 112, 16, 0, 253, 113, 16, 0, 253,
    114, 16, 0, 253, 115, 16, 0, 253, 118, 16, 0, 253, 119, 16, 0, 253, 120, 16, 0, 253, 121, 16, 0, 253, 123, 253,
    128, 1, 253, 129, 1, 16, 0, 253, 130, 1, 253, 131, 1, 26, 16, 0, 253, 132, 1, 26, 16, 0, 16, 0, 253, 133, 1, 16, 0,
    253, 134, 1, 253, 135, 1, 253, 136, 1, 253, 137, 1, 253, 138, 1, 65, 0, 253, 139, 1, 65, 0, 253, 140, 1, 65, 0,
    253, 141, 1, 16, 0, 253, 142, 1, 16, 0, 253, 143, 1, 16, 0, 253, 144, 1, 16, 0, 253, 145, 1, 16, 0, 253, 146, 1,
    16, 0, 253, 147, 1, 16, 0, 253, 149, 1, 16, 0, 253, 150, 1, 16, 0, 253, 151, 1, 16, 0, 253, 152, 1, 16, 0, 253,
    153, 1, 16, 0, 253, 155, 1, 253, 160, 1, 253, 161, 1, 253, 163, 1, 26, 16, 0, 253, 164, 1, 26, 16, 0, 253, 167, 1,
    253, 168, 1, 253, 169, 1, 253, 170, 1, 65, 0, 253, 171, 1, 65, 0, 253, 172, 1, 65, 0, 253, 173, 1, 16, 0, 253, 174,
    1, 16, 0, 253, 177, 1, 16, 0, 253, 181, 1, 16, 0, 253, 182, 1, 16, 0, 253, 183, 1, 16, 0, 253, 184, 1, 16, 0, 253,
    185, 1, 16, 0, 253, 186, 1, 253, 192, 1, 253, 193, 1, 253, 195, 1, 26, 16, 0, 253, 196, 1, 26, 16, 0, 253, 199, 1,
    253, 200, 1, 253, 201, 1, 253, 202, 1, 65, 0, 253, 203, 1, 65, 0, 253, 204, 1, 65, 0, 253, 205, 1, 16, 0, 253, 206,
    1, 16, 0, 253, 209, 1, 16, 0, 253, 213, 1, 253, 103, 253, 104, 253, 105, 253, 106, 253, 224, 1, 253, 225, 1, 253,
    227, 1, 16, 0, 253, 228, 1, 16, 0, 253, 229, 1, 16, 0, 253, 230, 1, 16, 0, 253, 231, 1, 16, 0, 253, 232, 1, 16, 0,
    253, 233, 1, 16, 0, 253, 234, 1, 16, 0, 253, 235, 1, 253, 116, 253, 117, 253, 122, 253, 148, 1, 253, 236, 1, 253,
    237, 1, 253, 239, 1, 16, 0, 253, 240, 1, 16, 0, 253, 241, 1, 16, 0, 253, 242, 1, 16, 0, 253, 243, 1, 16, 0, 253,
    244, 1, 16, 0, 253, 245, 1, 16, 0, 253, 246, 1, 16, 0, 253, 247, 1, 253, 124, 253, 125, 253, 126, 253, 127, 16, 0,
    253, 156, 1, 16, 0, 253, 157, 1, 16, 0, 253, 158, 1, 16, 0, 253, 159, 1, 16, 0, 253, 188, 1, 16, 0, 253, 189, 1,
    16, 0, 253, 190, 1, 16, 0, 253, 191, 1, 16, 0, 253, 220, 1, 16, 0, 253, 221, 1, 16, 0, 253, 222, 1, 16, 0, 253,
    223, 1, 253, 248, 1, 253, 249, 1, 253, 250, 1, 253, 251, 1, 253, 252, 1, 253, 253, 1, 253, 254, 1, 253, 255, 1, 26,
    11,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Gc_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Gc_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Gc_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Gc_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Gc_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Gc_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Gc_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Gc_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Gc_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Gc_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Gc_Test_vtable {
            destroy: WasmDisassemblerTest_Gc_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Gc_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Gc_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Gc_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Since WABT's `wat2wasm` didn't support some GC features yet, I used
        // Binaryen's `wasm-as --enable-gc --hybrid` here to produce the binary.
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; Empty recgroups are useless but supported.\n  (rec)\n  (rec)\n  ;; Structs.\n  (type $type0 (struct))\n  (type $type1 (struct (field $field0 i32)))\n  (type $type2 (struct (field $field0 (mut i32)) (field $field1 (mut i64))))\n  (type $type3 (struct (field $field0 i8) (field $field1 (mut i16))))\n  ;; Arrays.\n  (type $type4 (array (field i64)))\n  (type $type5 (array (field (mut i64))))\n  (type $type6 (array (field i8)))\n  ;; References to other types, mutual recursion.\n  (type $type7 (struct (field $field0 (ref $type0))))\n  (rec\n    (type $type8 (struct (field $field0 (ref $type9))))\n    (type $type9 (struct (field $field0 (ref $type8))))\n  )\n  ;; Subtyping constraints.\n  (type $type10 (sub $type0 (struct (field $field0 i32))))\n  (type $type12 (sub final $type0 (struct (field $field0 (mut i32)))))\n  ;; Empty recgroups are useless but supported.\n  (rec)\n  (rec)\n  ;; Globals using reference types.\n  (global $env.imported_global (;0;) (import \"env\" \"imported_global\") (ref $type7))\n  (global $env.another_global (;1;) (import \"env\" \"another_global\") (ref $type8))\n  (global $global2 anyref (ref.null none))\n  (global $global3 (mut eqref) (ref.null none))\n  ;; Function with GC instructions and taking GC types as parameters.\n  (func $func0 (param $var0 (ref $type1)) (param $var1 eqref)\n    ;; Structs.\n    struct.new_default $type1\n    struct.get $type1 $field0\n    drop\n    struct.new_default $type2\n    i32.const 0\n    struct.set $type2 $field0\n    struct.new_default $type3\n    struct.get_s $type3 $field0\n    drop\n    struct.new_default $type3\n    struct.get_u $type3 $field1\n    drop\n    ;; Arrays.\n    array.new_fixed $type4 0\n    drop\n    i32.const 0\n    array.new_default $type4\n    array.len\n    drop\n    i64.const 0\n    i32.const 0\n    array.new $type4\n    i32.const 0\n    array.get $type4\n    drop\n    i32.const 0\n    array.new_default $type5\n    i32.const 0\n    i64.const 0\n    array.set $type5\n    i32.const 0\n    array.new_default $type6\n    i32.const 0\n    array.get_s $type6\n    drop\n    i32.const 0\n    array.new_default $type6\n    i32.const 0\n    array.get_u $type6\n    drop\n    ;; References.\n    local.get $var1\n    local.get $var1\n    ref.eq\n    drop\n    local.get $var1\n    ref.test $type0\n    drop\n    local.get $var0\n    ref.cast $type0\n    drop\n    local.get $var0\n    ref.test null $type0\n    drop\n    local.get $var0\n    ref.cast null $type0\n    drop\n    ;; Branches.\n    block $label0 (result (ref $type1))\n      local.get $var0\n      br_on_non_null $label0\n      local.get $var0\n      br_on_cast $label0 (ref null $type0) (ref $type1)\n      drop\n      local.get $var0\n      br_on_cast_fail $label0 (ref $type0) (ref null $type1)\n      drop\n      local.get $var0\n    end $label0\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 312>(WasmDisassemblerTest_Gc_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) = &raw const WasmDisassemblerTest_Gc_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Gc_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Gc_Test_test_info_() {
    *WasmDisassemblerTest_Gc_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_172b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_172b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Gc_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Gc_Test,
                >::internal_new_21087(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Gc_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// Since WABT's `wat2wasm` didn't support some GC features yet, I used
/// Binaryen's `wasm-as --enable-gc --hybrid` here to produce the binary.
pub static WasmDisassemblerTest_Gc_Test_TestBody_module_bytes: rt::Const<[u8; 312]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x4b, 0x10, 0x4e, 0, 0x4e, 0, 0x50, 0, 0x5f, 0, 0x5f, 1, 0x7f, 0, 0x5f, 2,
    0x7f, 1, 0x7e, 1, 0x5f, 2, 0x78, 0, 0x77, 1, 0x5e, 0x7e, 0, 0x5e, 0x7e, 1, 0x5e, 0x78, 0, 0x5f, 1, 0x64, 0, 0,
    0x4e, 2, 0x5f, 1, 0x64, 9, 0, 0x5f, 1, 0x64, 8, 0, 0x50, 1, 0, 0x5f, 1, 0x7f, 0, 0x60, 2, 0x64, 1, 0x6d, 0, 0x4f,
    1, 0, 0x5f, 1, 0x7f, 1, 0x4e, 0, 0x4e, 0, 2, 0x30, 2, 3, 0x65, 0x6e, 0x76, 0x0f, 0x69, 0x6d, 0x70, 0x6f, 0x72,
    0x74, 0x65, 0x64, 0x5f, 0x67, 0x6c, 0x6f, 0x62, 0x61, 0x6c, 3, 0x64, 7, 0, 3, 0x65, 0x6e, 0x76, 0x0e, 0x61, 0x6e,
    0x6f, 0x74, 0x68, 0x65, 0x72, 0x5f, 0x67, 0x6c, 0x6f, 0x62, 0x61, 0x6c, 3, 0x64, 8, 0, 3, 2, 1, 0x0b, 6, 0x0b, 2,
    0x6e, 0, 0xd0, 0x71, 0x0b, 0x6d, 1, 0xd0, 0x71, 0x0b, 0x0a, 0x9d, 1, 1, 0x9a, 1, 0, 0xfb, 1, 1, 0xfb, 2, 1, 0,
    0x1a, 0xfb, 1, 2, 0x41, 0, 0xfb, 5, 2, 0, 0xfb, 1, 3, 0xfb, 3, 3, 0, 0x1a, 0xfb, 1, 3, 0xfb, 4, 3, 1, 0x1a, 0xfb,
    8, 4, 0, 0x1a, 0x41, 0, 0xfb, 7, 4, 0xfb, 0x0f, 0x1a, 0x42, 0, 0x41, 0, 0xfb, 6, 4, 0x41, 0, 0xfb, 0x0b, 4, 0x1a,
    0x41, 0, 0xfb, 7, 5, 0x41, 0, 0x42, 0, 0xfb, 0x0e, 5, 0x41, 0, 0xfb, 7, 6, 0x41, 0, 0xfb, 0x0c, 6, 0x1a, 0x41, 0,
    0xfb, 7, 6, 0x41, 0, 0xfb, 0x0d, 6, 0x1a, 0x20, 1, 0x20, 1, 0xd3, 0x1a, 0x20, 1, 0xfb, 0x14, 0, 0x1a, 0x20, 0,
    0xfb, 0x16, 0, 0x1a, 0x20, 0, 0xfb, 0x15, 0, 0x1a, 0x20, 0, 0xfb, 0x17, 0, 0x1a, 2, 0x64, 1, 0x20, 0, 0xd6, 0,
    0x20, 0, 0xfb, 0x18, 1, 0, 0, 1, 0x1a, 0x20, 0, 0xfb, 0x19, 2, 0, 0, 1, 0x1a, 0x20, 0, 0x0b, 0x1a, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_CustomDescriptors_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_CustomDescriptors_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_CustomDescriptors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_CustomDescriptors_Test_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTest_CustomDescriptors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_CustomDescriptors_Test_vtable {
        destroy: WasmDisassemblerTest_CustomDescriptors_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_CustomDescriptors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_CustomDescriptors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_CustomDescriptors_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (rec\n    (type $type0 (descriptor $type1) (struct))\n    (type $type1 (describes $type0) (descriptor $type2) (struct))\n    (type $type2 (describes $type1) (struct))\n  )\n  (func $func0 (result anyref)\n    ref.null none\n    struct.new_default $type2\n    struct.new_default $type1\n    ref.cast_desc_eq exact $type0\n    ref.get_desc $type0\n    struct.new_default $type2\n    br_on_cast_desc_eq 0 (ref struct) (ref $type1)\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 71>(
                    WasmDisassemblerTest_CustomDescriptors_Test_TestBody_module_bytes.p(),
                ),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_CustomDescriptors_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_CustomDescriptors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_CustomDescriptors_Test_test_info_() {
    *WasmDisassemblerTest_CustomDescriptors_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_de9a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CustomDescriptors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                130,
            ),
            unique_ptr_de9a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_CustomDescriptors_Test>>(
                    TestFactoryImpl::<WasmDisassemblerTest_CustomDescriptors_Test>::internal_new_6f12c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_CustomDescriptors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_CustomDescriptors_Test_TestBody_module_bytes: rt::Const<[u8; 71]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x1b, 2, 0x4e, 3, 0x50, 0, 0x4d, 1, 0x5f, 0, 0x50, 0, 0x4c, 0, 0x4d, 2, 0x5f,
    0, 0x50, 0, 0x4c, 1, 0x5f, 0, 0x60, 0, 1, 0x6e, 3, 2, 1, 3, 0x0a, 0x1c, 1, 0x1a, 0, 0xd0, 0x71, 0xfb, 1, 2, 0xfb,
    1, 1, 0xfb, 0x23, 0x62, 0, 0xfb, 0x22, 0, 0xfb, 1, 2, 0xfb, 0x25, 0, 0, 0x6b, 1, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_TooManyEnds_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_TooManyEnds_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_TooManyEnds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_TooManyEnds_Test_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTest_TooManyEnds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_TooManyEnds_Test_vtable {
        destroy: WasmDisassemblerTest_TooManyEnds_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_TooManyEnds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_TooManyEnds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_TooManyEnds_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n(module\n  (func $doubleEnd (;0;) (export \"doubleEnd\")\n    nop\n  )\n  ;; Unexpected end byte\n  ;; Unexpected end byte\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 42>(WasmDisassemblerTest_TooManyEnds_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_TooManyEnds_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_TooManyEnds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_TooManyEnds_Test_test_info_() {
    *WasmDisassemblerTest_TooManyEnds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a683);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TooManyEnds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_a683::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_TooManyEnds_Test>>(TestFactoryImpl::<
                        WasmDisassemblerTest_TooManyEnds_Test,
                    >::internal_new_10549(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_TooManyEnds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_TooManyEnds_Test_TestBody_module_bytes: rt::Const<[u8; 42]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 0x0d, 1, 9, 0x64, 0x6f, 0x75, 0x62, 0x6c,
    0x65, 0x45, 0x6e, 0x64, 0, 0, 0x0a, 7, 1, 5, 0, 1, 0x0b, 0x0b, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Stringref_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Stringref_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Stringref_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Stringref_Test_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTest_Stringref_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_Stringref_Test_vtable {
        destroy: WasmDisassemblerTest_Stringref_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_Stringref_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_Stringref_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_Stringref_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (rec\n    (type $type0 (func))\n  )\n  (string \"foo\" (;0;))\n  (func $func0\n    string.const \"foo\" (;0;)\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 39>(WasmDisassemblerTest_Stringref_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Stringref_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Stringref_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Stringref_Test_test_info_() {
    *WasmDisassemblerTest_Stringref_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acd3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Stringref".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                148,
            ),
            unique_ptr_acd3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Stringref_Test>>(TestFactoryImpl::<
                        WasmDisassemblerTest_Stringref_Test,
                    >::internal_new_b7742(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Stringref_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_Stringref_Test_TestBody_module_bytes: rt::Const<[u8; 39]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 6, 1, 0x4e, 1, 0x60, 0, 0, 3, 2, 1, 0, 0x0e, 6, 0, 1, 3, 0x66, 0x6f, 0x6f,
    0x0a, 9, 1, 7, 0, 0xfb, 0x82, 1, 0, 0x1a, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_SharedEverything_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_SharedEverything_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_SharedEverything_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_SharedEverything_Test_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTest_SharedEverything_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_SharedEverything_Test_vtable {
        destroy: WasmDisassemblerTest_SharedEverything_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_SharedEverything_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_SharedEverything_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_SharedEverything_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // TODO(42204563): Add tests for other shared-everything instructions.
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (type $type0 (array (field (mut i32))))\n  (func $func0 (result i32)\n    i32.const 1\n    i32.const 2\n    array.new $type0\n    i32.const 0\n    i32.const 42\n    array.atomic.rmw.xor acqrel $type0\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 45>(
                    WasmDisassemblerTest_SharedEverything_Test_TestBody_module_bytes.p(),
                ),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_SharedEverything_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_SharedEverything_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_SharedEverything_Test_test_info_() {
    *WasmDisassemblerTest_SharedEverything_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c32);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SharedEverything".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    157,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                157,
            ),
            unique_ptr_6c32::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_SharedEverything_Test>>(
                    TestFactoryImpl::<WasmDisassemblerTest_SharedEverything_Test>::internal_new_81264(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_SharedEverything_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// TODO(42204563): Add tests for other shared-everything instructions.
pub static WasmDisassemblerTest_SharedEverything_Test_TestBody_module_bytes: rt::Const<[u8; 45]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x0a, 2, 0x50, 0, 0x5e, 0x7f, 1, 0x60, 0, 1, 0x7f, 3, 2, 1, 1, 0x0a, 0x13, 1,
    0x11, 0, 0x41, 1, 0x41, 2, 0xfb, 6, 0, 0x41, 0, 0x41, 0x2a, 0xfe, 0x6f, 1, 0, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Exnref_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Exnref_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Exnref_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Exnref_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Exnref_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Exnref_Test_vtable {
            destroy: WasmDisassemblerTest_Exnref_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Exnref_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Exnref_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Exnref_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (tag $tag0)\n  (func $func0 (param $var0 i32) (result i32)\n    block $label0\n      try_table $label1 (result i32) catch $tag0 $label0\n        i32.const 0\n        br $label1\n      end $label1\n      br 1\n    end $label0\n    i32.const 0\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 52>(WasmDisassemblerTest_Exnref_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Exnref_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Exnref_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Exnref_Test_test_info_() {
    *WasmDisassemblerTest_Exnref_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97fa);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Exnref".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_97fa::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Exnref_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Exnref_Test,
                >::internal_new_0bca8(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Exnref_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

pub static WasmDisassemblerTest_Exnref_Test_TestBody_module_bytes: rt::Const<[u8; 52]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 9, 2, 0x60, 0, 0, 0x60, 1, 0x7f, 1, 0x7f, 3, 2, 1, 1, 0x0d, 3, 1, 0, 0, 0x0a,
    0x16, 1, 0x14, 0, 2, 0x40, 0x1f, 0x7f, 1, 0, 0, 0, 0x41, 0, 0x0c, 0, 0x0b, 0x0c, 1, 0x0b, 0x41, 0, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Atomics_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Atomics_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Atomics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Atomics_Test_VTABLE: rt::Const<
    (rt::VTable<WasmDisassemblerTest_Atomics_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTest_Atomics_Test_vtable {
        destroy: WasmDisassemblerTest_Atomics_Test::dtor,
        delete: |p0| unsafe {
            WasmDisassemblerTest_Atomics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WasmDisassemblerTest_Atomics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WasmDisassemblerTest_Atomics_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This test case was created using:
        // clang-format off
        // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
        // var builder = new WasmModuleBuilder();
        // let mem0 = builder.addMemory(1, 1, true);
        // let mem1 = builder.addMemory(1, 1, true);
        //
        // builder.exportMemoryAs("$myMemory0", mem0);
        // builder.exportMemoryAs("$myMemory1", mem1);
        //
        // builder.addFunction('test', kSig_v_v)
        // .addBody([
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // kExprI32Const, 0,
        // Both memory indices and acquire release memory order immediate.
        // kAtomicPrefix, kExprI32AtomicLoad, 0x62, mem0, kAtomicAcqRel, 1,
        // kAtomicPrefix, kExprI32AtomicOr, 0x62, mem1, kAtomicAcqRel + (kAtomicAcqRel << 4), 2,
        // kAtomicPrefix, kExprI32AtomicStore, 0x62, mem1, kAtomicAcqRel, 3,
        // Both immediates present but using the default explicitly.
        // kAtomicPrefix, kExprI32AtomicLoad, 0x62, mem0, kAtomicSeqCst, 1,
        // kAtomicPrefix, kExprI32AtomicOr, 0x62, mem1, kAtomicSeqCst + (kAtomicSeqCst << 4), 2,
        // kAtomicPrefix, kExprI32AtomicStore, 0x62, mem1, kAtomicSeqCst, 3,
        // Only the memory index immediate present.
        // kAtomicPrefix, kExprI32AtomicLoad, 0x42, mem0, 1,
        // kAtomicPrefix, kExprI32AtomicOr, 0x42, mem1, 2,
        // kAtomicPrefix, kExprI32AtomicStore, 0x42, mem1, 3,
        // Only the memory order immediate present.
        // kAtomicPrefix, kExprI32AtomicLoad, 0x22, kAtomicAcqRel, 1,
        // kAtomicPrefix, kExprI32AtomicOr, 0x22, kAtomicAcqRel + (kAtomicAcqRel << 4), 2,
        // kAtomicPrefix, kExprI32AtomicStore, 0x22, kAtomicAcqRel, 3,
        // ])
        // .exportFunc();
        // builder.instantiate();
        // /
        // clang-format on
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $$myMemory0 (;0;) (export \"$myMemory0\") 1 1 shared)\n  (memory $$myMemory1 (;1;) (export \"$myMemory1\") 1 1 shared)\n  (func $test (;0;) (export \"test\")\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.atomic.load acqrel offset=1\n    i32.atomic.rmw.or $$myMemory1 acqrel offset=2\n    i32.atomic.store $$myMemory1 acqrel offset=3\n    i32.atomic.load offset=1\n    i32.atomic.rmw.or $$myMemory1 offset=2\n    i32.atomic.store $$myMemory1 offset=3\n    i32.atomic.load offset=1\n    i32.atomic.rmw.or $$myMemory1 offset=2\n    i32.atomic.store $$myMemory1 offset=3\n    i32.atomic.load acqrel offset=1\n    i32.atomic.rmw.or acqrel offset=2\n    i32.atomic.store acqrel offset=3\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 159>(WasmDisassemblerTest_Atomics_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Atomics_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Atomics_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Atomics_Test_test_info_() {
    *WasmDisassemblerTest_Atomics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_398e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Atomics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    176,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                176,
            ),
            unique_ptr_398e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Atomics_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Atomics_Test,
                >::internal_new_46c41(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Atomics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// This test case was created using:
/// clang-format off
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// var builder = new WasmModuleBuilder();
/// let mem0 = builder.addMemory(1, 1, true);
/// let mem1 = builder.addMemory(1, 1, true);
///
/// builder.exportMemoryAs("$myMemory0", mem0);
/// builder.exportMemoryAs("$myMemory1", mem1);
///
/// builder.addFunction('test', kSig_v_v)
/// .addBody([
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// kExprI32Const, 0,
/// Both memory indices and acquire release memory order immediate.
/// kAtomicPrefix, kExprI32AtomicLoad, 0x62, mem0, kAtomicAcqRel, 1,
/// kAtomicPrefix, kExprI32AtomicOr, 0x62, mem1, kAtomicAcqRel + (kAtomicAcqRel << 4), 2,
/// kAtomicPrefix, kExprI32AtomicStore, 0x62, mem1, kAtomicAcqRel, 3,
/// Both immediates present but using the default explicitly.
/// kAtomicPrefix, kExprI32AtomicLoad, 0x62, mem0, kAtomicSeqCst, 1,
/// kAtomicPrefix, kExprI32AtomicOr, 0x62, mem1, kAtomicSeqCst + (kAtomicSeqCst << 4), 2,
/// kAtomicPrefix, kExprI32AtomicStore, 0x62, mem1, kAtomicSeqCst, 3,
/// Only the memory index immediate present.
/// kAtomicPrefix, kExprI32AtomicLoad, 0x42, mem0, 1,
/// kAtomicPrefix, kExprI32AtomicOr, 0x42, mem1, 2,
/// kAtomicPrefix, kExprI32AtomicStore, 0x42, mem1, 3,
/// Only the memory order immediate present.
/// kAtomicPrefix, kExprI32AtomicLoad, 0x22, kAtomicAcqRel, 1,
/// kAtomicPrefix, kExprI32AtomicOr, 0x22, kAtomicAcqRel + (kAtomicAcqRel << 4), 2,
/// kAtomicPrefix, kExprI32AtomicStore, 0x22, kAtomicAcqRel, 3,
/// ])
/// .exportFunc();
/// builder.instantiate();
/// /
/// clang-format on
pub static WasmDisassemblerTest_Atomics_Test_TestBody_module_bytes: rt::Const<[u8; 159]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 5, 7, 2, 3, 1, 1, 3, 1, 1, 7, 0x22, 3, 0x0a,
    0x24, 0x6d, 0x79, 0x4d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x30, 2, 0, 0x0a, 0x24, 0x6d, 0x79, 0x4d, 0x65, 0x6d, 0x6f,
    0x72, 0x79, 0x31, 2, 1, 4, 0x74, 0x65, 0x73, 0x74, 0, 0, 0x0a, 0x5e, 1, 0x5c, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41,
    0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0xfe, 0x10, 0x52, 0, 1, 1, 0xfe, 0x33,
    0x52, 1, 0x11, 2, 0xfe, 0x17, 0x52, 1, 1, 3, 0xfe, 0x10, 0x52, 0, 0, 1, 0xfe, 0x33, 0x52, 1, 0, 2, 0xfe, 0x17,
    0x52, 1, 0, 3, 0xfe, 0x10, 0x42, 0, 1, 0xfe, 0x33, 0x42, 1, 2, 0xfe, 0x17, 0x42, 1, 3, 0xfe, 0x10, 0x12, 1, 1,
    0xfe, 0x33, 0x12, 0x11, 2, 0xfe, 0x17, 0x12, 1, 3, 0x0b,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Fp16_Test {
    pub base: WasmDisassemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest_Fp16_Test_vtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test),
    pub SetUp: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test),
    pub TearDown: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test),
    pub TestBody: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test),
    pub Setup: unsafe fn(*mut WasmDisassemblerTest_Fp16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WasmDisassemblerTest_Fp16_Test_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTest_Fp16_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTest_Fp16_Test_vtable {
            destroy: WasmDisassemblerTest_Fp16_Test::dtor,
            delete: |p0| unsafe {
                WasmDisassemblerTest_Fp16_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WasmDisassemblerTest_Fp16_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WasmDisassemblerTest_Fp16_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // This test case was created using:
        // clang-format off
        // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
        // let builder = new WasmModuleBuilder();
        // builder.addMemory(1, 1);
        // builder.addFunction(undefined, kSig_f_v)
        // .addBody([
        // kExprI32Const, 0,
        // kNumericPrefix, ...kExprF32LoadF16, 1, 0,
        // kExprI32Const, 0,
        // kNumericPrefix, ...kExprF32LoadF16, 1, 4,
        // kExprF32Add,
        // kExprI32Const, 0,
        // kNumericPrefix, ...kExprF32LoadF16, 0, 0,
        // kExprF32Add,
        // ]);
        // builder.addFunction(undefined, kSig_v_f)
        // .addBody([
        // kExprI32Const, 0,
        // kExprLocalGet, 0,
        // kNumericPrefix, ...kExprF32StoreF16, 1, 0,
        // kExprI32Const, 0,
        // kExprLocalGet, 0,
        // kNumericPrefix, ...kExprF32StoreF16, 1, 4,
        // kExprI32Const, 0,
        // kExprLocalGet, 0,
        // kNumericPrefix, ...kExprF32StoreF16, 0, 0,
        // ]);
        // /
        // clang-format on
        rt::local!(expected, basic_string<i8>);
        <basic_string<i8>>::ctor(expected);
        let _expected = rt::guard(expected);
        <basic_string<i8>>::op_assign_i8_ptr(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $memory0 1 1)\n  (func $func0 (result f32)\n    i32.const 0\n    f32.load_f16\n    i32.const 0\n    f32.load_f16 offset=4\n    f32.add\n    i32.const 0\n    f32.load_f16 align=1\n    f32.add\n  )\n  (func $func1 (param $var0 f32)\n    i32.const 0\n    local.get $var0\n    f32.store_f16\n    i32.const 0\n    local.get $var0\n    f32.store_f16 offset=4\n    i32.const 0\n    local.get $var0\n    f32.store_f16 align=1\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            CheckDisassemblerOutput(
                base_ArrayVector_T_243_66e3b::<u8, 83>(WasmDisassemblerTest_Fp16_Test_TestBody_module_bytes.p()),
                {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), expected);
                    t_1.live()
                },
            );
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmDisassemblerTest::ctor(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WasmDisassemblerTest_Fp16_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WasmDisassemblerTest_Fp16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WasmDisassemblerTest_Fp16_Test_test_info_() {
    *WasmDisassemblerTest_Fp16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_34e2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Fp16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    231,
                );
                t_2.live()
            },
            GetTypeId_WasmDisassemblerTest(),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                231,
            ),
            unique_ptr_34e2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WasmDisassemblerTest_Fp16_Test>>(TestFactoryImpl::<
                    WasmDisassemblerTest_Fp16_Test,
                >::internal_new_dd787(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WasmDisassemblerTest_Fp16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmDisassemblerTest::dtor(this as *mut WasmDisassemblerTest); }
}

/// This test case was created using:
/// clang-format off
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// builder.addMemory(1, 1);
/// builder.addFunction(undefined, kSig_f_v)
/// .addBody([
/// kExprI32Const, 0,
/// kNumericPrefix, ...kExprF32LoadF16, 1, 0,
/// kExprI32Const, 0,
/// kNumericPrefix, ...kExprF32LoadF16, 1, 4,
/// kExprF32Add,
/// kExprI32Const, 0,
/// kNumericPrefix, ...kExprF32LoadF16, 0, 0,
/// kExprF32Add,
/// ]);
/// builder.addFunction(undefined, kSig_v_f)
/// .addBody([
/// kExprI32Const, 0,
/// kExprLocalGet, 0,
/// kNumericPrefix, ...kExprF32StoreF16, 1, 0,
/// kExprI32Const, 0,
/// kExprLocalGet, 0,
/// kNumericPrefix, ...kExprF32StoreF16, 1, 4,
/// kExprI32Const, 0,
/// kExprLocalGet, 0,
/// kNumericPrefix, ...kExprF32StoreF16, 0, 0,
/// ]);
/// /
/// clang-format on
pub static WasmDisassemblerTest_Fp16_Test_TestBody_module_bytes: rt::Const<[u8; 83]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 9, 2, 0x60, 0, 1, 0x7d, 0x60, 1, 0x7d, 0, 3, 3, 2, 0, 1, 5, 4, 1, 1, 1, 1,
    0x0a, 0x33, 2, 0x16, 0, 0x41, 0, 0xfc, 0x30, 1, 0, 0x41, 0, 0xfc, 0x30, 1, 4, 0x92, 0x41, 0, 0xfc, 0x30, 0, 0,
    0x92, 0x0b, 0x1a, 0, 0x41, 0, 0x20, 0, 0xfc, 0x31, 1, 0, 0x41, 0, 0x20, 0, 0xfc, 0x31, 1, 4, 0x41, 0, 0x20, 0,
    0xfc, 0x31, 0, 0, 0x0b,
]);
