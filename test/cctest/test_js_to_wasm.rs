// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-js-to-wasm.cc

use crate::experimental::redline::core_::tunable;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{BigInt, String, null};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::array::{
    ArrayValue1, ArrayValue10, ArrayValue2, ArrayValue4, ArrayValue6, to_array, to_array_2, to_array_4, to_array_6,
};
use crate::lib::functional::{__policy_storage, function, function_67};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, print_i8, setfill, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::span::span;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{CharTraitsI8, add_move, add_move_move, add_move_str, add_str, add_str_move, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorValueTypeAllocator, VectorWasmType};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{CmpEqImpl, check, check_eq, cmp_eq_impl_13, cmp_eq_impl_local, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins_array_gen::Call;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver, NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::copies::base::logging::{cmp_eq_impl_ir_opcode_value, cmp_eq_impl_isize_isize};
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, ValueType, ValueTypeBase, WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_constants::{EXTERNAL_FUNCTION, VOID_CODE};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ARRAY_NEW_DEFAULT, EXPR_BLOCK, EXPR_BR_IF, EXPR_CALL_FUNCTION, EXPR_DROP, EXPR_END, EXPR_EXTERN_CONVERT_ANY,
    EXPR_F32_MUL, EXPR_F32_S_CONVERT_I32, EXPR_F64_ADD, EXPR_F64_CONVERT_F32, EXPR_F64_MUL, EXPR_F64_S_CONVERT_I32,
    EXPR_F64_S_CONVERT_I64, EXPR_F64_U_CONVERT_I32, EXPR_F64_U_CONVERT_I64, EXPR_I32_ADD, EXPR_I32_CONST,
    EXPR_I32_CONVERT_I64, EXPR_I32_MUL, EXPR_I32_NE, EXPR_I32_S_CONVERT_F32, EXPR_I32_S_CONVERT_F64, EXPR_I64_ADD,
    EXPR_I64_MUL, EXPR_I64_S_CONVERT_I32, EXPR_LOCAL_GET, EXPR_LOCAL_TEE, EXPR_NOP, EXPR_UNREACHABLE, GC_PREFIX,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run_str, v8_bigint, v8_int, v8_num, v8_str};
use crate::test_::cctest::copies::lib::array;
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_mutrtcvoid;
use crate::test_::cctest::test_api::{
    ConvertJSValueBigInt, ConvertJSValueF32, ConvertJSValueF64, ConvertJSValueI32, ConvertJSValueMutrtcvoid, Get,
};
use crate::test_::common::copies::src::base::logging::cmp_eq_impl_f32;
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, to_byte_module_type_index};
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::offset_of;

pub const DEOPT_LOOP_COUNT: i32 = 1000;

/// Validates the type of the result returned by a test function.
pub unsafe fn check_type(result: Local<Value>) -> bool { Value::is_number(Local::<Value>::arrow(&raw const result)) }

pub trait CheckType<T>: Sized {
    unsafe fn check_type(result: Local<Value>) -> bool;
}

impl CheckType<f64> for Local<Value> {
    #[inline(always)]
    unsafe fn check_type(result: Self) -> bool { check_type(result) }
}

impl CheckType<f32> for Local<Value> {
    #[inline(always)]
    unsafe fn check_type(result: Self) -> bool { check_type(result) }
}

pub unsafe fn check_type_void(result: Local<Value>) -> bool {
    Value::is_undefined(Local::<Value>::arrow(&raw const result))
}

pub unsafe fn check_type_i32(result: Local<Value>) -> bool { Value::is_int32(Local::<Value>::arrow(&raw const result)) }

impl CheckType<i32> for Local<Value> {
    #[inline(always)]
    unsafe fn check_type(result: Self) -> bool { check_type_i32(result) }
}

pub unsafe fn check_type_isize(result: Local<Value>) -> bool {
    Value::is_bigint(Local::<Value>::arrow(&raw const result))
}

pub unsafe fn check_type_bigint(result: Local<Value>) -> bool {
    Value::is_bigint(Local::<Value>::arrow(&raw const result))
}

pub unsafe fn check_type_string(result: Local<Value>) -> bool {
    Value::is_string(Local::<Value>::arrow(&raw const result))
}

pub unsafe fn check_type_mutrtcvoid(result: Local<Value>) -> bool {
    Value::is_null(Local::<Value>::arrow(&raw const result))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportedFunction {
    pub name: basic_string<i8>,
    pub signature: *const Signature<ValueType>,
    pub locals: VectorValueTypeAllocator,
    pub code: VectorWasmType,
}

impl ExportedFunction {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorWasmType::destroy(&raw mut (*this).code);
        VectorValueTypeAllocator::destroy(&raw mut (*this).locals);
        <basic_string<i8>>::destroy(&raw mut (*this).name);
    }
}

impl rt::Destroy for ExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExportedFunction) { ExportedFunction::destroy(this) }
}

pub static K_NOP: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_nop() {
    <basic_string<i8>>::construct_with_s(&raw mut (*K_NOP.p()).name, c"nop".as_ptr(), rt::zeroed!(allocator<i8>));
    (*K_NOP.p()).signature = TestSignatures::v_v();
    (*K_NOP.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_NOP.p()).code,
        initializer_list::<u8> { __begin: &[EXPR_NOP as u8] as *const [u8; 1] as *const u8, __size: 1 },
    );
    rt::at_exit!(K_NOP.p());
}

pub static K_UNREACHABLE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_unreachable() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_UNREACHABLE.p()).name,
        c"unreachable".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_UNREACHABLE.p()).signature = TestSignatures::v_v();
    (*K_UNREACHABLE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_UNREACHABLE.p()).code,
        initializer_list::<u8> { __begin: &[EXPR_UNREACHABLE as u8] as *const [u8; 1] as *const u8, __size: 1 },
    );
    rt::at_exit!(K_UNREACHABLE.p());
}

pub static K_I32_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i32_square() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_I32_SQUARE.p()).name,
        c"i32_square".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_I32_SQUARE.p()).signature = TestSignatures::i_i();
    (*K_I32_SQUARE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_I32_SQUARE.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_I32_MUL as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_I32_SQUARE.p());
}

pub static K_I64_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_square() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_I64_SQUARE.p()).name,
        c"i64_square".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_I64_SQUARE.p()).signature = TestSignatures::l_l();
    (*K_I64_SQUARE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_I64_SQUARE.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_I64_MUL as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_I64_SQUARE.p());
}

pub static K_EXTERNREF_NULL_ID: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_externref_null_id() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_EXTERNREF_NULL_ID.p()).name,
        c"externref_null_id".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_EXTERNREF_NULL_ID.p()).signature = TestSignatures::a_a();
    (*K_EXTERNREF_NULL_ID.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_EXTERNREF_NULL_ID.p()).code,
        initializer_list::<u8> { __begin: &[EXPR_LOCAL_GET as u8, 0] as *const [u8; 2] as *const u8, __size: 2 },
    );
    rt::at_exit!(K_EXTERNREF_NULL_ID.p());
}

pub static K_F32_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f32_square() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_F32_SQUARE.p()).name,
        c"f32_square".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_F32_SQUARE.p()).signature = TestSignatures::f_f();
    (*K_F32_SQUARE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_F32_SQUARE.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_F32_MUL as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_F32_SQUARE.p());
}

pub static K_F64_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f64_square() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_F64_SQUARE.p()).name,
        c"f64_square".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_F64_SQUARE.p()).signature = TestSignatures::d_d();
    (*K_F64_SQUARE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_F64_SQUARE.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_F64_MUL as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_F64_SQUARE.p());
}

pub static K_VOID_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_void_square() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_VOID_SQUARE.p()).name,
        c"void_square".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_VOID_SQUARE.p()).signature = TestSignatures::v_i();
    (*K_VOID_SQUARE.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_VOID_SQUARE.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 0, EXPR_I32_MUL as u8, EXPR_DROP as u8]
                as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    rt::at_exit!(K_VOID_SQUARE.p());
}

pub static K_ADD: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_add() {
    <basic_string<i8>>::construct_with_s(&raw mut (*K_ADD.p()).name, c"add".as_ptr(), rt::zeroed!(allocator<i8>));
    (*K_ADD.p()).signature = TestSignatures::i_ii();
    (*K_ADD.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_ADD.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I32_ADD as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_ADD.p());
}

pub static K_I64_ADD: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_add() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_I64_ADD.p()).name,
        c"i64_add".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_I64_ADD.p()).signature = TestSignatures::l_ll();
    (*K_I64_ADD.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_I64_ADD.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, EXPR_LOCAL_GET as u8, 1, EXPR_I64_ADD as u8] as *const [u8; 5]
                as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_I64_ADD.p());
}

pub static K_SUM3: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum3() {
    <basic_string<i8>>::construct_with_s(&raw mut (*K_SUM3.p()).name, c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
    (*K_SUM3.p()).signature = TestSignatures::i_iii();
    (*K_SUM3.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_SUM3.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_LOCAL_GET as u8,
                2,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
            ] as *const [u8; 8] as *const u8,
            __size: 8,
        },
    );
    rt::at_exit!(K_SUM3.p());
}

pub static K_NO_ARGS: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_no_args() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_NO_ARGS.p()).name,
        c"no_args".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_NO_ARGS.p()).signature = TestSignatures::i_v();
    (*K_NO_ARGS.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_NO_ARGS.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_I32_CONST as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 6] as *const u8,
            __size: 6,
        },
    );
    rt::at_exit!(K_NO_ARGS.p());
}

pub static K_LOAD_I32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i32() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_LOAD_I32.p()).name,
        c"load_i32".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_LOAD_I32.p()).signature = TestSignatures::i_i();
    (*K_LOAD_I32.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_LOAD_I32.p()).code,
        initializer_list::<u8> {
            __begin: &[EXPR_LOCAL_GET as u8, 0, load_store_opcode_of(MachineType::Int32(), false) as u8, 0, 0]
                as *const [u8; 5] as *const u8,
            __size: 5,
        },
    );
    rt::at_exit!(K_LOAD_I32.p());
}

pub static K_LOAD_I64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i64() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_LOAD_I64.p()).name,
        c"load_i64".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_LOAD_I64.p()).signature = TestSignatures::l_l();
    (*K_LOAD_I64.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_LOAD_I64.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_CONVERT_I64 as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_I64_S_CONVERT_I32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    rt::at_exit!(K_LOAD_I64.p());
}

pub static K_LOAD_F32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f32() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_LOAD_F32.p()).name,
        c"load_f32".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_LOAD_F32.p()).signature = TestSignatures::f_f();
    (*K_LOAD_F32.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_LOAD_F32.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_S_CONVERT_F32 as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_F32_S_CONVERT_I32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    rt::at_exit!(K_LOAD_F32.p());
}

pub static K_LOAD_F64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f64() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_LOAD_F64.p()).name,
        c"load_f64".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_LOAD_F64.p()).signature = TestSignatures::d_d();
    (*K_LOAD_F64.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_LOAD_F64.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_I32_S_CONVERT_F64 as u8,
                load_store_opcode_of(MachineType::Int32(), false) as u8,
                0,
                0,
                EXPR_F64_S_CONVERT_I32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    rt::at_exit!(K_LOAD_F64.p());
}

pub static K_STORE_I32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_store_i32() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_STORE_I32.p()).name,
        c"store_i32".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_STORE_I32.p()).signature = TestSignatures::v_ii();
    (*K_STORE_I32.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_STORE_I32.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_LOCAL_GET as u8,
                1,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
            ] as *const [u8; 7] as *const u8,
            __size: 7,
        },
    );
    rt::at_exit!(K_STORE_I32.p());
}

/// int32_t test(int32_t v0, int32_t v1, int32_t v2, int32_t v3, int32_t v4,
///              int32_t v5, int32_t v6, int32_t v7, int32_t v8, int32_t v9) {
///   return v0 + v1 + v2 + v3 + v4 + v5 + v6 + v7 + v8 + v9;
/// }
pub static INT_TYPES11: rt::Const<[ValueType; 11]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
]);

pub static I_IIIIIIIIII: rt::Global<Signature<ValueType>> = rt::Global::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 10,
    reps: INT_TYPES11.p() as *const ValueType,
});

pub static K_SUM10: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum10() {
    <basic_string<i8>>::construct_with_s(&raw mut (*K_SUM10.p()).name, c"sum10".as_ptr(), rt::zeroed!(allocator<i8>));
    (*K_SUM10.p()).signature = I_IIIIIIIIII.p();
    (*K_SUM10.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_SUM10.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                0u8,
                EXPR_LOCAL_GET as u8,
                1u8,
                EXPR_LOCAL_GET as u8,
                2u8,
                EXPR_LOCAL_GET as u8,
                3u8,
                EXPR_LOCAL_GET as u8,
                4u8,
                EXPR_LOCAL_GET as u8,
                5u8,
                EXPR_LOCAL_GET as u8,
                6u8,
                EXPR_LOCAL_GET as u8,
                7u8,
                EXPR_LOCAL_GET as u8,
                8u8,
                EXPR_LOCAL_GET as u8,
                9u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
                EXPR_I32_ADD as u8,
            ] as *const [u8; 29] as *const u8,
            __size: 29,
        },
    );
    rt::at_exit!(K_SUM10.p());
}

/// double test(int32_t i32, int64_t i64, float f32, double f64) {
///   return i32 + i64 + f32 + f64;
/// }
pub static MIXED_TYPES5: rt::Const<[ValueType; 5]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
    ValueType { base: ValueTypeBase { bit_field: 11808 } },
    ValueType { base: ValueTypeBase { bit_field: 12320 } },
    ValueType { base: ValueTypeBase { bit_field: 12832 } },
    ValueType { base: ValueTypeBase { bit_field: 13344 } },
]);

pub static D_ILFD: rt::Global<Signature<ValueType>> = rt::Global::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 4,
    reps: MIXED_TYPES5.p() as *const ValueType,
});

pub static K_SUM_MIXED: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum_mixed() {
    <basic_string<i8>>::construct_with_s(
        &raw mut (*K_SUM_MIXED.p()).name,
        c"sum_mixed".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*K_SUM_MIXED.p()).signature = D_ILFD.p();
    (*K_SUM_MIXED.p()).locals = VectorValueTypeAllocator::new();
    VectorWasmType::construct_from_initializer_list_initializer_list_2(
        &raw mut (*K_SUM_MIXED.p()).code,
        initializer_list::<u8> {
            __begin: &[
                EXPR_LOCAL_GET as u8,
                2,
                EXPR_F64_CONVERT_F32 as u8,
                EXPR_LOCAL_GET as u8,
                3,
                EXPR_F64_ADD as u8,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_F64_U_CONVERT_I32 as u8,
                EXPR_F64_ADD as u8,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_F64_U_CONVERT_I64 as u8,
                EXPR_F64_ADD as u8,
            ] as *const [u8; 14] as *const u8,
            __size: 14,
        },
    );
    rt::at_exit!(K_SUM_MIXED.p());
}

/// float f32_square_deopt(float f32) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///      callback(f32);
///   }
///   return f32 * f32;
/// }
pub static K_F32_SQUARE_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f32_square_deopt() {
    {
        let mut t = rt::room!([ValueType; 1]);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*K_F32_SQUARE_DEOPT.p()).name,
            c"f32_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*K_F32_SQUARE_DEOPT.p()).signature = TestSignatures::f_f();
        t = [WASM_I32.to_value_type()];
        VectorValueTypeAllocator::construct_from_initializer_list(
            &raw mut (*K_F32_SQUARE_DEOPT.p()).locals,
            initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
        );
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            &raw mut (*K_F32_SQUARE_DEOPT.p()).code,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1024i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1024i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1024i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1024i32 >> 28) & ((1 << 7) - 1)) as u8,
                    load_store_opcode_of(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_LOCAL_TEE as u8,
                    1u8,
                    load_store_opcode_of(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    EXPR_BLOCK as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_NE as u8,
                    EXPR_BR_IF as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F64_CONVERT_F32 as u8,
                    EXPR_CALL_FUNCTION as u8,
                    0u8,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F32_MUL as u8,
                ] as *const [u8; 47] as *const u8,
                __size: 47,
            },
        );
    }
    rt::at_exit!(K_F32_SQUARE_DEOPT.p());
}

/// double f64_square_deopt(double f64) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///      callback(f64);
///   }
///   return f64 * f64;
/// }
pub static K_F64_SQUARE_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f64_square_deopt() {
    {
        let mut t = rt::room!([ValueType; 1]);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*K_F64_SQUARE_DEOPT.p()).name,
            c"f64_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*K_F64_SQUARE_DEOPT.p()).signature = TestSignatures::d_d();
        t = [WASM_I32.to_value_type()];
        VectorValueTypeAllocator::construct_from_initializer_list(
            &raw mut (*K_F64_SQUARE_DEOPT.p()).locals,
            initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
        );
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            &raw mut (*K_F64_SQUARE_DEOPT.p()).code,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1028i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1028i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1028i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1028i32 >> 28) & ((1 << 7) - 1)) as u8,
                    load_store_opcode_of(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_LOCAL_TEE as u8,
                    1u8,
                    load_store_opcode_of(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    EXPR_BLOCK as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_NE as u8,
                    EXPR_BR_IF as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_CALL_FUNCTION as u8,
                    0u8,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F64_MUL as u8,
                ] as *const [u8; 46] as *const u8,
                __size: 46,
            },
        );
    }
    rt::at_exit!(K_F64_SQUARE_DEOPT.p());
}

/// int32_t i32_square_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///      callback(i32);
///   }
///   return i32 * i32;
/// }
pub static K_I32_SQUARE_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i32_square_deopt() {
    {
        let mut t = rt::room!([ValueType; 1]);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*K_I32_SQUARE_DEOPT.p()).name,
            c"i32_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*K_I32_SQUARE_DEOPT.p()).signature = TestSignatures::i_i();
        t = [WASM_I32.to_value_type()];
        VectorValueTypeAllocator::construct_from_initializer_list(
            &raw mut (*K_I32_SQUARE_DEOPT.p()).locals,
            initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
        );
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            &raw mut (*K_I32_SQUARE_DEOPT.p()).code,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                    load_store_opcode_of(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_LOCAL_TEE as u8,
                    1u8,
                    load_store_opcode_of(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    EXPR_BLOCK as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_NE as u8,
                    EXPR_BR_IF as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F64_S_CONVERT_I32 as u8,
                    EXPR_CALL_FUNCTION as u8,
                    0u8,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_I32_MUL as u8,
                ] as *const [u8; 47] as *const u8,
                __size: 47,
            },
        );
    }
    rt::at_exit!(K_I32_SQUARE_DEOPT.p());
}

/// int64_t i64_square_deopt(int64_t i64) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///      callback(i64);
///   }
///   return i64 * i64;
/// }
pub static K_I64_SQUARE_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_square_deopt() {
    {
        let mut t = rt::room!([ValueType; 1]);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*K_I64_SQUARE_DEOPT.p()).name,
            c"i64_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*K_I64_SQUARE_DEOPT.p()).signature = TestSignatures::l_l();
        t = [WASM_I32.to_value_type()];
        VectorValueTypeAllocator::construct_from_initializer_list(
            &raw mut (*K_I64_SQUARE_DEOPT.p()).locals,
            initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
        );
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            &raw mut (*K_I64_SQUARE_DEOPT.p()).code,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1036i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1036i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1036i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1036i32 >> 28) & ((1 << 7) - 1)) as u8,
                    load_store_opcode_of(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_LOCAL_TEE as u8,
                    1u8,
                    load_store_opcode_of(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    EXPR_BLOCK as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_NE as u8,
                    EXPR_BR_IF as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F64_S_CONVERT_I64 as u8,
                    EXPR_CALL_FUNCTION as u8,
                    0u8,
                    EXPR_END as u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_I64_MUL as u8,
                ] as *const [u8; 47] as *const u8,
                __size: 47,
            },
        );
    }
    rt::at_exit!(K_I64_SQUARE_DEOPT.p());
}

/// void void_square_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///     callback(i32);
///   }
/// }
pub static K_VOID_SQUARE_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_void_square_deopt() {
    {
        let mut t = rt::room!([ValueType; 1]);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*K_VOID_SQUARE_DEOPT.p()).name,
            c"void_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*K_VOID_SQUARE_DEOPT.p()).signature = TestSignatures::v_i();
        t = [WASM_I32.to_value_type()];
        VectorValueTypeAllocator::construct_from_initializer_list(
            &raw mut (*K_VOID_SQUARE_DEOPT.p()).locals,
            initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
        );
        VectorWasmType::construct_from_initializer_list_initializer_list_2(
            &raw mut (*K_VOID_SQUARE_DEOPT.p()).code,
            initializer_list::<u8> {
                __begin: &[
                    EXPR_I32_CONST as u8,
                    (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1040i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1040i32 >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_CONST as u8,
                    (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1040i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1040i32 >> 28) & ((1 << 7) - 1)) as u8,
                    load_store_opcode_of(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    EXPR_I32_CONST as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    EXPR_I32_ADD as u8,
                    EXPR_LOCAL_TEE as u8,
                    1u8,
                    load_store_opcode_of(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    EXPR_BLOCK as u8,
                    VOID_CODE,
                    EXPR_LOCAL_GET as u8,
                    1u8,
                    EXPR_I32_CONST as u8,
                    ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                    EXPR_I32_NE as u8,
                    EXPR_BR_IF as u8,
                    0u8,
                    EXPR_LOCAL_GET as u8,
                    0u8,
                    EXPR_F64_S_CONVERT_I32 as u8,
                    EXPR_CALL_FUNCTION as u8,
                    0u8,
                    EXPR_END as u8,
                ] as *const [u8; 42] as *const u8,
                __size: 42,
            },
        );
    }
    rt::at_exit!(K_VOID_SQUARE_DEOPT.p());
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestMode {
    JSToWasmInliningDisabled,
    JSToWasmInliningEnabled,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTester {
    pub allocator: AccountingAllocator,
    pub zone: Zone,
    pub builder: *mut WasmModuleBuilder,
    pub test_mode: TestMode,
    pub old_budget: i32,
}

impl FastJSWasmCallTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        AccountingAllocator::construct(&raw mut (*this).allocator);
        Zone::construct(&raw mut (*this).zone, &raw mut (*this).allocator, c"FastJSWasmCallTester".as_ptr());
        (*this).builder = Zone::make_zone::<WasmModuleBuilder>(&raw mut (*this).zone, &raw mut (*this).zone);
        (*this).test_mode = TestMode::JSToWasmInliningEnabled;
        (*this).old_budget = (*V8_FLAGS.p()).invocation_count_for_turbofan.to_i32();
        WasmModuleBuilder::add_memory((*this).builder, 16);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inline_js_wasm_calls, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_background_compile, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_osr, false); // Seems to mess with %ObserveNode.
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).invocation_count_for_turbofan, 20);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).maglev, false);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).invocation_count_for_turbofan, (*this).old_budget);
        Zone::destroy(&raw mut (*this).zone);
        AccountingAllocator::destroy(&raw mut (*this).allocator);
    }

    #[inline]
    pub unsafe fn declare_callback(
        this: *mut Self,
        name: *const i8,
        signature: *mut Signature<ValueType>,
        module: *const i8,
    ) {
        WasmModuleBuilder::add_import_function_sig(
            (*this).builder,
            basic_string_view::<i8, CharTraitsI8>::from_s(name),
            signature,
            basic_string_view::<i8, CharTraitsI8>::from_s(module),
            false,
            ImportEncoding::Regular,
        );
    }

    #[inline]
    pub unsafe fn add_exported_function(this: *mut Self, exported_func: *const ExportedFunction) {
        let func = WasmModuleBuilder::add_function((*this).builder, (*exported_func).signature);
        for wasm_type in rt::each(
            VectorValueTypeAllocator::begin_const(&raw const (*exported_func).locals).__i,
            VectorValueTypeAllocator::end_const(&raw const (*exported_func).locals).__i,
        ) {
            WasmFunctionBuilder::add_local(func, *wasm_type);
        }
        WasmFunctionBuilder::emit_code_str(
            func,
            VectorWasmType::data_const(&raw const (*exported_func).code),
            VectorWasmType::size(&raw const (*exported_func).code) as u32,
        );
        WasmFunctionBuilder::emit(func, EXPR_END);
        WasmModuleBuilder::add_export_import_export_kind_code(
            (*this).builder,
            <basic_string<i8>>::to_string_view(&raw const (*exported_func).name),
            EXTERNAL_FUNCTION,
            WasmFunctionBuilder::func_index(func),
        );
    }

    /// Executes a test function that returns a value of type T.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result<T: Copy, U: Copy>(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        expected_result: *const T,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) where
        Local<Value>: CheckType<T>,
        U: Get<T>,
        T: CmpEqImpl<T>,
    {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value = Self::do_call_and_check_wasm_function(
            this,
            env,
            exported_function_name,
            args,
            test_lazy_deopt,
            test_ref_deopt,
        );
        check!(<Local<Value> as CheckType<T>>::check_type(result_value), c"CheckType<T>(result_value)");
        let result = Maybe::<T>::to_checked(&<U as Get<T>>::get(result_value, LocalContext::local(env)));
        let _cmp = <T as CmpEqImpl<T>>::cmp_eq_impl(result, *expected_result);
        rt::check!(_cmp, v8_fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_mutrtcvoid(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        expected_result: *const *mut rt::c_void,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value = Self::do_call_and_check_wasm_function(
            this,
            env,
            exported_function_name,
            args,
            test_lazy_deopt,
            test_ref_deopt,
        );
        check!(check_type_mutrtcvoid(result_value), c"CheckType<T>(result_value)");
        Maybe::<*mut rt::c_void>::to_checked_mutrtcvoid(&ConvertJSValueMutrtcvoid::get(
            result_value,
            LocalContext::local(env),
        ));
        let _cmp = cmp_eq_impl_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), std::ptr::null_mut::<rt::c_void>());
        rt::check!(_cmp, v8_fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_string(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        expected_result: *const Local<String>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value = Self::do_call_and_check_wasm_function(
            this,
            env,
            exported_function_name,
            args,
            test_lazy_deopt,
            test_ref_deopt,
        );
        check!(check_type_string(result_value), c"CheckType<T>(result_value)");
        let _cmp = cmp_eq_impl_local::<Value, String>(&raw const result_value, expected_result);
        rt::check!(_cmp, v8_fatal, c"result_value == expected_result");
    }

    /// Executes a test function that returns an externref.
    #[inline]
    pub unsafe fn call_and_check_wasm_gc_function(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value =
            Self::do_call_and_check_wasm_function(this, env, exported_function_name, args, test_lazy_deopt, true);
        check!(Value::is_object(Local::<Value>::arrow(&raw const result_value)), c"result_value->IsObject()");
    }

    /// Executes a test function that returns NaN.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_nan(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value =
            Self::do_call_and_check_wasm_function(this, env, exported_function_name, args, test_lazy_deopt, false);
        check!(check_type(result_value), c"CheckType<double>(result_value)");
        let result = Maybe::<f64>::to_checked(&ConvertJSValueF64::get(result_value, LocalContext::local(env)));
        check!(isnan_f64(result), c"std::isnan(result)");
    }

    /// Executes a test function that returns a BigInt.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_bigint(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        expected_result: Local<BigInt>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value =
            Self::do_call_and_check_wasm_function(this, env, exported_function_name, args, test_lazy_deopt, false);
        check!(check_type_bigint(result_value), c"CheckType<v8::Local<v8::BigInt>>(result_value)");
        let result =
            Maybe::<Local<BigInt>>::to_checked(&ConvertJSValueBigInt::get(result_value, LocalContext::local(env)));
        let _cmp = cmp_eq_impl_isize_isize(
            BigInt::int64_value(Local::<BigInt>::arrow(&raw const result), std::ptr::null_mut::<bool>()),
            BigInt::int64_value(Local::<BigInt>::arrow(&raw const expected_result), std::ptr::null_mut::<bool>()),
        );
        rt::check!(_cmp, v8_fatal, c"result->Int64Value() == expected_result->Int64Value()");
    }

    /// Executes a test function that returns void.
    #[inline]
    pub unsafe fn call_and_check_wasm_function(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let result_value =
            Self::do_call_and_check_wasm_function(this, env, exported_function_name, args, test_lazy_deopt, false);
        // NaN
        rt::check!(
            if test_lazy_deopt {
                Value::is_number(Local::<Value>::arrow(&raw const result_value))
            } else {
                Value::is_undefined(Local::<Value>::arrow(&raw const result_value))
            },
            v8_fatal,
            c"test_lazy_deopt ? result_value->IsNumber() : result_value->IsUndefined()"
        );
    }

    /// Executes a test function that triggers eager deoptimization.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_with_eager_deopt(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: *const basic_string<i8>,
        expected_result: *const f32,
        deopt_arg: *const basic_string<i8>,
    ) -> f32 {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        let isolate = CcTest::isolate();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move(
                t_8.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(t_6.p(), {
                                    add_str_move(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::wasm_module_as_js_array(t.p(), this);
                                        t.live()
                                    });
                                    t_7.live()
                                }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);function test(value) {  return %ObserveNode(instance.exports.".as_ptr());
                                                    t_6.live()
                                                },
                                                exported_function_name,
                                            );
                                            t_5.live()
                                        },
                                        c"(value));}%PrepareFunctionForOptimization(test);test(".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                arg,
                            );
                            t_3.live()
                        },
                        c");%OptimizeFunctionOnNextCall(test);test(".as_ptr(),
                    );
                    t_2.live()
                },
                arg,
            );
            add_move_str(&raw mut js_code, t_8.live(), c");".as_ptr());
        }
        let _js_code = rt::guard(&raw mut js_code);
        let mut result_value = Self::compile_run_with_js_wasm_call_node_observer(this, &raw const js_code);
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        let result = Maybe::<f32>::to_checked(&ConvertJSValueF32::get(result_value, LocalContext::local(env)));
        let _cmp = cmp_eq_impl_f32(result, *expected_result);
        rt::check!(_cmp, v8_fatal, c"result == expected_result");
        let mut deopt_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_str(t.p(), c"test(".as_ptr(), deopt_arg);
            add_move_str(&raw mut deopt_code, t.live(), c");".as_ptr());
        }
        let _deopt_code = rt::guard(&raw mut deopt_code);
        result_value = compile_run_str(<basic_string<i8>>::c_str(&raw const deopt_code));
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        Maybe::<f32>::to_checked(&ConvertJSValueF32::get(result_value, LocalContext::local(env)))
    }

    /// Executes a test function that throws an exception.
    #[inline]
    pub unsafe fn call_and_check_exception_caught(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: Local<Value>,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"arg".as_ptr())),
                arg
            )),
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let isolate = CcTest::isolate();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move(
                t_8.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(t_6.p(), {
                                    add_str_move(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::wasm_module_as_js_array(t.p(), this);
                                        t.live()
                                    });
                                    t_7.live()
                                }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                                    t_6.live()
                                                },
                                                exported_function_name,
                                            );
                                            t_5.live()
                                        },
                                        c" = instance.exports.".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                exported_function_name,
                            );
                            t_3.live()
                        },
                        c";function test() {  return %ObserveNode(".as_ptr(),
                    );
                    t_2.live()
                },
                exported_function_name,
            );
            add_move_str(
                &raw mut js_code,
                t_8.live(),
                c"(arg));}%PrepareFunctionForOptimization(test);test();".as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        compile_run_str(<basic_string<i8>>::c_str(&raw const js_code));
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        TryCatch::reset(try_catch);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"%OptimizeFunctionOnNextCall(test); test();".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::compile_run_with_js_wasm_call_node_observer(this, t.live());
        }
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }

    /// Executes a test function with a try/catch.
    #[inline]
    pub unsafe fn call_and_check_with_try_catch(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: Local<Value>,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        check!(
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"arg".as_ptr())),
                arg
            )),
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move(
                t_8.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(t_6.p(), {
                                    add_str_move(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::wasm_module_as_js_array(t.p(), this);
                                        t.live()
                                    });
                                    t_7.live()
                                }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                                    t_6.live()
                                                },
                                                exported_function_name,
                                            );
                                            t_5.live()
                                        },
                                        c" = instance.exports.".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                exported_function_name,
                            );
                            t_3.live()
                        },
                        c";function test() {  try {    return %ObserveNode(".as_ptr(),
                    );
                    t_2.live()
                },
                exported_function_name,
            );
            add_move_str(
                &raw mut js_code,
                t_8.live(),
                c"(arg));  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();".as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        let result_value_interpreted = compile_run_str(<basic_string<i8>>::c_str(&raw const js_code));
        check!(check_type_i32(result_value_interpreted), c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted =
            Maybe::<i32>::to_checked(&ConvertJSValueI32::get(result_value_interpreted, LocalContext::local(env)));
        let result_value_compiled = compile_run_str(c"%OptimizeFunctionOnNextCall(test);test();".as_ptr());
        check!(check_type_i32(result_value_compiled), c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled =
            Maybe::<i32>::to_checked(&ConvertJSValueI32::get(result_value_compiled, LocalContext::local(env)));
        check_eq!(result_interpreted, result_compiled, c"result_interpreted == result_compiled");
    }

    /// Executes a test function with a try/catch calling a Wasm function returning
    /// void.
    #[inline]
    pub unsafe fn call_and_check_with_try_catch_void(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
    ) {
        rt::object!(
            env = LocalContext::construct(
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                !Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::deref(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(<basic_string<i8>>::c_str({
                    add_str_move(t_2.p(), c"arg".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    t_2.live()
                }))), *args.index_2(i)))
            }, v8_fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        let mut js_args = rt::room!(basic_string<i8>);
        Self::args_to_string(&raw mut js_args, this, args.size());
        let _js_args = rt::guard(&raw mut js_args);
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move(
                t_3.p(),
                {
                    add_move_str(
                        t_4.p(),
                        {
                            add_move(
                                t_5.p(),
                                {
                                    add_move_str(
                                        t_6.p(),
                                        {
                                            add_move(
                                                t_7.p(),
                                                {
                                                    add_move_str(
                                                        t_8.p(),
                                                        {
                                                            add_move(
                                                                t_9.p(),
                                                                {
                                                                    add_move_str(t_10.p(), {
                                            add_str_move(t_2.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                                Self::wasm_module_as_js_array(t.p(), this);
                                                t.live()
                                            });
                                            t_2.live()
                                        }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                                                    t_10.live()
                                                                },
                                                                exported_function_name,
                                                            );
                                                            t_9.live()
                                                        },
                                                        c" = instance.exports.".as_ptr(),
                                                    );
                                                    t_8.live()
                                                },
                                                exported_function_name,
                                            );
                                            t_7.live()
                                        },
                                        c";function test() {  try {    %ObserveNode(".as_ptr(),
                                    );
                                    t_6.live()
                                },
                                exported_function_name,
                            );
                            t_5.live()
                        },
                        c"(".as_ptr(),
                    );
                    t_4.live()
                },
                &raw const js_args,
            );
            add_move_str(
                &raw mut js_code,
                t_3.live(),
                c"));    return 1;  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();"
                    .as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        let result_value_interpreted = compile_run_str(<basic_string<i8>>::c_str(&raw const js_code));
        check!(check_type_i32(result_value_interpreted), c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted =
            Maybe::<i32>::to_checked(&ConvertJSValueI32::get(result_value_interpreted, LocalContext::local(env)));
        let result_value_compiled = compile_run_str(c"%OptimizeFunctionOnNextCall(test);test();".as_ptr());
        check!(check_type_i32(result_value_compiled), c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled =
            Maybe::<i32>::to_checked(&ConvertJSValueI32::get(result_value_compiled, LocalContext::local(env)));
        check_eq!(result_interpreted, result_compiled, c"result_interpreted == result_compiled");
    }

    #[inline]
    pub unsafe fn define_array(
        this: *mut Self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> ModuleTypeIndex {
        WasmModuleBuilder::add_array_type(
            (*this).builder,
            Zone::make::<ArrayType>(
                &raw mut (*this).zone,
                ArrayType::new(element_type, mutability, StrongAlias::<SharedFlagTag, bool>::from_move(false)),
            ),
            is_final,
            supertype,
        )
    }

    /// Convert the code of a Wasm module into a string that represents the content
    /// of a JavaScript Uint8Array, that can be loaded with
    /// WebAssembly.Module(buf).
    #[inline]
    pub unsafe fn wasm_module_as_js_array(ret: *mut basic_string<i8>, this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone, ZoneBuffer::INITIAL_SIZE);
        WasmModuleBuilder::write_to((*this).builder, &raw mut buffer);
        rt::object!(string_stream = basic_stringstream::construct());
        print_str(
            (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"[".as_ptr(),
        );
        let mut it = ZoneBuffer::begin(&raw const buffer);
        if it != ZoneBuffer::end(&raw const buffer) {
            basic_ostream::shl_2(
                basic_ostream::shl_i32(
                    basic_ostream::shl_2(
                        print___iom_t6(
                            print_i8(
                                print_str(
                                    (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"0x".as_ptr(),
                                ),
                                setfill(b'0' as i8),
                            ),
                            setw(2),
                        ),
                        Some(hex),
                    ),
                    *it as i32,
                ),
                Some(dec),
            );
            it = it.add(1);
        }
        while it != ZoneBuffer::end(&raw const buffer) {
            basic_ostream::shl_2(
                basic_ostream::shl_i32(
                    basic_ostream::shl_2(
                        print___iom_t6(
                            print_i8(
                                print_str(
                                    (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c", 0x".as_ptr(),
                                ),
                                setfill(b'0' as i8),
                            ),
                            setw(2),
                        ),
                        Some(hex),
                    ),
                    *it as i32,
                ),
                Some(dec),
            );
            it = it.add(1);
        }
        print_str(
            (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"]".as_ptr(),
        );
        basic_stringstream::str(ret, string_stream);
    }

    #[inline]
    pub unsafe fn do_call_and_check_wasm_function(
        this: *mut Self,
        env: *mut LocalContext,
        exported_function_name: *const basic_string<i8>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) -> Local<Value> {
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                !Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(LocalContext::deref(env))), LocalContext::local(env), Local::<Value>::from_local(v8_str(<basic_string<i8>>::c_str({
                    add_str_move(t_2.p(), c"arg".as_ptr(), {
                        to_string_usize(t.p(), i);
                        t.live()
                    });
                    t_2.live()
                }))), *args.index_2(i)))
            }, v8_fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            if test_lazy_deopt {
                Self::wasm_module_as_js_array(t.p(), this);
                Self::get_js_test_code_with_lazy_deopt(
                    &raw mut js_code,
                    this,
                    env,
                    t.live(),
                    exported_function_name,
                    args.size(),
                    test_ref_deopt,
                );
            } else {
                Self::wasm_module_as_js_array(t_2.p(), this);
                Self::get_js_test_code(&raw mut js_code, this, t_2.live(), exported_function_name, args.size());
            }
        }
        let _js_code = rt::guard(&raw mut js_code);
        Self::compile_run_with_js_wasm_call_node_observer(this, &raw const js_code)
    }

    #[inline]
    pub unsafe fn compile_run_with_js_wasm_call_node_observer(
        this: *mut Self,
        js_code: *const basic_string<i8>,
    ) -> Local<Value> {
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        let test_mode = (*this).test_mode;
        rt::local!(js_wasm_call_observer, ModificationObserver);
        {
            rt::temp!(t, function<*const __policy_storage, *const Node>);
            rt::temp!(t_2, function_67);
            function::<*const __policy_storage, *const Node>::construct::<
                FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure,
            >(t.p(), FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure { _empty: 0 });
            ModificationObserver::construct(js_wasm_call_observer, t.live(), {
                function_67::construct::<FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2>(
                    t_2.p(),
                    FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2 { test_mode },
                );
                t_2.live()
            });
        }
        let _js_wasm_call_observer = rt::guard(js_wasm_call_observer);
        {
            let _scope =
                rt::scoped(ObserveNodeScope::new(CcTest::i_isolate(), js_wasm_call_observer as *mut NodeObserver));
            compile_run_str(<basic_string<i8>>::c_str(js_code))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure {
    pub _empty: u8,
}

impl FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = cmp_eq_impl_ir_opcode_value(IrOpcodeValue::JSCall, Node::opcode(node));
        rt::check!(_cmp, v8_fatal, c"compiler::IrOpcode::kJSCall == node->opcode()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2 {
    pub test_mode: TestMode,
}

impl FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        if ObservableNodeState::opcode(old_state) as i32 != Node::opcode(node) as i32 {
            let _cmp =
                cmp_eq_impl_13::<IrOpcodeValue, i16>(IrOpcodeValue::JSCall, ObservableNodeState::opcode(old_state));
            rt::check!(_cmp, v8_fatal, c"compiler::IrOpcode::kJSCall == old_state.opcode()");
            // JS-to-Wasm inlining is disabled when targeting 32 bits if the
            // Wasm function signature contains an I64.
            let _cmp = cmp_eq_impl_ir_opcode_value(
                if matches!((*this).test_mode, TestMode::JSToWasmInliningEnabled) {
                    IrOpcodeValue::JSWasmCall
                } else {
                    IrOpcodeValue::Call
                },
                Node::opcode(node),
            );
            rt::check!(_cmp, v8_fatal, c"test_mode == kJSToWasmInliningEnabled ? compiler::IrOpcode::kJSWasmCall : compiler::IrOpcode::kCall == node->opcode()");
            return NodeObserverObservation::Stop;
        }
        NodeObserverObservation::Continue
    }
}

impl FastJSWasmCallTester {
    /// Format the JS test code that loads and instantiates a Wasm module and
    /// calls a Wasm exported function, making sure that it is compiled by
    /// TurboFan:
    ///
    /// function test() {"
    ///   let result = exported_func(arg0, arg1, ..., argN-1);
    ///   return result;"
    /// }
    #[inline]
    pub unsafe fn get_js_test_code(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        wasm_module: *const basic_string<i8>,
        wasm_exported_function_name: *const basic_string<i8>,
        arity: usize,
    ) {
        let mut js_args = rt::room!(basic_string<i8>);
        Self::args_to_string(&raw mut js_args, this, arity);
        let _js_args = rt::guard(&raw mut js_args);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            add_move(
                t_13.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(
                                                        t_6.p(),
                                                        {
                                                            add_move(
                                                                t_7.p(),
                                                                {
                                                                    add_move_str(t_8.p(), {
                                            add_move(t_9.p(), {
                                                add_move_str(t_10.p(), {
                                                    add_move(t_11.p(), {
                                                        add_move_str(t_12.p(), {
                                                            add_str(t.p(), c"const importObj = {  env: { callback : function(num) {} }};let buf = new Uint8Array(".as_ptr(), wasm_module);
                                                            t.live()
                                                        }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                                        t_12.live()
                                                    }, wasm_exported_function_name);
                                                    t_11.live()
                                                }, c" = instance.exports.".as_ptr());
                                                t_10.live()
                                            }, wasm_exported_function_name);
                                            t_9.live()
                                        }, c";function test() {  let result = %ObserveNode(".as_ptr());
                                                                    t_8.live()
                                                                },
                                                                wasm_exported_function_name,
                                                            );
                                                            t_7.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_6.live()
                                                },
                                                &raw const js_args,
                                            );
                                            t_5.live()
                                        },
                                        c"));  return result;}%PrepareFunctionForOptimization(test);test(".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                &raw const js_args,
                            );
                            t_3.live()
                        },
                        c");%OptimizeFunctionOnNextCall(test);test(".as_ptr(),
                    );
                    t_2.live()
                },
                &raw const js_args,
            );
            add_move_str(ret, t_13.live(), c");".as_ptr());
        }
    }

    /// Format the JS test code that loads and instantiates a Wasm module and
    /// calls a Wasm exported function in a loop, and it's compiled with TurboFan:
    ///
    /// var b = 0;"
    /// var n = 0;"
    /// function test() {"
    ///   let result = 0;
    ///   for(var i = 0; i < 1e5; i++) {
    ///     result = exported_func(arg0 + b) + n;
    ///   }
    ///   return result;"
    /// }
    ///
    /// Here the Wasm function calls back into a JavaScript function that modifies
    /// the values of 'b' and 'n', triggering the lazy deoptimization of the 'test'
    /// function.
    #[inline]
    pub unsafe fn get_js_test_code_with_lazy_deopt(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        env: *mut LocalContext,
        wasm_module: *const basic_string<i8>,
        wasm_exported_function_name: *const basic_string<i8>,
        arity: usize,
        test_ref_deopt: bool,
    ) {
        let mut bigint_arg = false;
        if arity == 1 {
            let arg0 = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(LocalContext::deref(env))),
                LocalContext::local(env),
                Local::<Value>::from_local(v8_str(c"arg0".as_ptr())),
            ));
            bigint_arg = Value::is_bigint(Local::<Value>::arrow(&raw const arg0));
        }
        let mut js_args = rt::room!(basic_string<i8>);
        Self::args_to_string(&raw mut js_args, this, arity);
        let _js_args = rt::guard(&raw mut js_args);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            add_move_move(
                t_10.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_move(
                                                t_5.p(),
                                                {
                                                    add_move_str(
                                                        t_6.p(),
                                                        {
                                                            add_move(
                                                                t_7.p(),
                                                                {
                                                                    add_move_str(t_8.p(), {
                                            add_str(t.p(), c"const importObj = {  env: {    callback : function(num) {      n = 1;  b = 1;    }  }};let buf = new Uint8Array(".as_ptr(), wasm_module);
                                            t.live()
                                        }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                                                    t_8.live()
                                                                },
                                                                wasm_exported_function_name,
                                                            );
                                                            t_7.live()
                                                        },
                                                        c" = instance.exports.".as_ptr(),
                                                    );
                                                    t_6.live()
                                                },
                                                wasm_exported_function_name,
                                            );
                                            t_5.live()
                                        },
                                        c";var b = 0;var n = 0;function test(".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                &raw const js_args,
                            );
                            t_3.live()
                        },
                        c") {  var result = 0;  for (let i = 0; i < ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string(t_9.p(), DEOPT_LOOP_COUNT);
                    t_9.live()
                },
            );
            add_move_str(ret, t_10.live(), c" + 5; i++) {".as_ptr());
        }
        let _code = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            if bigint_arg {
                add_move_str(
                    t_10.p(),
                    {
                        add_move(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        add_str(
                                            t.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const js_args,
                        );
                        t_3.live()
                    },
                    c" + BigInt(b))) + BigInt(n);".as_ptr(),
                );
            } else if test_ref_deopt {
                add_move_str(
                    t_10.p(),
                    {
                        add_move(
                            t_6.p(),
                            {
                                add_move_str(
                                    t_5.p(),
                                    {
                                        add_str(
                                            t_4.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t_4.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_5.live()
                            },
                            &raw const js_args,
                        );
                        t_6.live()
                    },
                    c" + b));".as_ptr(),
                );
            } else {
                add_move_str(
                    t_10.p(),
                    {
                        add_move(
                            t_9.p(),
                            {
                                add_move_str(
                                    t_8.p(),
                                    {
                                        add_str(
                                            t_7.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t_7.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_8.live()
                            },
                            &raw const js_args,
                        );
                        t_9.live()
                    },
                    c" + b)) + n;".as_ptr(),
                );
            }
            <basic_string<i8>>::add_assign(ret, t_10.live());
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                t_4.p(),
                {
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(
                                        t.p(),
                                        c"  }  return result;}%PrepareFunctionForOptimization(test);test(".as_ptr(),
                                        &raw const js_args,
                                    );
                                    t.live()
                                },
                                c");%OptimizeFunctionOnNextCall(test);test(".as_ptr(),
                            );
                            t_2.live()
                        },
                        &raw const js_args,
                    );
                    t_3.live()
                },
                c");".as_ptr(),
            );
            <basic_string<i8>>::add_assign(ret, t_4.live());
        }
        core::mem::forget(_code);
    }

    /// Format a string that represents the set of arguments passed to a test
    /// function, in the form 'arg0, arg1, ..., argN-1'.
    /// The value of these args is set by get_js_test_code_with_lazy_deopt.
    #[inline]
    pub unsafe fn args_to_string(ret: *mut basic_string<i8>, this: *mut Self, arity: usize) {
        rt::object!(string_stream = basic_stringstream::construct());
        for i in 0..arity {
            if i > 0 {
                print_str(
                    (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c", ".as_ptr(),
                );
            }
            basic_ostream::shl_usize(
                print_str(
                    (string_stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c"arg".as_ptr(),
                ),
                i,
            );
        }
        basic_stringstream::str(ret, string_stream);
    }
}

impl rt::Destroy for FastJSWasmCallTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJSWasmCallTester) { FastJSWasmCallTester::destroy(this) }
}

impl Call<*const Node, ()> for FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *const Node) {
        FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure::call(this, node)
    }
}

impl tunable::Call<*const Node, *const ObservableNodeState, NodeObserverObservation>
    for FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserverObservation {
        FastJSWasmCallTesterCompileRunWithJSWasmCallNodeObserverClosure_2::call(this, node, old_state)
    }
}

pub unsafe fn test_test_fast_js_wasm_call_nop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_NOP.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"nop".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function(tester, t.live(), <span<Local<Value>>>::new_2(), false);
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_nop() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP.p(),
        Some(test_test_fast_js_wasm_call_nop),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Nop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I32_SQUARE.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &(42 * 42),
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG.p(),
        Some(test_test_fast_js_wasm_call_i32_arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg_not_smi() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_ADD.p());
    let mut args = to_array_2::<*mut [Local<Value>; 2], Local<Value>>(&mut [
        Local::<Value>::from_local_number(v8_num(2147483647.0)),
        Local::<Value>::from_local_integer(v8_int(1)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"add".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue2, 2>(&raw mut args),
            &i32::MIN,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg_not_smi() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI.p(),
        Some(test_test_fast_js_wasm_call_i32_arg_not_smi),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32ArgNotSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f32_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_F32_SQUARE.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<f32, ConvertJSValueF32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &((42.0f64 * 42.0) as f32),
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f32_arg() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG.p(),
        Some(test_test_fast_js_wasm_call_f32_arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F32Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f64_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_F64_SQUARE.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<f64, ConvertJSValueF64>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &(42.0 * 42.0),
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f64_arg() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG.p(),
        Some(test_test_fast_js_wasm_call_f64_arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F64Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i64_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I64_SQUARE.p());
    let mut args = to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_bigint(
        v8_bigint(1234567890),
    )]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_bigint(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            v8_bigint((1234567890i64 * 1234567890) as isize),
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_arg() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG.p(),
        Some(test_test_fast_js_wasm_call_i64_arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i64_negative_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I64_ADD.p());
    let mut args = to_array_2::<*mut [Local<Value>; 2], Local<Value>>(&mut [
        Local::<Value>::from_local_bigint(v8_bigint(1)),
        Local::<Value>::from_local_bigint(v8_bigint(-2)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i64_add".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_bigint(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue2, 2>(&raw mut args),
            v8_bigint(-1),
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_negative_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT.p(),
        Some(test_test_fast_js_wasm_call_i64_negative_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64NegativeResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_externref_null_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_EXTERNREF_NULL_ID.p());
    let v8_null = null(CcTest::isolate());
    let mut args1 =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_primitive(v8_null)]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result_mutrtcvoid(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args1),
            &std::ptr::null_mut::<rt::c_void>(),
            false,
            false,
        );
    }
    let mut args2 =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args2),
            &42,
            false,
            false,
        );
    }
    let mut args3 =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_bigint(v8_bigint(42))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_bigint(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args3),
            v8_bigint(42),
            false,
        );
    }
    let str_ = v8_str(c"test".as_ptr());
    let mut args4 = to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local(str_)]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result_string(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args4),
            &raw const str_,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_externref_null_arg() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG.p(),
        Some(test_test_fast_js_wasm_call_externref_null_arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_ExternrefNullArg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_multiple_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_SUM10.p());
    let mut args = array::to_array(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_number(v8_num(2.0)),
        Local::<Value>::from_local_number(v8_num(3.0)),
        Local::<Value>::from_local_number(v8_num(4.0)),
        Local::<Value>::from_local_number(v8_num(5.0)),
        Local::<Value>::from_local_number(v8_num(6.0)),
        Local::<Value>::from_local_number(v8_num(7.0)),
        Local::<Value>::from_local_number(v8_num(8.0)),
        Local::<Value>::from_local_number(v8_num(9.0)),
        Local::<Value>::from_local_number(v8_num(1e01)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum10".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue10, 10>(&raw mut args),
            &55,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_multiple_args() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS.p(),
        Some(test_test_fast_js_wasm_call_multiple_args),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MultipleArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mixed_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_SUM_MIXED.p());
    let mut args = to_array_4::<*mut [Local<Value>; 4], Local<Value>>(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_bigint(v8_bigint(0x80000000)),
        Local::<Value>::from_local_number(v8_num(42.0)),
        Local::<Value>::from_local_number(v8_num(0.5)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum_mixed".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<f64, ConvertJSValueF64>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue4, 4>(&raw mut args),
            &((1u32 + 0x80000000 + 42) as f64 + 0.5),
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mixed_args() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS.p(),
        Some(test_test_fast_js_wasm_call_mixed_args),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MixedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mistyped_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I32_SQUARE.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local(v8_str(c"test".as_ptr()))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &0,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mistyped_args() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS.p(),
        Some(test_test_fast_js_wasm_call_mistyped_args),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MistypedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mixed_mistyped_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_SUM_MIXED.p());
    let mut args = to_array_4::<*mut [Local<Value>; 4], Local<Value>>(&mut [
        Local::<Value>::from_local(v8_str(c"alpha".as_ptr())),
        Local::<Value>::from_local_bigint(v8_bigint(0x80000000)),
        Local::<Value>::from_local(v8_str(c"beta".as_ptr())),
        Local::<Value>::from_local(v8_str(c"gamma".as_ptr())),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum_mixed".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_nan(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue4, 4>(&raw mut args),
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mixed_mistyped_args() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS.p(),
        Some(test_test_fast_js_wasm_call_mixed_mistyped_args),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MixedMistypedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_no_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_NO_ARGS.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"no_args".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::new_2(),
            &42,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_no_args() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS.p(),
        Some(test_test_fast_js_wasm_call_no_args),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_NoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_no_return_types() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_VOID_SQUARE.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"void_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_no_return_types() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES.p(),
        Some(test_test_fast_js_wasm_call_no_return_types),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_NoReturnTypes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mismatched_arity() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_SUM3.p());
    let mut args1 = to_array_2::<*mut [Local<Value>; 2], Local<Value>>(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_number(v8_num(2.0)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue2, 2>(&raw mut args1),
            &3,
            false,
            false,
        );
    }
    let mut args2 = to_array_6::<*mut [Local<Value>; 6], Local<Value>>(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_number(v8_num(2.0)),
        Local::<Value>::from_local_number(v8_num(3.0)),
        Local::<Value>::from_local_number(v8_num(4.0)),
        Local::<Value>::from_local_number(v8_num(5.0)),
        Local::<Value>::from_local_number(v8_num(6.0)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue6, 6>(&raw mut args2),
            &6,
            false,
            false,
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::new_2(),
            &0,
            false,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mismatched_arity() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY.p(),
        Some(test_test_fast_js_wasm_call_mismatched_arity),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MismatchedArity".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY.p());
}

// Lazy deoptimization tests

// Lazy deoptimization tests

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_ref_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    let type_index = FastJSWasmCallTester::define_array(tester, WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let ref_type = WASM_EXTERN_REF.base.to_value_type();
    if TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES_GUARD.begin() {
        *TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES.start() = [ref_type, WASM_I32.to_value_type()];
        TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES_GUARD.end();
    }
    // WasmRef ref_deopt(int32_t i32) {
    //   static int count = 0;
    //   if (++count == DEOPT_LOOP_COUNT) {
    //      callback(i32);
    //   }
    //   return (ExternRef)new WasmArrayNewDefault(type_index, 2);
    // }
    if K_REF_DEOPT_GUARD.begin() {
        {
            let mut t = rt::room!([ValueType; 1]);
            <basic_string<i8>>::construct_with_s(
                &raw mut (*K_REF_DEOPT.p()).name,
                c"ref_deopt".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*K_REF_DEOPT.p()).signature = SIG_Q_I.p();
            t = [WASM_I32.to_value_type()];
            VectorValueTypeAllocator::construct_from_initializer_list(
                &raw mut (*K_REF_DEOPT.p()).locals,
                initializer_list::<ValueType> { __begin: &raw const t as *const ValueType, __size: 1 },
            );
            VectorWasmType::construct_from_initializer_list_initializer_list_2(
                &raw mut (*K_REF_DEOPT.p()).code,
                initializer_list::<u8> {
                    __begin: &[
                        EXPR_I32_CONST as u8,
                        (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                        EXPR_I32_CONST as u8,
                        (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                        load_store_opcode_of(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        EXPR_I32_CONST as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        EXPR_I32_ADD as u8,
                        EXPR_LOCAL_TEE as u8,
                        1u8,
                        load_store_opcode_of(MachineType::Int32(), true) as u8,
                        0u8,
                        0u8,
                        EXPR_BLOCK as u8,
                        VOID_CODE,
                        EXPR_LOCAL_GET as u8,
                        1u8,
                        EXPR_I32_CONST as u8,
                        ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                        (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                        EXPR_I32_NE as u8,
                        EXPR_BR_IF as u8,
                        0u8,
                        EXPR_LOCAL_GET as u8,
                        0u8,
                        EXPR_CALL_FUNCTION as u8,
                        0u8,
                        EXPR_DROP as u8,
                        EXPR_END as u8,
                        EXPR_LOCAL_GET as u8,
                        0u8,
                        GC_PREFIX as u8,
                        EXPR_ARRAY_NEW_DEFAULT as u8,
                        to_byte_module_type_index(type_index),
                        GC_PREFIX as u8,
                        EXPR_EXTERN_CONVERT_ANY as u8,
                    ] as *const [u8; 49] as *const u8,
                    __size: 49,
                },
            );
        }
        rt::at_exit!(K_REF_DEOPT.p());
        K_REF_DEOPT_GUARD.end();
    }
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), SIG_Q_I.p(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_REF_DEOPT.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"ref_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_gc_function(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            true,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_ref_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_ref_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_RefResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT.p());
}

pub static TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES: rt::Late<[ValueType; 2]> = rt::Late::zeroed();

pub static TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SIG_Q_I: rt::Global<Signature<ValueType>> = rt::Global::new(Signature::<ValueType> {
    return_count: 1,
    parameter_count: 1,
    reps: TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES.p() as *const ValueType,
});

/// WasmRef ref_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == DEOPT_LOOP_COUNT) {
///      callback(i32);
///   }
///   return (ExternRef)new WasmArrayNewDefault(type_index, 2);
/// }
pub static K_REF_DEOPT: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub static K_REF_DEOPT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_i32_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_I32_SQUARE_DEOPT.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i32_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<i32, ConvertJSValueI32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &(43 * 43 + 1),
            true,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_i32_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_i32_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_I32Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_i64_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_I64_SQUARE_DEOPT.p());
    let mut args1 =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_bigint(v8_bigint(42))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_bigint(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args1),
            v8_bigint((43i32 * 43 + 1) as isize),
            true,
        );
    }
    // This test would fail if the result was converted into a HeapNumber through
    // a double, losing precision.
    let mut args2 = to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_bigint(
        v8_bigint(1234567890),
    )]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_bigint(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args2),
            /* (1234567890 + 1)*(1234567890 + 1)+1 */ v8_bigint(1524157877488187882),
            true,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_i64_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_i64_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_I64Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_f32_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_F32_SQUARE_DEOPT.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f32_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<f32, ConvertJSValueF32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &((43i32 * 43 + 1) as f32),
            true,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_f32_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_f32_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_F32Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_f64_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_F64_SQUARE_DEOPT.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_expected_result::<f32, ConvertJSValueF32>(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            &((43i32 * 43 + 1) as f32),
            true,
            false,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_f64_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_f64_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_F64Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_void_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::declare_callback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::add_exported_function(tester, K_VOID_SQUARE_DEOPT.p());
    let mut args =
        to_array::<*mut [Local<Value>; 1], Local<Value>>(&mut [Local::<Value>::from_local_number(v8_num(42.0))]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"void_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue1, 1>(&raw mut args),
            true,
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_void_result() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT.p(),
        Some(test_test_fast_js_wasm_call_lazy_deopt_void_result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_VoidResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT.p());
}

// Eager deoptimization tests

// Eager deoptimization tests

pub unsafe fn test_test_fast_js_wasm_call_eager_deopt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_F32_SQUARE.p());
    let result_after_deopt: f32 = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_wasm_function_with_eager_deopt(
            tester,
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"42".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            &((42.0f64 * 42.0) as f32),
            {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"{x:1,y:2}".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        )
    };
    check!(isnan(result_after_deopt), c"std::isnan(result_after_deopt)");
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_eager_deopt() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT.p(),
        Some(test_test_fast_js_wasm_call_eager_deopt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_EagerDeopt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT.p());
}

// Exception handling tests

// Exception handling tests

pub unsafe fn test_test_fast_js_wasm_call_unreachable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_UNREACHABLE.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"unreachable".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch_void(tester, t.live(), <span<Local<Value>>>::new_2());
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_unreachable() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE.p(),
        Some(test_test_fast_js_wasm_call_unreachable),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Unreachable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_i32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_LOAD_I32.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"load_i32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch(
            tester,
            t.live(),
            Local::<Value>::from_local_integer(v8_int(0x7fffffff)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_i32() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32.p(),
        Some(test_test_fast_js_wasm_call_trap_i32),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_i32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_i64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_LOAD_I64.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"load_i64".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch(
            tester,
            t.live(),
            Local::<Value>::from_local_bigint(v8_bigint(0x7fffffff)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_i64() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64.p(),
        Some(test_test_fast_js_wasm_call_trap_i64),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_i64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_f32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_LOAD_F32.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"load_f32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch(
            tester,
            t.live(),
            Local::<Value>::from_local_number(v8_num(2147483647.0)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_f32() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32.p(),
        Some(test_test_fast_js_wasm_call_trap_f32),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_f32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_f64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_LOAD_F64.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"load_f64".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch(
            tester,
            t.live(),
            Local::<Value>::from_local_number(v8_num(2147483647.0)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_f64() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64.p(),
        Some(test_test_fast_js_wasm_call_trap_f64),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_f64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_void() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_STORE_I32.p());
    let mut args = to_array_2::<*mut [Local<Value>; 2], Local<Value>>(&mut [
        Local::<Value>::from_local_integer(v8_int(0x7fffffff)),
        Local::<Value>::from_local_integer(v8_int(42)),
    ]);
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"store_i32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_with_try_catch_void(
            tester,
            t.live(),
            <span<Local<Value>>>::from_array::<ArrayValue2, 2>(&raw mut args),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_void() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID.p(),
        Some(test_test_fast_js_wasm_call_trap_void),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_void".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID.p());
}

// BigInt

// BigInt

pub unsafe fn test_test_fast_js_wasm_call_i64_arg_expects_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I64_SQUARE.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_exception_caught(
            tester,
            t.live(),
            Local::<Value>::from_local_integer(v8_int(42)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_arg_expects_bigint() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT.p(),
        Some(test_test_fast_js_wasm_call_i64_arg_expects_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64ArgExpectsBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_F32_SQUARE.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_exception_caught(
            tester,
            t.live(),
            Local::<Value>::from_local_bigint(v8_bigint(42)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT.p(),
        Some(test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F32ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_F64_SQUARE.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"f64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_exception_caught(
            tester,
            t.live(),
            Local::<Value>::from_local_bigint(v8_bigint(42)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT.p(),
        Some(test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F64ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    FastJSWasmCallTester::add_exported_function(tester, K_I32_SQUARE.p());
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::call_and_check_exception_caught(
            tester,
            t.live(),
            Local::<Value>::from_local_bigint(v8_bigint(42)),
        );
    }
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint() {
    CcTest::construct(
        REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT.p(),
        Some(test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT.p());
}
