// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/wasm-disassembler-unittest.cc

use crate::lib::memory::{
    UniquePtrOffsetsProvider, UniquePtrWasmDisassemblerTestAtomicsTest,
    UniquePtrWasmDisassemblerTestCustomDescriptorsTest, UniquePtrWasmDisassemblerTestExnrefTest,
    UniquePtrWasmDisassemblerTestFp16Test, UniquePtrWasmDisassemblerTestGcTest,
    UniquePtrWasmDisassemblerTestInvalidNameSectionTest, UniquePtrWasmDisassemblerTestMvpTest,
    UniquePtrWasmDisassemblerTestNamesTest, UniquePtrWasmDisassemblerTestSharedEverythingTest,
    UniquePtrWasmDisassemblerTestSimdTest, UniquePtrWasmDisassemblerTestStringrefTest,
    UniquePtrWasmDisassemblerTestTooManyEndsTest, allocator, make_unique, shared_ptr,
};
use crate::lib::ostream::basic_ostream;
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, basic_regex, regex_replace};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorI32Allocator, VectorU32Allocator};
use crate::src::base::vector::{ConstVector, array_vector_const};
use crate::src::wasm::decoder::ITracer;
use crate::src::wasm::module_decoder::decode_wasm_module_for_disassembler;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::wasm_disassembler_impl::{Indentation, ModuleDisassembler, allocate_offsets_provider};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_wasm_disassembler_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl WasmDisassemblerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const WASM_DISASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestVtable {
            destroy: WasmDisassemblerTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Code that is shared for all tests, the only difference is the input module
/// and expected disassembler output.
pub unsafe fn check_disassembler_output(module_bytes: ConstVector<u8>, expected_output: *mut basic_string<i8>) {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::scoped!(UniquePtrOffsetsProvider, offsets = allocate_offsets_provider());
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        module_result = decode_wasm_module_for_disassembler(module_bytes, offsets.get() as *mut ITracer)
    );
    {
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::from_bool(Result::<shared_ptr<WasmModule>>::ok(module_result)),
                expected_result: true
            }
        );
        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl::<u32>(
                    Message::shl_i8_array::<12>(
                        Message::shl_string(
                            Message::shl_i8_array::<17>(t.live(), rt::literal(b"Decoding error: \0")),
                            WasmError::message(Result::<shared_ptr<WasmModule>>::error(module_result)),
                        ),
                        rt::literal(b" at offset \0"),
                    ),
                    WasmError::offset(Result::<shared_ptr<WasmModule>>::error(module_result)),
                ) as *const Message;
                AssertHelper::construct_string_view(
                    t_3.p(),
                    TestPartResultType::FatalFailure,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                        __size: 55,
                        _of: std::marker::PhantomData,
                    },
                    30,
                    <basic_string<i8>>::to_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"module_result.ok()".as_ptr(),
                            c"false".as_ptr(),
                            c"true".as_ptr(),
                        );
                        t_2.live()
                    }),
                );
                AssertHelper::assign(t_3.live(), a);
            }
            return;
        }
    }
    let module = (*Result::<shared_ptr<WasmModule>>::value(module_result)).get();
    let wire_bytes = ModuleWireBytes::new(module_bytes);
    rt::object!(names = NamesProvider::construct(module, module_bytes));
    rt::object!(output_sb = MultiLineStringBuilder::construct());
    let no_offsets = false;
    rt::object!(
        md = ModuleDisassembler::construct(
            output_sb,
            module,
            names,
            wire_bytes,
            allocator,
            UniquePtrOffsetsProvider::new_move(&raw mut offsets),
            std::ptr::null_mut::<VectorI32Allocator>()
        )
    );
    let max_mb: usize = 100; // Even 1 would be enough.
    ModuleDisassembler::print_module(md, Indentation::new(0, 2), max_mb);
    rt::object!(output = basic_ostringstream::construct());
    MultiLineStringBuilder::write_to(
        output_sb,
        output as *mut basic_ostream,
        no_offsets,
        std::ptr::null_mut::<VectorU32Allocator>(),
    );
    // Remove comment lines from expected output since they cannot be recovered
    // by a disassembler.
    // They were also used as part of the C++/WAT polyglot trick described below.
    rt::object!(comment_regex = basic_regex::construct_with_p(c" *;;[^\\n]*\\n?".as_ptr(), ECMA_SCRIPT));
    {
        rt::temp!(t, basic_string<i8>);
        regex_replace(t.p(), expected_output, comment_regex, rt::EMPTY.as_ptr(), MATCH_DEFAULT);
        <basic_string<i8>>::assign_move(expected_output, t.live());
    }
    let mut output_str = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        basic_ostringstream::str(t.p(), output);
        regex_replace(&raw mut output_str, t.live(), comment_regex, rt::EMPTY.as_ptr(), MATCH_DEFAULT);
    }
    let _output_str = rt::guard(&raw mut output_str);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_string_basic_string(
            &raw mut gtest_ar,
            c"expected_output".as_ptr(),
            c"output_str".as_ptr(),
            expected_output,
            &raw const output_str,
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
                    c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                    56,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestMvpTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestMvpTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; Imports.\n  (global $env.imported_global (;0;) (import \"env\" \"imported_global\") i32)\n  (func $env.imported_function (;0;) (import \"env\" \"imported_function\"))\n  ;; Table and memory sections.\n  (table $table0 4 funcref)\n  (memory $memory0 0 1)\n  ;; Non-imported globals: mutable, non-mutable, exported.\n  (global $global1 (mut i32) (i32.const 0))\n  (global $global2 i32 (global.get $env.imported_global))\n  (global $exported_global (;3;) (export \"exported_global\") i64 (i64.const 0))\n  ;; Element section for table initialization.\n  (elem $elem0 (i32.const 0) (ref func) (ref.func $env.imported_function) (ref.func $func1) (ref.func $func1) (ref.func $func3))\n  ;; Instructions on globals, locals, parameters.\n  (func $func1 (param $var0 i32)\n    (local $var1 i64)\n    local.get $var0\n    local.tee $var0\n    local.set $var0\n    local.get $var1\n    local.tee $var1\n    local.set $var1\n    global.get $global1\n    global.set $global1\n  )\n  ;; i32 operations.\n  (func $func2 (result i32)\n    ;; Comparisons and constant literals.\n    i32.const 0\n    i32.eqz\n    i32.const 1\n    i32.eq\n    i32.const -1\n    i32.ne\n    i32.const 2147483647\n    i32.lt_s\n    i32.const -2147483648\n    i32.lt_u\n    i32.const 0\n    i32.gt_s\n    i32.const 0\n    i32.gt_u\n    i32.const 0\n    i32.le_s\n    i32.const 0\n    i32.le_u\n    i32.const 0\n    i32.ge_s\n    i32.const 0\n    i32.ge_u\n    ;; Bitcounting.\n    i32.clz\n    i32.ctz\n    i32.popcnt\n    ;; Arithmetic and logic.\n    i32.const 0\n    i32.add\n    i32.const 0\n    i32.sub\n    i32.const 0\n    i32.mul\n    i32.const 0\n    i32.div_s\n    i32.const 0\n    i32.div_u\n    i32.const 0\n    i32.rem_s\n    i32.const 0\n    i32.rem_u\n    i32.const 0\n    i32.and\n    i32.const 0\n    i32.or\n    i32.const 0\n    i32.xor\n    i32.const 0\n    i32.shl\n    i32.const 0\n    i32.shr_s\n    i32.const 0\n    i32.shr_u\n    i32.const 0\n    i32.rotl\n    i32.const 0\n    i32.rotr\n    drop\n    ;; Conversions.\n    i64.const 0\n    i32.wrap_i64\n    drop\n    f32.const 0.0\n    i32.trunc_f32_s\n    drop\n    f32.const 0.0\n    i32.trunc_f32_u\n    drop\n    f64.const 0.0\n    i32.trunc_f64_s\n    drop\n    f64.const 0.0\n    i32.trunc_f64_u\n    drop\n    f32.const 0.0\n    i32.reinterpret_f32\n    i32.extend8_s\n    i32.extend16_s\n  )\n  ;; i64 operations.\n  (func $func3 (result i64)\n    ;; Comparisons and constant literals.\n    i64.const 0\n    i64.eqz\n    drop\n    i64.const 1\n    i64.const -1\n    i64.eq\n    drop\n    i64.const -9223372036854775808\n    i64.const 9223372036854775807\n    i64.ne\n    drop\n    i64.const 0\n    i64.const 0\n    i64.lt_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.lt_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.gt_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.gt_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.le_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.le_u\n    drop\n    i64.const 0\n    i64.const 0\n    i64.ge_s\n    drop\n    i64.const 0\n    i64.const 0\n    i64.ge_u\n    drop\n    ;; Bitcounting.\n    i64.const 0\n    i64.clz\n    i64.ctz\n    i64.popcnt\n    ;; Arithmetic and logic.\n    i64.const 0\n    i64.add\n    i64.const 0\n    i64.sub\n    i64.const 0\n    i64.mul\n    i64.const 0\n    i64.div_s\n    i64.const 0\n    i64.div_u\n    i64.const 0\n    i64.rem_s\n    i64.const 0\n    i64.rem_u\n    i64.const 0\n    i64.and\n    i64.const 0\n    i64.or\n    i64.const 0\n    i64.xor\n    i64.const 0\n    i64.shl\n    i64.const 0\n    i64.shr_s\n    i64.const 0\n    i64.shr_u\n    i64.const 0\n    i64.rotl\n    i64.const 0\n    i64.rotr\n    drop\n    ;; Conversions.\n    i32.const 0\n    i64.extend_i32_s\n    drop\n    i32.const 0\n    i64.extend_i32_u\n    drop\n    f32.const 0.0\n    i64.trunc_f32_s\n    drop\n    f32.const 0.0\n    i64.trunc_f32_u\n    drop\n    f64.const 0.0\n    i64.trunc_f64_s\n    drop\n    f64.const 0.0\n    i64.trunc_f64_u\n    drop\n    f64.const 0.0\n    i64.reinterpret_f64\n    i64.extend8_s\n    i64.extend16_s\n    i64.extend32_s\n  )\n  ;; f32 operations.\n  (func $func4 (result f32)\n    ;; Comparisons and constant literals.\n    f32.const 0.0\n    f32.const -0.0\n    f32.eq\n    drop\n    f32.const 1\n    f32.const -1\n    f32.ne\n    drop\n    f32.const inf\n    f32.const -inf\n    f32.lt\n    drop\n    f32.const nan\n    f32.const -nan\n    f32.gt\n    drop\n    ;; Non-canonical NaN encodings.\n    f32.const +nan:0x1\n    f32.const +nan:0xfffff\n    f32.le\n    drop\n    ;; TODO(dlehmann): Change to `0.1`, once `ImmediatesPrinter` is improved to\n    ;; print floats as shortest round-trippable decimal representation.\n    f32.const 0.100000001\n    f32.const 1234567.5\n    f32.ge\n    drop\n    ;; Arithmetic.\n    f32.const 0.0\n    f32.abs\n    f32.neg\n    f32.ceil\n    f32.floor\n    f32.trunc\n    f32.nearest\n    f32.sqrt\n    f32.const 0.0\n    f32.add\n    f32.const 0.0\n    f32.sub\n    f32.const 0.0\n    f32.mul\n    f32.const 0.0\n    f32.div\n    f32.const 0.0\n    f32.min\n    f32.const 0.0\n    f32.max\n    f32.const 0.0\n    f32.copysign\n    drop\n    ;; Conversions.\n    i32.const 0\n    f32.convert_i32_s\n    drop\n    i32.const 0\n    f32.convert_i32_u\n    drop\n    i64.const 0\n    f32.convert_i64_s\n    drop\n    i64.const 0\n    f32.convert_i64_u\n    drop\n    f64.const 0.0\n    f32.demote_f64\n    drop\n    i32.const 0\n    f32.reinterpret_i32\n  )\n  ;; f64 operations.\n  (func $func5 (result f64)\n    ;; Comparisons and constant literals.\n    f64.const 0.0\n    f64.const -0.0\n    f64.eq\n    drop\n    f64.const 1\n    f64.const -1\n    f64.ne\n    drop\n    f64.const inf\n    f64.const -inf\n    f64.lt\n    drop\n    f64.const nan\n    f64.const -nan\n    f64.gt\n    drop\n    ;; Non-canonical NaN encodings.\n    f64.const +nan:0x1\n    f64.const +nan:0xfffffffffffff\n    f64.le\n    drop\n    f64.const 0.1\n    f64.const 1234567.5\n    f64.ge\n    drop\n    ;; Arithmetic.\n    f64.const 0.0\n    f64.abs\n    f64.neg\n    f64.ceil\n    f64.floor\n    f64.trunc\n    f64.nearest\n    f64.sqrt\n    f64.const 0.0\n    f64.add\n    f64.const 0.0\n    f64.sub\n    f64.const 0.0\n    f64.mul\n    f64.const 0.0\n    f64.div\n    f64.const 0.0\n    f64.min\n    f64.const 0.0\n    f64.max\n    f64.const 0.0\n    f64.copysign\n    drop\n    ;; Conversions.\n    i32.const 0\n    f64.convert_i32_s\n    drop\n    i32.const 0\n    f64.convert_i32_u\n    drop\n    i64.const 0\n    f64.convert_i64_s\n    drop\n    i64.const 0\n    f64.convert_i64_u\n    drop\n    f32.const 0.0\n    f64.promote_f32\n    drop\n    i64.const 0\n    f64.reinterpret_i64\n  )\n  ;; Control-flow.\n  (func $func6\n    ;; Calls and return.\n    call $func7\n    i64.const 0\n    i32.const 0\n    call_indirect (param i64) (result f64)\n    return\n    ;; Blocks and loops, with and without block type.\n    block $label0\n      loop $label1\n        block (result i64)\n          loop $label2 (result i64)\n            ;; Branches\n            br $label0\n            i32.const 0\n            br_if $label1\n            i32.const 0\n            br_table $label0 $label1 $label1 $label2\n            i64.const 0\n          end $label2\n        end\n        drop\n      end $label1\n    end $label0\n    ;; Select and if.\n    i64.const 0\n    i64.const 1\n    i32.const 0\n    select\n    drop\n    i32.const 0\n    if (result i64)\n      i64.const 0\n    else\n      i64.const 1\n    end\n    drop\n  )\n  ;; Memory operations.\n  (func $func7\n    ;; Loads.\n    i32.const 0\n    i32.load\n    drop\n    i32.const 0\n    ;; Non-default memargs.\n    i64.load offset=3\n    drop\n    i32.const 0\n    f32.load align=2\n    drop\n    i32.const 0\n    f64.load offset=3 align=4\n    drop\n    i32.const 0\n    i32.load8_s\n    drop\n    i32.const 0\n    i32.load8_u\n    drop\n    i32.const 0\n    i32.load16_s\n    drop\n    i32.const 0\n    i32.load16_u\n    drop\n    i32.const 0\n    i64.load8_s\n    drop\n    i32.const 0\n    i64.load8_u\n    drop\n    i32.const 0\n    i64.load16_s\n    drop\n    i32.const 0\n    i64.load16_u\n    drop\n    i32.const 0\n    i64.load32_s\n    drop\n    i32.const 0\n    i64.load32_u\n    drop\n    ;; Stores.\n    i32.const 0\n    i32.const 0\n    i32.store\n    i32.const 0\n    i64.const 0\n    i64.store\n    i32.const 0\n    f32.const 0.0\n    f32.store\n    i32.const 0\n    f64.const 0.0\n    f64.store\n    i32.const 0\n    i32.const 0\n    i32.store8\n    i32.const 0\n    i32.const 0\n    i32.store16\n    i32.const 0\n    i64.const 0\n    i64.store8\n    i32.const 0\n    i64.const 0\n    i64.store16\n    i32.const 0\n    i64.const 0\n    i64.store32\n    ;; Other memory instructions.\n    memory.size\n    memory.grow\n    drop\n  )\n  ;; Other instructions. (Also an exported function.)\n  (func $exported_function (;8;) (export \"exported_function\")\n    nop\n    unreachable\n  )\n  ;; Data and element sections.\n  (data (global.get $env.imported_global) \"foo\\0a\\00\")\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(array_vector_const::<u8, 1187>(MODULE_BYTES.p()), {
                <basic_string<i8>>::construct_copy(t.p(), expected);
                t.live()
            });
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestMvpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Mvp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                59,
            ),
            UniquePtrWasmDisassemblerTestMvpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestMvpTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestMvpTest>::new_wasm_disassembler_test_mvp_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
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
pub static MODULE_BYTES: rt::Const<[u8; 1187]> = rt::Const::new([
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

impl WasmDisassemblerTestMvpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_MVP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestMvpTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestMvpTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestMvpTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestMvpTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestMvpTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestMvpTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestMvpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_MVP_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestMvpTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestMvpTestVtable {
            destroy: WasmDisassemblerTestMvpTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestMvpTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestMvpTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestNamesTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestNamesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // You can create a binary with a custom name section from the text format via
        // `wat2wasm --debug-names`.
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; TODO(jkummerow): This type name is missing from the disassembler ouput.\n  ;; (type $type_with_name (;0;) (func (param f32)))\n  (global $imported_global_with_name (;0;) (import \"env\" \"imported_global\") i32)\n  (func $imported_function_with_name (;0;) (import \"env\" \"imported_function\"))\n  (table $table_with_name (;0;) 0 funcref)\n  (memory $memory_with_name (;0;) 0)\n  (global $global_with_name (;1;) i32 (i32.const 0))\n  (global $exported_global_with_name (;2;) (export \"exported_global\") i32 (i32.const 0))\n  (elem $elem_with_name (;0;) (ref func) (ref.func $function_with_name))\n  (func $function_with_name (;1;) (param $param_with_name_1 (;0;) i32) (param $param_with_name_2 (;1;) i32) (param $param_with_name_3 (;2;) i64)\n    local.get $param_with_name_1\n    drop\n    local.get $param_with_name_2\n    drop\n    local.get $param_with_name_3\n    drop\n  )\n  (func $exported_function_with_name (;2;) (export \"exported_function\")\n    ;; Local variables.\n    (local $local_with_name_1 i32)\n    (local $local_with_name_2 i32)\n    (local $local_with_name_3 i64)\n    local.get $local_with_name_1\n    drop\n    local.get $local_with_name_2\n    drop\n    local.get $local_with_name_3\n    drop\n  )\n  ;; TODO(jkummerow): Functions with a named type are printed with their type\n  ;; inline instead of as follows.\n  ;; (func $another_function (;3;) (type $type_with_name)\n  ;; )\n  ;; For compatibility with the legacy DevTools behavior, we don't print data\n  ;; segment names. If we change that, uncomment the following line.\n  ;; (data $data_with_name (;0;) (i32.const 0) \"foo\\0a\\00\")\n  (data (i32.const 0) \"foo\\0a\\00\")\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(array_vector_const::<u8, 538>(TEST_BODY_MODULE_BYTES.p()), {
                <basic_string<i8>>::construct_copy(t.p(), expected);
                t.live()
            });
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_NAMES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_names_test_test_info() {
    *WASM_DISASSEMBLER_TEST_NAMES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestNamesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Names".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                88,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                88,
            ),
            UniquePtrWasmDisassemblerTestNamesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestNamesTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestNamesTest>::new_wasm_disassembler_test_names_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// You can create a binary with a custom name section from the text format via
/// `wat2wasm --debug-names`.
pub static TEST_BODY_MODULE_BYTES: rt::Const<[u8; 538]> = rt::Const::new([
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

impl WasmDisassemblerTestNamesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_NAMES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestNamesTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestNamesTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestNamesTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestNamesTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestNamesTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestNamesTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestNamesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_NAMES_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestNamesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestNamesTestVtable {
            destroy: WasmDisassemblerTestNamesTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestNamesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestNamesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestInvalidNameSectionTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestInvalidNameSectionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            basic_string<i8>,
            expected = <basic_string<i8>>::construct_with_s(
                c"(module\n  (table $x (;0;) 0 funcref)\n)\n".as_ptr(),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 196>(
                    WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_TEST_BODY_MODULE_BYTES.p(),
                ),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_invalid_name_section_test_test_info() {
    *WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestInvalidNameSectionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidNameSection".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrWasmDisassemblerTestInvalidNameSectionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestInvalidNameSectionTest>>(TestFactoryImplVtable::<WasmDisassemblerTestInvalidNameSectionTest>::new_wasm_disassembler_test_invalid_name_section_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 196]> =
    rt::Const::new([
        0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 4, 4, 1, 0x70, 0, 0, 0, 0xb3, 1, 4, 0x6e, 0x61, 0x6d, 0x65, 1, 4, 1, 0, 1,
        0x78, 2, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 3, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 4, 4, 1,
        0, 1, 0x78, 5, 4, 1, 0, 1, 0x78, 6, 4, 1, 0, 1, 0x78, 7, 4, 1, 0, 1, 0x78, 8, 4, 1, 0, 1, 0x78, 9, 4, 1, 0, 1,
        0x78, 0x0a, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 0x0b, 4, 1, 0, 1, 0x78, 1, 4, 1, 0, 1, 0x78, 2, 0x0b,
        2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 3, 0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 4, 4, 1, 0, 1, 0x78, 5,
        4, 1, 0, 1, 0x78, 6, 4, 1, 0, 1, 0x78, 7, 4, 1, 0, 1, 0x78, 8, 4, 1, 0, 1, 0x78, 9, 4, 1, 0, 1, 0x78, 0x0a,
        0x0b, 2, 0, 1, 0, 1, 0x78, 1, 1, 0, 1, 0x78, 0x0b, 4, 1, 0, 1, 0x78,
    ]);

impl WasmDisassemblerTestInvalidNameSectionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestInvalidNameSectionTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestInvalidNameSectionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_INVALID_NAME_SECTION_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTestInvalidNameSectionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTestInvalidNameSectionTestVtable {
        destroy: WasmDisassemblerTestInvalidNameSectionTest::destroy,
        delete: |p0| unsafe {
            WasmDisassemblerTestInvalidNameSectionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmDisassemblerTestInvalidNameSectionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestSimdTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestSimdTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $memory0 0)\n  ;; Function with SIMD type and constant.\n  (func $func0 (result v128)\n    ;; We always print v128 constants as hexadecimal 4*i32.\n    v128.const i32x4 0x00000000 0x00000000 0x00000000 0x00000000\n  )\n  (func $func1\n    ;; SIMD load and stores.\n    i32.const 0\n    v128.load\n    drop\n    i32.const 0\n    ;; Non-default memargs.\n    v128.load8x8_s offset=3\n    drop\n    i32.const 0\n    v128.load8x8_u align=2\n    drop\n    i32.const 0\n    v128.load16x4_s offset=3 align=4\n    drop\n    i32.const 0\n    v128.load16x4_u\n    drop\n    i32.const 0\n    v128.load32x2_s\n    drop\n    i32.const 0\n    v128.load32x2_u\n    drop\n    i32.const 0\n    v128.load8_splat\n    drop\n    i32.const 0\n    v128.load16_splat\n    drop\n    i32.const 0\n    v128.load32_splat\n    drop\n    i32.const 0\n    v128.load64_splat\n    drop\n    i32.const 0\n    v128.load32_zero\n    drop\n    i32.const 0\n    v128.load64_zero\n    drop\n    i32.const 0\n    ;; Call function instead of repeating large immediate(s) all the time.\n    call $func0\n    v128.store\n    i32.const 0\n    call $func0\n    v128.load8_lane 0\n    drop\n    i32.const 0\n    call $func0\n    v128.load16_lane 1\n    drop\n    i32.const 0\n    call $func0\n    v128.load32_lane 3\n    drop\n    i32.const 0\n    call $func0\n    v128.load64_lane 0\n    drop\n    i32.const 0\n    call $func0\n    v128.store16_lane 0\n    i32.const 0\n    call $func0\n    v128.store32_lane 1\n    i32.const 0\n    call $func0\n    v128.store64_lane 0\n    ;; Other SIMD instructions.\n    call $func0\n    call $func0\n    i8x16.shuffle 0 1 2 3 0 1 2 3 0 1 2 3 0 1 2 3\n    call $func0\n    i8x16.swizzle\n    drop\n    ;; splat\n    i32.const 0\n    i8x16.splat\n    drop\n    i32.const 0\n    i16x8.splat\n    drop\n    i32.const 0\n    i32x4.splat\n    drop\n    i64.const 0\n    i64x2.splat\n    drop\n    f32.const 0.0\n    f32x4.splat\n    drop\n    f64.const 0.0\n    f64x2.splat\n    drop\n    ;; extract_lane and replace_lane\n    call $func0\n    i8x16.extract_lane_s 0\n    drop\n    call $func0\n    i8x16.extract_lane_u 0\n    drop\n    call $func0\n    i16x8.extract_lane_s 0\n    drop\n    call $func0\n    i16x8.extract_lane_u 0\n    drop\n    call $func0\n    i32x4.extract_lane 0\n    drop\n    call $func0\n    i64x2.extract_lane 0\n    drop\n    call $func0\n    f32x4.extract_lane 0\n    drop\n    call $func0\n    f64x2.extract_lane 0\n    drop\n    call $func0\n    i32.const 0\n    i8x16.replace_lane 0\n    i32.const 0\n    i16x8.replace_lane 0\n    i32.const 0\n    i32x4.replace_lane 0\n    i64.const 0\n    i64x2.replace_lane 0\n    f32.const 0.0\n    f32x4.replace_lane 0\n    f64.const 0.0\n    f64x2.replace_lane 0\n    ;; Comparisons: i8\n    call $func0\n    i8x16.eq\n    call $func0\n    i8x16.ne\n    call $func0\n    i8x16.lt_s\n    call $func0\n    i8x16.lt_u\n    call $func0\n    i8x16.gt_s\n    call $func0\n    i8x16.gt_u\n    call $func0\n    i8x16.le_s\n    call $func0\n    i8x16.le_u\n    call $func0\n    i8x16.ge_s\n    call $func0\n    i8x16.ge_u\n    ;; Comparisons: i16\n    call $func0\n    i16x8.eq\n    call $func0\n    i16x8.ne\n    call $func0\n    i16x8.lt_s\n    call $func0\n    i16x8.lt_u\n    call $func0\n    i16x8.gt_s\n    call $func0\n    i16x8.gt_u\n    call $func0\n    i16x8.le_s\n    call $func0\n    i16x8.le_u\n    call $func0\n    i16x8.ge_s\n    call $func0\n    i16x8.ge_u\n    ;; Comparisons: i32\n    call $func0\n    i32x4.eq\n    call $func0\n    i32x4.ne\n    call $func0\n    i32x4.lt_s\n    call $func0\n    i32x4.lt_u\n    call $func0\n    i32x4.gt_s\n    call $func0\n    i32x4.gt_u\n    call $func0\n    i32x4.le_s\n    call $func0\n    i32x4.le_u\n    call $func0\n    i32x4.ge_s\n    call $func0\n    i32x4.ge_u\n    ;; Comparisons: i64\n    call $func0\n    i64x2.eq\n    call $func0\n    i64x2.ne\n    call $func0\n    i64x2.lt_s\n    call $func0\n    i64x2.gt_s\n    call $func0\n    i64x2.le_s\n    call $func0\n    i64x2.ge_s\n    ;; Comparisons: f32\n    call $func0\n    f32x4.eq\n    call $func0\n    f32x4.ne\n    call $func0\n    f32x4.lt\n    call $func0\n    f32x4.gt\n    call $func0\n    f32x4.le\n    call $func0\n    f32x4.ge\n    ;; Comparisons: f64\n    call $func0\n    f64x2.eq\n    call $func0\n    f64x2.ne\n    call $func0\n    f64x2.lt\n    call $func0\n    f64x2.gt\n    call $func0\n    f64x2.le\n    call $func0\n    f64x2.ge\n    ;; Bitwise operations.\n    v128.not\n    call $func0\n    v128.and\n    call $func0\n    v128.andnot\n    call $func0\n    v128.or\n    call $func0\n    v128.xor\n    call $func0\n    call $func0\n    v128.bitselect\n    v128.any_true\n    drop\n    ;; Floating-point demotion and promotions.\n    call $func0\n    f32x4.demote_f64x2_zero\n    f64x2.promote_low_f32x4\n    ;; i8 operations.\n    i8x16.abs\n    i8x16.neg\n    i8x16.popcnt\n    i8x16.all_true\n    drop\n    call $func0\n    i8x16.bitmask\n    drop\n    call $func0\n    call $func0\n    i8x16.narrow_i16x8_s\n    call $func0\n    i8x16.narrow_i16x8_u\n    i32.const 0\n    i8x16.shl\n    i32.const 0\n    i8x16.shr_s\n    i32.const 0\n    i8x16.shr_u\n    call $func0\n    i8x16.add\n    call $func0\n    i8x16.add_sat_s\n    call $func0\n    i8x16.add_sat_u\n    call $func0\n    i8x16.sub\n    call $func0\n    i8x16.sub_sat_s\n    call $func0\n    i8x16.sub_sat_u\n    call $func0\n    i8x16.min_s\n    call $func0\n    i8x16.min_u\n    call $func0\n    i8x16.max_s\n    call $func0\n    i8x16.max_u\n    call $func0\n    i8x16.avgr_u\n    ;; i16 operations.\n    i16x8.abs\n    i16x8.neg\n    call $func0\n    i16x8.q15mulr_sat_s\n    i16x8.all_true\n    drop\n    call $func0\n    i16x8.bitmask\n    drop\n    call $func0\n    call $func0\n    i16x8.narrow_i32x4_s\n    call $func0\n    i16x8.narrow_i32x4_u\n    i16x8.extend_low_i8x16_s\n    i16x8.extend_high_i8x16_s\n    i16x8.extend_low_i8x16_u\n    i16x8.extend_high_i8x16_u\n    i32.const 0\n    i16x8.shl\n    i32.const 0\n    i16x8.shr_s\n    i32.const 0\n    i16x8.shr_u\n    call $func0\n    i16x8.add\n    call $func0\n    i16x8.add_sat_s\n    call $func0\n    i16x8.add_sat_u\n    call $func0\n    i16x8.sub\n    call $func0\n    i16x8.sub_sat_s\n    call $func0\n    i16x8.sub_sat_u\n    call $func0\n    i16x8.mul\n    call $func0\n    i16x8.min_s\n    call $func0\n    i16x8.min_u\n    call $func0\n    i16x8.max_s\n    call $func0\n    i16x8.max_u\n    call $func0\n    i16x8.avgr_u\n    ;; i32 operations.\n    i32x4.abs\n    i32x4.neg\n    i32x4.all_true\n    drop\n    call $func0\n    i32x4.bitmask\n    drop\n    call $func0\n    i32x4.extend_low_i16x8_s\n    i32x4.extend_high_i16x8_s\n    i32x4.extend_low_i16x8_u\n    i32x4.extend_high_i16x8_u\n    i32.const 0\n    i32x4.shl\n    i32.const 0\n    i32x4.shr_s\n    i32.const 0\n    i32x4.shr_u\n    call $func0\n    i32x4.add\n    call $func0\n    i32x4.sub\n    call $func0\n    i32x4.mul\n    call $func0\n    i32x4.min_s\n    call $func0\n    i32x4.min_u\n    call $func0\n    i32x4.max_s\n    call $func0\n    i32x4.max_u\n    call $func0\n    i32x4.dot_i16x8_s\n    ;; i64 operations.\n    i64x2.abs\n    i64x2.neg\n    i64x2.all_true\n    drop\n    call $func0\n    i64x2.bitmask\n    drop\n    call $func0\n    i64x2.extend_low_i32x4_s\n    i64x2.extend_high_i32x4_s\n    i64x2.extend_low_i32x4_u\n    i64x2.extend_high_i32x4_u\n    i32.const 0\n    i64x2.shl\n    i32.const 0\n    i64x2.shr_s\n    i32.const 0\n    i64x2.shr_u\n    call $func0\n    i64x2.add\n    call $func0\n    i64x2.sub\n    call $func0\n    i64x2.mul\n    ;; f32 operations.\n    f32x4.ceil\n    f32x4.floor\n    f32x4.trunc\n    f32x4.nearest\n    f32x4.abs\n    f32x4.neg\n    f32x4.sqrt\n    call $func0\n    f32x4.add\n    call $func0\n    f32x4.sub\n    call $func0\n    f32x4.mul\n    call $func0\n    f32x4.div\n    call $func0\n    f32x4.min\n    call $func0\n    f32x4.max\n    call $func0\n    f32x4.pmin\n    call $func0\n    f32x4.pmax\n    ;; f64 operations.\n    f64x2.ceil\n    f64x2.floor\n    f64x2.trunc\n    f64x2.nearest\n    f64x2.abs\n    f64x2.neg\n    f64x2.sqrt\n    call $func0\n    f64x2.add\n    call $func0\n    f64x2.sub\n    call $func0\n    f64x2.mul\n    call $func0\n    f64x2.div\n    call $func0\n    f64x2.min\n    call $func0\n    f64x2.max\n    call $func0\n    f64x2.pmin\n    call $func0\n    f64x2.pmax\n    ;; Extended integer arithmetic.\n    i16x8.extadd_pairwise_i8x16_s\n    i16x8.extadd_pairwise_i8x16_u\n    i32x4.extadd_pairwise_i16x8_s\n    i32x4.extadd_pairwise_i16x8_u\n    call $func0\n    i16x8.extmul_low_i8x16_s\n    call $func0\n    i16x8.extmul_high_i8x16_s\n    call $func0\n    i16x8.extmul_low_i8x16_u\n    call $func0\n    i16x8.extmul_high_i8x16_u\n    call $func0\n    i32x4.extmul_low_i16x8_s\n    call $func0\n    i32x4.extmul_high_i16x8_s\n    call $func0\n    i32x4.extmul_low_i16x8_u\n    call $func0\n    i32x4.extmul_high_i16x8_u\n    call $func0\n    i64x2.extmul_low_i32x4_s\n    call $func0\n    i64x2.extmul_high_i32x4_s\n    call $func0\n    i64x2.extmul_low_i32x4_u\n    call $func0\n    i64x2.extmul_high_i32x4_u\n    ;; Conversions.\n    i32x4.trunc_sat_f32x4_s\n    i32x4.trunc_sat_f32x4_u\n    f32x4.convert_i32x4_s\n    f32x4.convert_i32x4_u\n    i32x4.trunc_sat_f64x2_s_zero\n    i32x4.trunc_sat_f64x2_u_zero\n    f64x2.convert_low_i32x4_s\n    f64x2.convert_low_i32x4_u\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 1164>(WASM_DISASSEMBLER_TEST_SIMD_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_SIMD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_simd_test_test_info() {
    *WASM_DISASSEMBLER_TEST_SIMD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestSimdTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Simd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                110,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                110,
            ),
            UniquePtrWasmDisassemblerTestSimdTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestSimdTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestSimdTest>::new_wasm_disassembler_test_simd_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_SIMD_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 1164]> = rt::Const::new([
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

impl WasmDisassemblerTestSimdTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_SIMD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestSimdTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestSimdTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestSimdTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestSimdTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestSimdTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestSimdTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestSimdTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_SIMD_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestSimdTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestSimdTestVtable {
            destroy: WasmDisassemblerTestSimdTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestSimdTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestSimdTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestGcTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestGcTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Since WABT's `wat2wasm` didn't support some GC features yet, I used
        // Binaryen's `wasm-as --enable-gc --hybrid` here to produce the binary.
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  ;; Empty recgroups are useless but supported.\n  (rec)\n  (rec)\n  ;; Structs.\n  (type $type0 (struct))\n  (type $type1 (struct (field $field0 i32)))\n  (type $type2 (struct (field $field0 (mut i32)) (field $field1 (mut i64))))\n  (type $type3 (struct (field $field0 i8) (field $field1 (mut i16))))\n  ;; Arrays.\n  (type $type4 (array (field i64)))\n  (type $type5 (array (field (mut i64))))\n  (type $type6 (array (field i8)))\n  ;; References to other types, mutual recursion.\n  (type $type7 (struct (field $field0 (ref $type0))))\n  (rec\n    (type $type8 (struct (field $field0 (ref $type9))))\n    (type $type9 (struct (field $field0 (ref $type8))))\n  )\n  ;; Subtyping constraints.\n  (type $type10 (sub $type0 (struct (field $field0 i32))))\n  (type $type12 (sub final $type0 (struct (field $field0 (mut i32)))))\n  ;; Empty recgroups are useless but supported.\n  (rec)\n  (rec)\n  ;; Globals using reference types.\n  (global $env.imported_global (;0;) (import \"env\" \"imported_global\") (ref $type7))\n  (global $env.another_global (;1;) (import \"env\" \"another_global\") (ref $type8))\n  (global $global2 anyref (ref.null none))\n  (global $global3 (mut eqref) (ref.null none))\n  ;; Function with GC instructions and taking GC types as parameters.\n  (func $func0 (param $var0 (ref $type1)) (param $var1 eqref)\n    ;; Structs.\n    struct.new_default $type1\n    struct.get $type1 $field0\n    drop\n    struct.new_default $type2\n    i32.const 0\n    struct.set $type2 $field0\n    struct.new_default $type3\n    struct.get_s $type3 $field0\n    drop\n    struct.new_default $type3\n    struct.get_u $type3 $field1\n    drop\n    ;; Arrays.\n    array.new_fixed $type4 0\n    drop\n    i32.const 0\n    array.new_default $type4\n    array.len\n    drop\n    i64.const 0\n    i32.const 0\n    array.new $type4\n    i32.const 0\n    array.get $type4\n    drop\n    i32.const 0\n    array.new_default $type5\n    i32.const 0\n    i64.const 0\n    array.set $type5\n    i32.const 0\n    array.new_default $type6\n    i32.const 0\n    array.get_s $type6\n    drop\n    i32.const 0\n    array.new_default $type6\n    i32.const 0\n    array.get_u $type6\n    drop\n    ;; References.\n    local.get $var1\n    local.get $var1\n    ref.eq\n    drop\n    local.get $var1\n    ref.test $type0\n    drop\n    local.get $var0\n    ref.cast $type0\n    drop\n    local.get $var0\n    ref.test null $type0\n    drop\n    local.get $var0\n    ref.cast null $type0\n    drop\n    ;; Branches.\n    block $label0 (result (ref $type1))\n      local.get $var0\n      br_on_non_null $label0\n      local.get $var0\n      br_on_cast $label0 (ref null $type0) (ref $type1)\n      drop\n      local.get $var0\n      br_on_cast_fail $label0 (ref $type0) (ref null $type1)\n      drop\n      local.get $var0\n    end $label0\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 312>(WASM_DISASSEMBLER_TEST_GC_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_GC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_gc_test_test_info() {
    *WASM_DISASSEMBLER_TEST_GC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestGcTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Gc".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrWasmDisassemblerTestGcTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestGcTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestGcTest>::new_wasm_disassembler_test_gc_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Since WABT's `wat2wasm` didn't support some GC features yet, I used
/// Binaryen's `wasm-as --enable-gc --hybrid` here to produce the binary.
pub static WASM_DISASSEMBLER_TEST_GC_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 312]> = rt::Const::new([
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

impl WasmDisassemblerTestGcTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_GC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestGcTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestGcTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestGcTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestGcTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestGcTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestGcTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestGcTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_GC_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestGcTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestGcTestVtable {
            destroy: WasmDisassemblerTestGcTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestGcTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestGcTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestCustomDescriptorsTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestCustomDescriptorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (rec\n    (type $type0 (descriptor $type1) (struct))\n    (type $type1 (describes $type0) (descriptor $type2) (struct))\n    (type $type2 (describes $type1) (struct))\n  )\n  (func $func0 (result anyref)\n    ref.null none\n    struct.new_default $type2\n    struct.new_default $type1\n    ref.cast_desc_eq exact $type0\n    ref.get_desc $type0\n    struct.new_default $type2\n    br_on_cast_desc_eq 0 (ref struct) (ref $type1)\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 71>(WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_custom_descriptors_test_test_info() {
    *WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestCustomDescriptorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CustomDescriptors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrWasmDisassemblerTestCustomDescriptorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestCustomDescriptorsTest>>(TestFactoryImplVtable::<WasmDisassemblerTestCustomDescriptorsTest>::new_wasm_disassembler_test_custom_descriptors_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 71]> =
    rt::Const::new([
        0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x1b, 2, 0x4e, 3, 0x50, 0, 0x4d, 1, 0x5f, 0, 0x50, 0, 0x4c, 0, 0x4d, 2,
        0x5f, 0, 0x50, 0, 0x4c, 1, 0x5f, 0, 0x60, 0, 1, 0x6e, 3, 2, 1, 3, 0x0a, 0x1c, 1, 0x1a, 0, 0xd0, 0x71, 0xfb, 1,
        2, 0xfb, 1, 1, 0xfb, 0x23, 0x62, 0, 0xfb, 0x22, 0, 0xfb, 1, 2, 0xfb, 0x25, 0, 0, 0x6b, 1, 0x0b,
    ]);

impl WasmDisassemblerTestCustomDescriptorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestCustomDescriptorsTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestCustomDescriptorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_CUSTOM_DESCRIPTORS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTestCustomDescriptorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTestCustomDescriptorsTestVtable {
        destroy: WasmDisassemblerTestCustomDescriptorsTest::destroy,
        delete: |p0| unsafe {
            WasmDisassemblerTestCustomDescriptorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmDisassemblerTestCustomDescriptorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestTooManyEndsTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestTooManyEndsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n(module\n  (func $doubleEnd (;0;) (export \"doubleEnd\")\n    nop\n  )\n  ;; Unexpected end byte\n  ;; Unexpected end byte\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 42>(WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_too_many_ends_test_test_info() {
    *WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestTooManyEndsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TooManyEnds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrWasmDisassemblerTestTooManyEndsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestTooManyEndsTest>>(TestFactoryImplVtable::<WasmDisassemblerTestTooManyEndsTest>::new_wasm_disassembler_test_too_many_ends_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 42]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 0x0d, 1, 9, 0x64, 0x6f, 0x75, 0x62, 0x6c,
    0x65, 0x45, 0x6e, 0x64, 0, 0, 0x0a, 7, 1, 5, 0, 1, 0x0b, 0x0b, 0x0b,
]);

impl WasmDisassemblerTestTooManyEndsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestTooManyEndsTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestTooManyEndsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_TOO_MANY_ENDS_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTestTooManyEndsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTestTooManyEndsTestVtable {
        destroy: WasmDisassemblerTestTooManyEndsTest::destroy,
        delete: |p0| unsafe {
            WasmDisassemblerTestTooManyEndsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmDisassemblerTestTooManyEndsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestStringrefTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestStringrefTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (rec\n    (type $type0 (func))\n  )\n  (string \"foo\" (;0;))\n  (func $func0\n    string.const \"foo\" (;0;)\n    drop\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 39>(WASM_DISASSEMBLER_TEST_STRINGREF_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_STRINGREF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_stringref_test_test_info() {
    *WASM_DISASSEMBLER_TEST_STRINGREF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestStringrefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Stringref".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrWasmDisassemblerTestStringrefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestStringrefTest>>(TestFactoryImplVtable::<WasmDisassemblerTestStringrefTest>::new_wasm_disassembler_test_stringref_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_STRINGREF_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 39]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 6, 1, 0x4e, 1, 0x60, 0, 0, 3, 2, 1, 0, 0x0e, 6, 0, 1, 3, 0x66, 0x6f, 0x6f,
    0x0a, 9, 1, 7, 0, 0xfb, 0x82, 1, 0, 0x1a, 0x0b,
]);

impl WasmDisassemblerTestStringrefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_STRINGREF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestStringrefTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestStringrefTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestStringrefTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestStringrefTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestStringrefTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestStringrefTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestStringrefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_STRINGREF_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTestStringrefTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTestStringrefTestVtable {
        destroy: WasmDisassemblerTestStringrefTest::destroy,
        delete: |p0| unsafe {
            WasmDisassemblerTestStringrefTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmDisassemblerTestStringrefTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestSharedEverythingTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestSharedEverythingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // TODO(42204563): Add tests for other shared-everything instructions.
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (type $type0 (array (field (mut i32))))\n  (func $func0 (result i32)\n    i32.const 1\n    i32.const 2\n    array.new $type0\n    i32.const 0\n    i32.const 42\n    array.atomic.rmw.xor acqrel $type0\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 45>(WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_shared_everything_test_test_info() {
    *WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestSharedEverythingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SharedEverything".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                157,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                157,
            ),
            UniquePtrWasmDisassemblerTestSharedEverythingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestSharedEverythingTest>>(TestFactoryImplVtable::<WasmDisassemblerTestSharedEverythingTest>::new_wasm_disassembler_test_shared_everything_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// TODO(42204563): Add tests for other shared-everything instructions.
pub static WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 45]> =
    rt::Const::new([
        0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 0x0a, 2, 0x50, 0, 0x5e, 0x7f, 1, 0x60, 0, 1, 0x7f, 3, 2, 1, 1, 0x0a, 0x13,
        1, 0x11, 0, 0x41, 1, 0x41, 2, 0xfb, 6, 0, 0x41, 0, 0x41, 0x2a, 0xfe, 0x6f, 1, 0, 0x0b,
    ]);

impl WasmDisassemblerTestSharedEverythingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestSharedEverythingTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestSharedEverythingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_SHARED_EVERYTHING_TEST_VTABLE: rt::Const<(
    rt::VTable<WasmDisassemblerTestSharedEverythingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmDisassemblerTestSharedEverythingTestVtable {
        destroy: WasmDisassemblerTestSharedEverythingTest::destroy,
        delete: |p0| unsafe {
            WasmDisassemblerTestSharedEverythingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: WasmDisassemblerTestSharedEverythingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestExnrefTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestExnrefTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (tag $tag0)\n  (func $func0 (param $var0 i32) (result i32)\n    block $label0\n      try_table $label1 (result i32) catch $tag0 $label0\n        i32.const 0\n        br $label1\n      end $label1\n      br 1\n    end $label0\n    i32.const 0\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 52>(WASM_DISASSEMBLER_TEST_EXNREF_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_EXNREF_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_exnref_test_test_info() {
    *WASM_DISASSEMBLER_TEST_EXNREF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestExnrefTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Exnref".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrWasmDisassemblerTestExnrefTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestExnrefTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestExnrefTest>::new_wasm_disassembler_test_exnref_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static WASM_DISASSEMBLER_TEST_EXNREF_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 52]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 9, 2, 0x60, 0, 0, 0x60, 1, 0x7f, 1, 0x7f, 3, 2, 1, 1, 0x0d, 3, 1, 0, 0, 0x0a,
    0x16, 1, 0x14, 0, 2, 0x40, 0x1f, 0x7f, 1, 0, 0, 0, 0x41, 0, 0x0c, 0, 0x0b, 0x0c, 1, 0x0b, 0x41, 0, 0x0b,
]);

impl WasmDisassemblerTestExnrefTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_EXNREF_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestExnrefTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestExnrefTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestExnrefTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestExnrefTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestExnrefTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestExnrefTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestExnrefTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_EXNREF_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestExnrefTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestExnrefTestVtable {
            destroy: WasmDisassemblerTestExnrefTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestExnrefTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestExnrefTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestAtomicsTest {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestAtomicsTest {
    pub unsafe fn test_body(this: *mut Self) {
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
        // builder.addFunction('test', SIG_V_V)
        // .addBody([
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_I32_CONST, 0,
        // Both memory indices and acquire release memory order immediate.
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x62, mem0, AtomicAcqRel, 1,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x62, mem1, AtomicAcqRel + (AtomicAcqRel << 4), 2,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x62, mem1, AtomicAcqRel, 3,
        // Both immediates present but using the default explicitly.
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x62, mem0, AtomicSeqCst, 1,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x62, mem1, AtomicSeqCst + (AtomicSeqCst << 4), 2,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x62, mem1, AtomicSeqCst, 3,
        // Only the memory index immediate present.
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x42, mem0, 1,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x42, mem1, 2,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x42, mem1, 3,
        // Only the memory order immediate present.
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x22, AtomicAcqRel, 1,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x22, AtomicAcqRel + (AtomicAcqRel << 4), 2,
        // ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x22, AtomicAcqRel, 3,
        // ])
        // .exportFunc();
        // builder.instantiate();
        // /
        // clang-format on
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $$myMemory0 (;0;) (export \"$myMemory0\") 1 1 shared)\n  (memory $$myMemory1 (;1;) (export \"$myMemory1\") 1 1 shared)\n  (func $test (;0;) (export \"test\")\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.const 0\n    i32.atomic.load acqrel offset=1\n    i32.atomic.rmw.or $$myMemory1 acqrel offset=2\n    i32.atomic.store $$myMemory1 acqrel offset=3\n    i32.atomic.load offset=1\n    i32.atomic.rmw.or $$myMemory1 offset=2\n    i32.atomic.store $$myMemory1 offset=3\n    i32.atomic.load offset=1\n    i32.atomic.rmw.or $$myMemory1 offset=2\n    i32.atomic.store $$myMemory1 offset=3\n    i32.atomic.load acqrel offset=1\n    i32.atomic.rmw.or acqrel offset=2\n    i32.atomic.store acqrel offset=3\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 159>(WASM_DISASSEMBLER_TEST_ATOMICS_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_ATOMICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_atomics_test_test_info() {
    *WASM_DISASSEMBLER_TEST_ATOMICS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestAtomicsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Atomics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                176,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                176,
            ),
            UniquePtrWasmDisassemblerTestAtomicsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestAtomicsTest>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestAtomicsTest>::new_wasm_disassembler_test_atomics_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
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
/// builder.addFunction('test', SIG_V_V)
/// .addBody([
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_I32_CONST, 0,
/// Both memory indices and acquire release memory order immediate.
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x62, mem0, AtomicAcqRel, 1,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x62, mem1, AtomicAcqRel + (AtomicAcqRel << 4), 2,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x62, mem1, AtomicAcqRel, 3,
/// Both immediates present but using the default explicitly.
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x62, mem0, AtomicSeqCst, 1,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x62, mem1, AtomicSeqCst + (AtomicSeqCst << 4), 2,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x62, mem1, AtomicSeqCst, 3,
/// Only the memory index immediate present.
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x42, mem0, 1,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x42, mem1, 2,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x42, mem1, 3,
/// Only the memory order immediate present.
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_LOAD, 0x22, AtomicAcqRel, 1,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_OR, 0x22, AtomicAcqRel + (AtomicAcqRel << 4), 2,
/// ATOMIC_PREFIX, EXPR_I32_ATOMIC_STORE, 0x22, AtomicAcqRel, 3,
/// ])
/// .exportFunc();
/// builder.instantiate();
/// /
/// clang-format on
pub static WASM_DISASSEMBLER_TEST_ATOMICS_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 159]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 5, 7, 2, 3, 1, 1, 3, 1, 1, 7, 0x22, 3, 0x0a,
    0x24, 0x6d, 0x79, 0x4d, 0x65, 0x6d, 0x6f, 0x72, 0x79, 0x30, 2, 0, 0x0a, 0x24, 0x6d, 0x79, 0x4d, 0x65, 0x6d, 0x6f,
    0x72, 0x79, 0x31, 2, 1, 4, 0x74, 0x65, 0x73, 0x74, 0, 0, 0x0a, 0x5e, 1, 0x5c, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41,
    0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0x41, 0, 0xfe, 0x10, 0x52, 0, 1, 1, 0xfe, 0x33,
    0x52, 1, 0x11, 2, 0xfe, 0x17, 0x52, 1, 1, 3, 0xfe, 0x10, 0x52, 0, 0, 1, 0xfe, 0x33, 0x52, 1, 0, 2, 0xfe, 0x17,
    0x52, 1, 0, 3, 0xfe, 0x10, 0x42, 0, 1, 0xfe, 0x33, 0x42, 1, 2, 0xfe, 0x17, 0x42, 1, 3, 0xfe, 0x10, 0x12, 1, 1,
    0xfe, 0x33, 0x12, 0x11, 2, 0xfe, 0x17, 0x12, 1, 3, 0x0b,
]);

impl WasmDisassemblerTestAtomicsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_ATOMICS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestAtomicsTestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestAtomicsTest),
    pub delete: unsafe fn(*mut WasmDisassemblerTestAtomicsTest),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestAtomicsTest),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestAtomicsTest),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestAtomicsTest),
    pub setup: unsafe fn(*mut WasmDisassemblerTestAtomicsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_ATOMICS_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestAtomicsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestAtomicsTestVtable {
            destroy: WasmDisassemblerTestAtomicsTest::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestAtomicsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestAtomicsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestFp16Test {
    pub base: WasmDisassemblerTest,
}

impl WasmDisassemblerTestFp16Test {
    pub unsafe fn test_body(this: *mut Self) {
        // This test case was created using:
        // clang-format off
        // d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
        // let builder = new WasmModuleBuilder();
        // builder.addMemory(1, 1);
        // builder.addFunction(undefined, kSig_f_v)
        // .addBody([
        // EXPR_I32_CONST, 0,
        // NUMERIC_PREFIX, ...kExprF32LoadF16, 1, 0,
        // EXPR_I32_CONST, 0,
        // NUMERIC_PREFIX, ...kExprF32LoadF16, 1, 4,
        // EXPR_F32_ADD,
        // EXPR_I32_CONST, 0,
        // NUMERIC_PREFIX, ...kExprF32LoadF16, 0, 0,
        // EXPR_F32_ADD,
        // ]);
        // builder.addFunction(undefined, kSig_v_f)
        // .addBody([
        // EXPR_I32_CONST, 0,
        // EXPR_LOCAL_GET, 0,
        // NUMERIC_PREFIX, ...kExprF32StoreF16, 1, 0,
        // EXPR_I32_CONST, 0,
        // EXPR_LOCAL_GET, 0,
        // NUMERIC_PREFIX, ...kExprF32StoreF16, 1, 4,
        // EXPR_I32_CONST, 0,
        // EXPR_LOCAL_GET, 0,
        // NUMERIC_PREFIX, ...kExprF32StoreF16, 0, 0,
        // ]);
        // /
        // clang-format on
        rt::object!(basic_string<i8>, expected = <basic_string<i8>>::construct());
        <basic_string<i8>>::assign_str_2(expected, c";; This is a polyglot C++/WAT file.\n;; Comment lines are ignored and not expected in the disassembler output.\n(module\n  (memory $memory0 1 1)\n  (func $func0 (result f32)\n    i32.const 0\n    f32.load_f16\n    i32.const 0\n    f32.load_f16 offset=4\n    f32.add\n    i32.const 0\n    f32.load_f16 align=1\n    f32.add\n  )\n  (func $func1 (param $var0 f32)\n    i32.const 0\n    local.get $var0\n    f32.store_f16\n    i32.const 0\n    local.get $var0\n    f32.store_f16 offset=4\n    i32.const 0\n    local.get $var0\n    f32.store_f16 align=1\n  )\n)\n;;".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            check_disassembler_output(
                array_vector_const::<u8, 83>(WASM_DISASSEMBLER_TEST_FP16_TEST_TEST_BODY_MODULE_BYTES.p()),
                {
                    <basic_string<i8>>::construct_copy(t.p(), expected);
                    t.live()
                },
            );
        }
    }
}

pub static WASM_DISASSEMBLER_TEST_FP16_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_wasm_disassembler_test_fp16_test_test_info() {
    *WASM_DISASSEMBLER_TEST_FP16_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrWasmDisassemblerTestFp16Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"WasmDisassemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Fp16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_wasm_disassembler_test(),
            SuiteApiResolver::<WasmDisassemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                231,
            ),
            SuiteApiResolver::<WasmDisassemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/wasm/wasm-disassembler-unittest.cc".as_ptr(),
                231,
            ),
            UniquePtrWasmDisassemblerTestFp16Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<WasmDisassemblerTestFp16Test>>(
                    TestFactoryImplVtable::<WasmDisassemblerTestFp16Test>::new_wasm_disassembler_test_fp16_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// This test case was created using:
/// clang-format off
/// d8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');
/// let builder = new WasmModuleBuilder();
/// builder.addMemory(1, 1);
/// builder.addFunction(undefined, kSig_f_v)
/// .addBody([
/// EXPR_I32_CONST, 0,
/// NUMERIC_PREFIX, ...kExprF32LoadF16, 1, 0,
/// EXPR_I32_CONST, 0,
/// NUMERIC_PREFIX, ...kExprF32LoadF16, 1, 4,
/// EXPR_F32_ADD,
/// EXPR_I32_CONST, 0,
/// NUMERIC_PREFIX, ...kExprF32LoadF16, 0, 0,
/// EXPR_F32_ADD,
/// ]);
/// builder.addFunction(undefined, kSig_v_f)
/// .addBody([
/// EXPR_I32_CONST, 0,
/// EXPR_LOCAL_GET, 0,
/// NUMERIC_PREFIX, ...kExprF32StoreF16, 1, 0,
/// EXPR_I32_CONST, 0,
/// EXPR_LOCAL_GET, 0,
/// NUMERIC_PREFIX, ...kExprF32StoreF16, 1, 4,
/// EXPR_I32_CONST, 0,
/// EXPR_LOCAL_GET, 0,
/// NUMERIC_PREFIX, ...kExprF32StoreF16, 0, 0,
/// ]);
/// /
/// clang-format on
pub static WASM_DISASSEMBLER_TEST_FP16_TEST_TEST_BODY_MODULE_BYTES: rt::Const<[u8; 83]> = rt::Const::new([
    0, 0x61, 0x73, 0x6d, 1, 0, 0, 0, 1, 9, 2, 0x60, 0, 1, 0x7d, 0x60, 1, 0x7d, 0, 3, 3, 2, 0, 1, 5, 4, 1, 1, 1, 1,
    0x0a, 0x33, 2, 0x16, 0, 0x41, 0, 0xfc, 0x30, 1, 0, 0x41, 0, 0xfc, 0x30, 1, 4, 0x92, 0x41, 0, 0xfc, 0x30, 0, 0,
    0x92, 0x0b, 0x1a, 0, 0x41, 0, 0x20, 0, 0xfc, 0x31, 1, 0, 0x41, 0, 0x20, 0, 0xfc, 0x31, 1, 4, 0x41, 0, 0x20, 0,
    0xfc, 0x31, 0, 0, 0x0b,
]);

impl WasmDisassemblerTestFp16Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WasmDisassemblerTest::construct(this as *mut WasmDisassemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const WASM_DISASSEMBLER_TEST_FP16_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WasmDisassemblerTest::destroy(this as *mut WasmDisassemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmDisassemblerTestFp16TestVtable {
    pub destroy: unsafe fn(*mut WasmDisassemblerTestFp16Test),
    pub delete: unsafe fn(*mut WasmDisassemblerTestFp16Test),
    pub set_up: unsafe fn(*mut WasmDisassemblerTestFp16Test),
    pub tear_down: unsafe fn(*mut WasmDisassemblerTestFp16Test),
    pub test_body: unsafe fn(*mut WasmDisassemblerTestFp16Test),
    pub setup: unsafe fn(*mut WasmDisassemblerTestFp16Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WASM_DISASSEMBLER_TEST_FP16_TEST_VTABLE: rt::Const<(rt::VTable<WasmDisassemblerTestFp16TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WasmDisassemblerTestFp16TestVtable {
            destroy: WasmDisassemblerTestFp16Test::destroy,
            delete: |p0| unsafe {
                WasmDisassemblerTestFp16Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: WasmDisassemblerTestFp16Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
