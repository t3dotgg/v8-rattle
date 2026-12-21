// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-js-to-wasm.cc

use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::{BigInt, String, null};
use crate::include::v8_value::Value;
use crate::lib::array::{to_array, to_array_2, to_array_4, to_array_6};
use crate::lib::functional::{__policy_storage, function, function_4};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t6, print_i8, setfill, setw};
use crate::lib::ios::{dec_plain, hex_plain};
use crate::lib::math::{isnan, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_string, add_string_string_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_eq, cmp_eq_impl_9, cmp_eq_impl_local_2, v8_fatal};
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserverObservation, ObservableNodeState};
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, ValueType, ValueTypeBase, WASM_EXTERN_REF, WASM_I32};
use crate::src::wasm::wasm_constants::{EXTERNAL_FUNCTION, VOID_CODE};
use crate::src::wasm::wasm_module_builder::{ImportEncoding, WasmModuleBuilder, ZoneBuffer};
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
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_ptrrtcvoid;
use crate::test_::cctest::test_api::{
    ConvertJSValueBigInt, ConvertJSValueF32, ConvertJSValueF64, ConvertJSValueI32, ConvertJSValuePtrrtcvoid,
};
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{load_store_opcode_of, to_byte_module_type_index};
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub const DEOPT_LOOP_COUNT: i32 = 1000;

/// Validates the type of the result returned by a test function.
pub unsafe fn check_type(result: Local<Value>) -> bool { result.is_number() }

pub unsafe fn check_type_void(result: Local<Value>) -> bool { result.is_undefined() }

pub unsafe fn check_type_i32(result: Local<Value>) -> bool { result.is_int32() }

pub unsafe fn check_type_isize(result: Local<Value>) -> bool { result.is_bigint() }

pub unsafe fn check_type_bigint(result: Local<Value>) -> bool { result.is_bigint() }

pub unsafe fn check_type_string(result: Local<Value>) -> bool { result.is_string() }

pub unsafe fn check_type_ptrrtcvoid(result: Local<Value>) -> bool { (*result.arrow()).is_null() }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportedFunction {
    pub name: string,
    pub signature: Ptr<FunctionSig>,
    pub locals: vector<ValueType, allocator<ValueType>>,
    pub code: vector<u8, allocator<u8>>,
}

impl ExportedFunction {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.code.destroy();
        self.locals.destroy();
        self.name.destroy();
    }
}

impl rt::Destroy for ExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExportedFunction) { ExportedFunction::destroy(&*this) }
}

pub static K_NOP: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_nop() {
    *K_NOP.p().m() = ExportedFunction {
        name: string::with_value(c"nop".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::v_v(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[EXPR_NOP as u8])),
    };
    rt::at_exit!(K_NOP.p());
}

pub static K_UNREACHABLE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_unreachable() {
    *K_UNREACHABLE.p().m() = ExportedFunction {
        name: string::with_value(c"unreachable".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::v_v(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[EXPR_UNREACHABLE as u8])),
    };
    rt::at_exit!(K_UNREACHABLE.p());
}

pub static K_I32_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i32_square() {
    *K_I32_SQUARE.p().m() = ExportedFunction {
        name: string::with_value(c"i32_square".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_i(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_MUL as u8,
        ])),
    };
    rt::at_exit!(K_I32_SQUARE.p());
}

pub static K_I64_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_square() {
    *K_I64_SQUARE.p().m() = ExportedFunction {
        name: string::with_value(c"i64_square".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::l_l(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I64_MUL as u8,
        ])),
    };
    rt::at_exit!(K_I64_SQUARE.p());
}

pub static K_EXTERNREF_NULL_ID: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_externref_null_id() {
    *K_EXTERNREF_NULL_ID.p().m() = ExportedFunction {
        name: string::with_value(c"externref_null_id".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::a_a(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[EXPR_LOCAL_GET as u8, 0])),
    };
    rt::at_exit!(K_EXTERNREF_NULL_ID.p());
}

pub static K_F32_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f32_square() {
    *K_F32_SQUARE.p().m() = ExportedFunction {
        name: string::with_value(c"f32_square".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::f_f(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F32_MUL as u8,
        ])),
    };
    rt::at_exit!(K_F32_SQUARE.p());
}

pub static K_F64_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f64_square() {
    *K_F64_SQUARE.p().m() = ExportedFunction {
        name: string::with_value(c"f64_square".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::d_d(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_MUL as u8,
        ])),
    };
    rt::at_exit!(K_F64_SQUARE.p());
}

pub static K_VOID_SQUARE: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_void_square() {
    *K_VOID_SQUARE.p().m() = ExportedFunction {
        name: string::with_value(c"void_square".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::v_i(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_MUL as u8,
            EXPR_DROP as u8,
        ])),
    };
    rt::at_exit!(K_VOID_SQUARE.p());
}

pub static K_ADD: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_add() {
    *K_ADD.p().m() = ExportedFunction {
        name: string::with_value(c"add".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_ii(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_ADD as u8,
        ])),
    };
    rt::at_exit!(K_ADD.p());
}

pub static K_I64_ADD: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_add() {
    *K_I64_ADD.p().m() = ExportedFunction {
        name: string::with_value(c"i64_add".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::l_ll(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I64_ADD as u8,
        ])),
    };
    rt::at_exit!(K_I64_ADD.p());
}

pub static K_SUM3: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum3() {
    *K_SUM3.p().m() = ExportedFunction {
        name: string::with_value(c"sum3".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_iii(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
        ])),
    };
    rt::at_exit!(K_SUM3.p());
}

pub static K_NO_ARGS: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_no_args() {
    *K_NO_ARGS.p().m() = ExportedFunction {
        name: string::with_value(c"no_args".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_v(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_I32_CONST as u8,
            (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
            (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
        ])),
    };
    rt::at_exit!(K_NO_ARGS.p());
}

pub static K_LOAD_I32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i32() {
    *K_LOAD_I32.p().m() = ExportedFunction {
        name: string::with_value(c"load_i32".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_i(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
        ])),
    };
    rt::at_exit!(K_LOAD_I32.p());
}

pub static K_LOAD_I64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i64() {
    *K_LOAD_I64.p().m() = ExportedFunction {
        name: string::with_value(c"load_i64".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::l_l(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_CONVERT_I64 as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_I64_S_CONVERT_I32 as u8,
        ])),
    };
    rt::at_exit!(K_LOAD_I64.p());
}

pub static K_LOAD_F32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f32() {
    *K_LOAD_F32.p().m() = ExportedFunction {
        name: string::with_value(c"load_f32".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::f_f(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_S_CONVERT_F32 as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_F32_S_CONVERT_I32 as u8,
        ])),
    };
    rt::at_exit!(K_LOAD_F32.p());
}

pub static K_LOAD_F64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f64() {
    *K_LOAD_F64.p().m() = ExportedFunction {
        name: string::with_value(c"load_f64".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::d_d(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_S_CONVERT_F64 as u8,
            load_store_opcode_of(MachineType::Int32(), false) as u8,
            0,
            0,
            EXPR_F64_S_CONVERT_I32 as u8,
        ])),
    };
    rt::at_exit!(K_LOAD_F64.p());
}

pub static K_STORE_I32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_store_i32() {
    *K_STORE_I32.p().m() = ExportedFunction {
        name: string::with_value(c"store_i32".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::v_ii(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
        ])),
    };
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

pub static I_IIIIIIIIII: rt::Global<FunctionSig> =
    rt::Global::new(FunctionSig { return_count: 1, parameter_count: 10, reps: INT_TYPES11.p().cast() });

pub static K_SUM10: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum10() {
    *K_SUM10.p().m() = ExportedFunction {
        name: string::with_value(c"sum10".p(), rt::zeroed!(allocator<i8>)),
        signature: I_IIIIIIIIII.p(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_LOCAL_GET as u8,
            2,
            EXPR_LOCAL_GET as u8,
            3,
            EXPR_LOCAL_GET as u8,
            4,
            EXPR_LOCAL_GET as u8,
            5,
            EXPR_LOCAL_GET as u8,
            6,
            EXPR_LOCAL_GET as u8,
            7,
            EXPR_LOCAL_GET as u8,
            8,
            EXPR_LOCAL_GET as u8,
            9,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
            EXPR_I32_ADD as u8,
        ])),
    };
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

pub static D_ILFD: rt::Global<FunctionSig> =
    rt::Global::new(FunctionSig { return_count: 1, parameter_count: 4, reps: MIXED_TYPES5.p().cast() });

pub static K_SUM_MIXED: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum_mixed() {
    *K_SUM_MIXED.p().m() = ExportedFunction {
        name: string::with_value(c"sum_mixed".p(), rt::zeroed!(allocator<i8>)),
        signature: D_ILFD.p(),
        locals: vector::<ValueType, allocator<ValueType>>::new(),
        code: vector::from_initializer_list(initializer_list::of(&[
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
        ])),
    };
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
    *K_F32_SQUARE_DEOPT.p().m() = ExportedFunction {
        name: string::with_value(c"f32_square_deopt".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::f_f(),
        locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
        code: vector::from_initializer_list(initializer_list::of(&[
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
            0,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_TEE as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_NE as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_CONVERT_F32 as u8,
            EXPR_CALL_FUNCTION as u8,
            0,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F32_MUL as u8,
        ])),
    };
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
    *K_F64_SQUARE_DEOPT.p().m() = ExportedFunction {
        name: string::with_value(c"f64_square_deopt".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::d_d(),
        locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
        code: vector::from_initializer_list(initializer_list::of(&[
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
            0,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_TEE as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_NE as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_CALL_FUNCTION as u8,
            0,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_MUL as u8,
        ])),
    };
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
    *K_I32_SQUARE_DEOPT.p().m() = ExportedFunction {
        name: string::with_value(c"i32_square_deopt".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::i_i(),
        locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
        code: vector::from_initializer_list(initializer_list::of(&[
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
            0,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_TEE as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_NE as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_S_CONVERT_I32 as u8,
            EXPR_CALL_FUNCTION as u8,
            0,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I32_MUL as u8,
        ])),
    };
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
    *K_I64_SQUARE_DEOPT.p().m() = ExportedFunction {
        name: string::with_value(c"i64_square_deopt".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::l_l(),
        locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
        code: vector::from_initializer_list(initializer_list::of(&[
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
            0,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_TEE as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_NE as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_S_CONVERT_I64 as u8,
            EXPR_CALL_FUNCTION as u8,
            0,
            EXPR_END as u8,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_I64_MUL as u8,
        ])),
    };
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
    *K_VOID_SQUARE_DEOPT.p().m() = ExportedFunction {
        name: string::with_value(c"void_square_deopt".p(), rt::zeroed!(allocator<i8>)),
        signature: TestSignatures::v_i(),
        locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
        code: vector::from_initializer_list(initializer_list::of(&[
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
            0,
            0,
            EXPR_I32_CONST as u8,
            1 & (1u8 << 7).wrapping_sub(1),
            EXPR_I32_ADD as u8,
            EXPR_LOCAL_TEE as u8,
            1,
            load_store_opcode_of(MachineType::Int32(), true) as u8,
            0,
            0,
            EXPR_BLOCK as u8,
            VOID_CODE,
            EXPR_LOCAL_GET as u8,
            1,
            EXPR_I32_CONST as u8,
            ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
            (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
            ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
            EXPR_I32_NE as u8,
            EXPR_BR_IF as u8,
            0,
            EXPR_LOCAL_GET as u8,
            0,
            EXPR_F64_S_CONVERT_I32 as u8,
            EXPR_CALL_FUNCTION as u8,
            0,
            EXPR_END as u8,
        ])),
    };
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
    pub builder: Ptr<WasmModuleBuilder>,
    pub test_mode: TestMode,
    pub old_budget: i32,
}

impl FastJSWasmCallTester {
    #[inline]
    pub unsafe fn construct(&self) {
        self.allocator.construct();
        self.zone.construct(self.allocator.p(), c"FastJSWasmCallTester".p());
        self.m().builder = self.zone.make_wasm_module_builder(self.zone.p());
        self.m().test_mode = TestMode::JSToWasmInliningEnabled;
        self.m().old_budget = V8_FLAGS.invocation_count_for_turbofan.to_value();
        self.builder.add_memory(16);
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.turbo_inline_js_wasm_calls.set(true);
        V8_FLAGS.stress_background_compile.set(false);
        V8_FLAGS.concurrent_osr.set(false); // Seems to mess with %ObserveNode.
        V8_FLAGS.invocation_count_for_turbofan.set(20);
        V8_FLAGS.maglev.set(false);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        V8_FLAGS.invocation_count_for_turbofan.set(self.old_budget);
        self.zone.destroy();
        self.allocator.destroy();
    }

    #[inline]
    pub unsafe fn declare_callback(&self, name: Ptr<i8>, signature: Ptr<FunctionSig>, module: Ptr<i8>) {
        self.builder.add_import_function_sig(
            string_view::from_value(name),
            signature,
            string_view::from_value(module),
            false,
            ImportEncoding::Regular,
        );
    }

    #[inline]
    pub unsafe fn add_exported_function(&self, exported_func: Ptr<ExportedFunction>) {
        let func = self.builder.add_function(exported_func.signature);
        for wasm_type in rt::each(exported_func.locals.begin().__i, exported_func.locals.end().__i) {
            func.add_local(*wasm_type);
        }
        func.emit_code_str(exported_func.code.data(), exported_func.code.size() as u32);
        func.emit(EXPR_END);
        self.builder.add_export_import_export_kind_code(
            exported_func.name.to_basic_string_view(),
            EXTERNAL_FUNCTION,
            func.func_index(),
        );
    }

    /// Executes a test function that returns a value of type T.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_f64(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Ptr<f64>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        let result = ConvertJSValueF64::get(result_value, env.local()).to_checked();
        check_eq!(result, *expected_result, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_f32(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Ptr<f32>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        let result = ConvertJSValueF32::get(result_value, env.local()).to_checked();
        check_eq!(result, *expected_result, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_i32(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Ptr<i32>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        check!(check_type_i32(result_value), c"CheckType<T>(result_value)");
        let result = ConvertJSValueI32::get(result_value, env.local()).to_checked();
        check_eq!(result, *expected_result, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_ptrrtcvoid(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Ptr<Ptr<rt::c_void>>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        check!(check_type_ptrrtcvoid(result_value), c"CheckType<T>(result_value)");
        ConvertJSValuePtrrtcvoid::get(result_value, env.local()).to_checked_ptrrtcvoid();
        let _cmp = cmp_eq_impl_ptrrtcvoid(Ptr::null(), Ptr::null());
        rt::check!(_cmp, v8_fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn call_and_check_wasm_function_expected_result_string(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Ptr<Local<String>>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        check!(check_type_string(result_value), c"CheckType<T>(result_value)");
        let _cmp = cmp_eq_impl_local_2(result_value.p(), expected_result);
        rt::check!(_cmp, v8_fatal, c"result_value == expected_result");
    }

    /// Executes a test function that returns an externref.
    #[inline]
    pub unsafe fn call_and_check_wasm_gc_function(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, true);
        check!(result_value.is_object(), c"result_value->IsObject()");
    }

    /// Executes a test function that returns NaN.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_nan(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, false);
        check!(check_type(result_value), c"CheckType<double>(result_value)");
        let result = ConvertJSValueF64::get(result_value, env.local()).to_checked();
        check!(isnan_f64(result), c"std::isnan(result)");
    }

    /// Executes a test function that returns a BigInt.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_bigint(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        expected_result: Local<BigInt>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, false);
        check!(check_type_bigint(result_value), c"CheckType<v8::Local<v8::BigInt>>(result_value)");
        let result = ConvertJSValueBigInt::get(result_value, env.local()).to_checked();
        check_eq!(
            result.int64_value(Ptr::null()),
            expected_result.int64_value(Ptr::null()),
            c"result->Int64Value() == expected_result->Int64Value()"
        );
    }

    /// Executes a test function that returns void.
    #[inline]
    pub unsafe fn call_and_check_wasm_function(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let result_value =
            self.do_call_and_check_wasm_function(env, exported_function_name, args, test_lazy_deopt, false);
        // NaN
        rt::check!(
            if test_lazy_deopt { result_value.is_number() } else { result_value.is_undefined() },
            v8_fatal,
            c"test_lazy_deopt ? result_value->IsNumber() : result_value->IsUndefined()"
        );
    }

    /// Executes a test function that triggers eager deoptimization.
    #[inline]
    pub unsafe fn call_and_check_wasm_function_with_eager_deopt(
        &self,
        exported_function_name: Ptr<string>,
        arg: Ptr<string>,
        expected_result: Ptr<f32>,
        deopt_arg: Ptr<string>,
    ) -> f32 {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        let isolate = CcTest::isolate();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut js_code = rt::room!(string);
        {
            rt::object!(string, t = self.wasm_module_as_js_array());
            rt::object!(
                string,
                t_7 = add_str(
                    c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".p(),
                    t
                )
            );
            rt::object!(string, t_6 = add_string(t_7, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);function test(value) {  return %ObserveNode(instance.exports.".p()));
            rt::object!(string, t_5 = add_string_string_copy(t_6, exported_function_name));
            rt::object!(string, t_4 = add_string(t_5, c"(value));}%PrepareFunctionForOptimization(test);test(".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, arg));
            rt::object!(string, t_2 = add_string(t_3, c");%OptimizeFunctionOnNextCall(test);test(".p()));
            rt::object!(string, t_8 = add_string_string_copy(t_2, arg));
            add_string(js_code.p(), t_8, c");".p());
        }
        let _js_code = rt::guard(js_code.p());
        let mut result_value = self.compile_run_with_js_wasm_call_node_observer(js_code.p());
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        let result = ConvertJSValueF32::get(result_value, env.local()).to_checked();
        check_eq!(result, *expected_result, c"result == expected_result");
        let mut deopt_code = rt::room!(string);
        {
            rt::object!(string, t = add_str_copy(c"test(".p(), deopt_arg));
            add_string(deopt_code.p(), t, c");".p());
        }
        let _deopt_code = rt::guard(deopt_code.p());
        result_value = compile_run_str(deopt_code.c_str());
        check!(check_type(result_value), c"CheckType<T>(result_value)");
        ConvertJSValueF32::get(result_value, env.local()).to_checked()
    }

    /// Executes a test function that throws an exception.
    #[inline]
    pub unsafe fn call_and_check_exception_caught(&self, exported_function_name: Ptr<string>, arg: Local<Value>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        check!(
            Ptr::to(&mut (*env).deref().global().set(env.local(), Local::from_local(v8_str(c"arg".p())), arg))
                .from_just_move(),
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let isolate = CcTest::isolate();
        rt::object!(try_catch = TryCatch::construct(isolate));
        let mut js_code = rt::room!(string);
        {
            rt::object!(string, t = self.wasm_module_as_js_array());
            rt::object!(
                string,
                t_7 = add_str(
                    c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".p(),
                    t
                )
            );
            rt::object!(string, t_6 = add_string(t_7, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".p()));
            rt::object!(string, t_5 = add_string_string_copy(t_6, exported_function_name));
            rt::object!(string, t_4 = add_string(t_5, c" = instance.exports.".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, exported_function_name));
            rt::object!(string, t_2 = add_string(t_3, c";function test() {  return %ObserveNode(".p()));
            rt::object!(string, t_8 = add_string_string_copy(t_2, exported_function_name));
            add_string(js_code.p(), t_8, c"(arg));}%PrepareFunctionForOptimization(test);test();".p());
        }
        let _js_code = rt::guard(js_code.p());
        compile_run_str(js_code.c_str());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        try_catch.reset();
        self.compile_run_with_js_wasm_call_node_observer(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"%OptimizeFunctionOnNextCall(test); test();".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }

    /// Executes a test function with a try/catch.
    #[inline]
    pub unsafe fn call_and_check_with_try_catch(&self, exported_function_name: Ptr<string>, arg: Local<Value>) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        check!(
            Ptr::to(&mut (*env).deref().global().set(env.local(), Local::from_local(v8_str(c"arg".p())), arg))
                .from_just_move(),
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let mut js_code = rt::room!(string);
        {
            rt::object!(string, t = self.wasm_module_as_js_array());
            rt::object!(
                string,
                t_7 = add_str(
                    c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".p(),
                    t
                )
            );
            rt::object!(string, t_6 = add_string(t_7, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".p()));
            rt::object!(string, t_5 = add_string_string_copy(t_6, exported_function_name));
            rt::object!(string, t_4 = add_string(t_5, c" = instance.exports.".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, exported_function_name));
            rt::object!(string, t_2 = add_string(t_3, c";function test() {  try {    return %ObserveNode(".p()));
            rt::object!(string, t_8 = add_string_string_copy(t_2, exported_function_name));
            add_string(
                js_code.p(),
                t_8,
                c"(arg));  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();".p(),
            );
        }
        let _js_code = rt::guard(js_code.p());
        let result_value_interpreted = compile_run_str(js_code.c_str());
        check!(check_type_i32(result_value_interpreted), c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted = ConvertJSValueI32::get(result_value_interpreted, env.local()).to_checked();
        let result_value_compiled = compile_run_str(c"%OptimizeFunctionOnNextCall(test);test();".p());
        check!(check_type_i32(result_value_compiled), c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled = ConvertJSValueI32::get(result_value_compiled, env.local()).to_checked();
        check_eq!(result_interpreted, result_compiled, c"result_interpreted == result_compiled");
    }

    /// Executes a test function with a try/catch calling a Wasm function returning
    /// void.
    #[inline]
    pub unsafe fn call_and_check_with_try_catch_void(
        &self,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
    ) {
        rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                !Ptr::to(&mut (*env).deref().global().set(env.local(), Local::from_local(v8_str(({
                    to_string_usize(t.p().raw(), i);
                    add_str(t_2.p(), c"arg".p(), t.live());
                    t_2.live()
                }).c_str())), *args.index(i))).from_just_move()
            }, v8_fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        rt::object!(string, mut js_args = self.args_to_string(args.size()));
        let mut js_code = rt::room!(string);
        {
            rt::object!(string, t = self.wasm_module_as_js_array());
            rt::object!(
                string,
                t_2 = add_str(
                    c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".p(),
                    t
                )
            );
            rt::object!(string, t_10 = add_string(t_2, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".p()));
            rt::object!(string, t_9 = add_string_string_copy(t_10, exported_function_name));
            rt::object!(string, t_8 = add_string(t_9, c" = instance.exports.".p()));
            rt::object!(string, t_7 = add_string_string_copy(t_8, exported_function_name));
            rt::object!(string, t_6 = add_string(t_7, c";function test() {  try {    %ObserveNode(".p()));
            rt::object!(string, t_5 = add_string_string_copy(t_6, exported_function_name));
            rt::object!(string, t_4 = add_string(t_5, c"(".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, js_args.p()));
            add_string(
                js_code.p(),
                t_3,
                c"));    return 1;  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();".p(),
            );
        }
        let _js_code = rt::guard(js_code.p());
        let result_value_interpreted = compile_run_str(js_code.c_str());
        check!(check_type_i32(result_value_interpreted), c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted = ConvertJSValueI32::get(result_value_interpreted, env.local()).to_checked();
        let result_value_compiled = compile_run_str(c"%OptimizeFunctionOnNextCall(test);test();".p());
        check!(check_type_i32(result_value_compiled), c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled = ConvertJSValueI32::get(result_value_compiled, env.local()).to_checked();
        check_eq!(result_interpreted, result_compiled, c"result_interpreted == result_compiled");
    }

    #[inline]
    pub unsafe fn define_array(
        &self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> ModuleTypeIndex {
        self.builder.add_array_type(
            self.zone.make(ArrayType::new(element_type, mutability, SharedFlag::new(false))),
            is_final,
            supertype,
        )
    }

    /// Convert the code of a Wasm module into a string that represents the content
    /// of a JavaScript Uint8Array, that can be loaded with
    /// WebAssembly.Module(buf).
    #[inline]
    pub unsafe fn wasm_module_as_js_array(&self, ret: Ptr<string>) {
        let mut buffer = ZoneBuffer::new(self.zone.p(), ZoneBuffer::INITIAL_SIZE);
        self.builder.write_to(buffer.p());
        rt::object!(string_stream = stringstream::construct());
        print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"[".p());
        let mut it = buffer.begin();
        if it != buffer.end() {
            print___iom_t6(
                print_i8(
                    print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"0x".p()),
                    setfill(b'0' as i8),
                ),
                setw(2),
            )
            .shl_2(Some(hex_plain))
            .shl_i32(*it as i32)
            .shl_2(Some(dec_plain));
            it = it.add(1);
        }
        while it != buffer.end() {
            print___iom_t6(
                print_i8(
                    print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", 0x".p()),
                    setfill(b'0' as i8),
                ),
                setw(2),
            )
            .shl_2(Some(hex_plain))
            .shl_i32(*it as i32)
            .shl_2(Some(dec_plain));
            it = it.add(1);
        }
        print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"]".p());
        string_stream.str(ret);
    }

    #[inline]
    pub unsafe fn do_call_and_check_wasm_function(
        &self,
        env: Ptr<LocalContext>,
        exported_function_name: Ptr<string>,
        args: span<Local<Value>>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) -> Local<Value> {
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                !Ptr::to(&mut (*env).deref().global().set(env.local(), Local::from_local(v8_str(({
                    to_string_usize(t.p().raw(), i);
                    add_str(t_2.p(), c"arg".p(), t.live());
                    t_2.live()
                }).c_str())), *args.index(i))).from_just_move()
            }, v8_fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        let mut js_code = rt::room!(string);
        if test_lazy_deopt {
            rt::object!(string, t = self.wasm_module_as_js_array());
            self.get_js_test_code_with_lazy_deopt(
                js_code.p(),
                env,
                t,
                exported_function_name,
                args.size(),
                test_ref_deopt,
            );
        } else {
            rt::object!(string, t = self.wasm_module_as_js_array());
            self.get_js_test_code(js_code.p(), t, exported_function_name, args.size());
        }
        let _js_code = rt::guard(js_code.p());
        self.compile_run_with_js_wasm_call_node_observer(js_code.p())
    }

    #[inline]
    pub unsafe fn compile_run_with_js_wasm_call_node_observer(&self, js_code: Ptr<string>) -> Local<Value> {
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        let test_mode = self.test_mode;
        rt::object!(js_wasm_call_observer = ModificationObserver::construct(Ptr::to(&mut rt::scoped::<function<*const __policy_storage, *const Node>>(rt::function!(|node: Ptr<Node>| {
            let _cmp = matches!(node.opcode(), IrOpcodeValue::JSCall);
            rt::check!(_cmp, v8_fatal, c"compiler::IrOpcode::kJSCall == node->opcode()");
        })).0), Ptr::to(&mut rt::scoped::<function_4<*const Node, *const ObservableNodeState, i32>>(rt::function!(move |node: Ptr<Node>, old_state: Ptr<ObservableNodeState>| -> NodeObserverObservation {
            if old_state.opcode() as i32 != node.opcode() as i32 {
                let _cmp = cmp_eq_impl_9(IrOpcodeValue::JSCall, old_state.opcode());
                rt::check!(_cmp, v8_fatal, c"compiler::IrOpcode::kJSCall == old_state.opcode()");
                // JS-to-Wasm inlining is disabled when targeting 32 bits if the
                // Wasm function signature contains an I64.
                check_eq!((if matches!(test_mode, TestMode::JSToWasmInliningEnabled) { IrOpcodeValue::JSWasmCall } else { IrOpcodeValue::Call }), node.opcode(), c"test_mode == kJSToWasmInliningEnabled ? compiler::IrOpcode::kJSWasmCall : compiler::IrOpcode::kCall == node->opcode()");
                return NodeObserverObservation::Stop;
            }
            NodeObserverObservation::Continue
        })).0)));
        let _scope = rt::scoped(ObserveNodeScope::new(CcTest::i_isolate(), js_wasm_call_observer.cast()));
        compile_run_str(js_code.c_str())
    }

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
        &self,
        ret: Ptr<string>,
        wasm_module: Ptr<string>,
        wasm_exported_function_name: Ptr<string>,
        arity: usize,
    ) {
        rt::object!(string, mut js_args = self.args_to_string(arity));
        rt::object!(
            string,
            t = add_str_copy(
                c"const importObj = {  env: { callback : function(num) {} }};let buf = new Uint8Array(".p(),
                wasm_module
            )
        );
        rt::object!(string, t_12 = add_string(t, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".p()));
        rt::object!(string, t_11 = add_string_string_copy(t_12, wasm_exported_function_name));
        rt::object!(string, t_10 = add_string(t_11, c" = instance.exports.".p()));
        rt::object!(string, t_9 = add_string_string_copy(t_10, wasm_exported_function_name));
        rt::object!(string, t_8 = add_string(t_9, c";function test() {  let result = %ObserveNode(".p()));
        rt::object!(string, t_7 = add_string_string_copy(t_8, wasm_exported_function_name));
        rt::object!(string, t_6 = add_string(t_7, c"(".p()));
        rt::object!(string, t_5 = add_string_string_copy(t_6, js_args.p()));
        rt::object!(
            string,
            t_4 = add_string(t_5, c"));  return result;}%PrepareFunctionForOptimization(test);test(".p())
        );
        rt::object!(string, t_3 = add_string_string_copy(t_4, js_args.p()));
        rt::object!(string, t_2 = add_string(t_3, c");%OptimizeFunctionOnNextCall(test);test(".p()));
        rt::object!(string, t_13 = add_string_string_copy(t_2, js_args.p()));
        add_string(ret, t_13, c");".p());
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
        &self,
        ret: Ptr<string>,
        env: Ptr<LocalContext>,
        wasm_module: Ptr<string>,
        wasm_exported_function_name: Ptr<string>,
        arity: usize,
        test_ref_deopt: bool,
    ) {
        rt::dcheck!(arity <= 1);
        let mut bigint_arg = false;
        if arity == 1 {
            let arg0 = Ptr::to(&mut (*env).deref().global().get(env.local(), Local::from_local(v8_str(c"arg0".p()))))
                .to_local_checked();
            bigint_arg = arg0.is_bigint();
        }
        rt::object!(string, mut js_args = self.args_to_string(arity));
        {
            rt::object!(string, t = add_str_copy(c"const importObj = {  env: {    callback : function(num) {      n = 1;  b = 1;    }  }};let buf = new Uint8Array(".p(), wasm_module));
            rt::object!(string, t_8 = add_string(t, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".p()));
            rt::object!(string, t_7 = add_string_string_copy(t_8, wasm_exported_function_name));
            rt::object!(string, t_6 = add_string(t_7, c" = instance.exports.".p()));
            rt::object!(string, t_5 = add_string_string_copy(t_6, wasm_exported_function_name));
            rt::object!(string, t_4 = add_string(t_5, c";var b = 0;var n = 0;function test(".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_4, js_args.p()));
            rt::object!(string, t_2 = add_string(t_3, c") {  var result = 0;  for (let i = 0; i < ".p()));
            rt::temp!(t_9, string);
            rt::object!(
                string,
                t_10 = add_string_string(t_2, {
                    to_string(t_9.p().raw(), DEOPT_LOOP_COUNT);
                    t_9.live()
                })
            );
            add_string(ret, t_10, c" + 5; i++) {".p());
        }
        let _code = rt::guard(ret);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            ret.add_assign({
                if bigint_arg {
                    add_str_copy(t.p(), c"    result = %ObserveNode(".p(), wasm_exported_function_name);
                    add_string(t_2.p(), t.live(), c"(".p());
                    add_string_string_copy(t_3.p(), t_2.live(), js_args.p());
                    add_string(t_10.p(), t_3.live(), c" + BigInt(b))) + BigInt(n);".p());
                } else if test_ref_deopt {
                    add_str_copy(t_4.p(), c"    result = %ObserveNode(".p(), wasm_exported_function_name);
                    add_string(t_5.p(), t_4.live(), c"(".p());
                    add_string_string_copy(t_6.p(), t_5.live(), js_args.p());
                    add_string(t_10.p(), t_6.live(), c" + b));".p());
                } else {
                    add_str_copy(t_7.p(), c"    result = %ObserveNode(".p(), wasm_exported_function_name);
                    add_string(t_8.p(), t_7.live(), c"(".p());
                    add_string_string_copy(t_9.p(), t_8.live(), js_args.p());
                    add_string(t_10.p(), t_9.live(), c" + b)) + n;".p());
                }
                t_10.live()
            });
        }
        {
            rt::object!(
                string,
                t = add_str_copy(c"  }  return result;}%PrepareFunctionForOptimization(test);test(".p(), js_args.p())
            );
            rt::object!(string, t_2 = add_string(t, c");%OptimizeFunctionOnNextCall(test);test(".p()));
            rt::object!(string, t_3 = add_string_string_copy(t_2, js_args.p()));
            rt::object!(string, t_4 = add_string(t_3, c");".p()));
            ret.add_assign(t_4);
        }
        core::mem::forget(_code);
    }

    /// Format a string that represents the set of arguments passed to a test
    /// function, in the form 'arg0, arg1, ..., argN-1'.
    /// The value of these args is set by get_js_test_code_with_lazy_deopt.
    #[inline]
    pub unsafe fn args_to_string(&self, ret: Ptr<string>, arity: usize) {
        rt::object!(string_stream = stringstream::construct());
        for i in 0..arity {
            if i > 0 {
                print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", ".p());
            }
            print_str(string_stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"arg".p())
                .shl_usize(i);
        }
        string_stream.str(ret);
    }
}

impl rt::Destroy for FastJSWasmCallTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJSWasmCallTester) { FastJSWasmCallTester::destroy(&*this) }
}

pub unsafe fn test_test_fast_js_wasm_call_nop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_NOP.p());
    tester.call_and_check_wasm_function(
        Ptr::to(&mut rt::scoped(string::with_value(c"nop".p(), rt::zeroed!(allocator<i8>))).0),
        span::new(),
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_nop() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP.p().construct(
        Some(test_test_fast_js_wasm_call_nop),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Nop".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NOP.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I32_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"i32_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut (42 * 42)),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG.p().construct(
        Some(test_test_fast_js_wasm_call_i32_arg),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I32Arg".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg_not_smi() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_ADD.p());
    let mut args = to_array_2::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_number(v8_num(2147483647.0)),
        Local::<Value>::from_local_integer(v8_int(1)),
    ]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"add".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut i32::MIN),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg_not_smi() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI.p().construct(
        Some(test_test_fast_js_wasm_call_i32_arg_not_smi),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I32ArgNotSmi".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_NOT_SMI.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f32_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_F32_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_f32(
        Ptr::to(&mut rt::scoped(string::with_value(c"f32_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut ((42.0f64 * 42.0) as f32)),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f32_arg() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG.p().construct(
        Some(test_test_fast_js_wasm_call_f32_arg),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_F32Arg".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f64_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_F64_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_f64(
        Ptr::to(&mut rt::scoped(string::with_value(c"f64_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut (42.0 * 42.0)),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f64_arg() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG.p().construct(
        Some(test_test_fast_js_wasm_call_f64_arg),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_F64Arg".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i64_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I64_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_bigint(v8_bigint(1234567890))]));
    tester.call_and_check_wasm_function_bigint(
        Ptr::to(&mut rt::scoped(string::with_value(c"i64_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        v8_bigint((1234567890i64 * 1234567890) as isize),
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_arg() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG.p().construct(
        Some(test_test_fast_js_wasm_call_i64_arg),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I64Arg".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i64_negative_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I64_ADD.p());
    let mut args = to_array_2::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_bigint(v8_bigint(1)),
        Local::<Value>::from_local_bigint(v8_bigint(-2)),
    ]));
    tester.call_and_check_wasm_function_bigint(
        Ptr::to(&mut rt::scoped(string::with_value(c"i64_add".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        v8_bigint(-1),
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_negative_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_i64_negative_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I64NegativeResult".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_NEGATIVE_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_externref_null_arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_EXTERNREF_NULL_ID.p());
    let v8_null = null(CcTest::isolate());
    let mut args1 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_primitive(v8_null)]));
    tester.call_and_check_wasm_function_expected_result_ptrrtcvoid(
        Ptr::to(&mut rt::scoped(string::with_value(c"externref_null_id".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args1.p()),
        Ptr::to(&mut Ptr::null()),
        false,
        false,
    );
    let mut args2 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"externref_null_id".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args2.p()),
        Ptr::to(&mut 42),
        false,
        false,
    );
    let mut args3 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_bigint(v8_bigint(42))]));
    tester.call_and_check_wasm_function_bigint(
        Ptr::to(&mut rt::scoped(string::with_value(c"externref_null_id".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args3.p()),
        v8_bigint(42),
        false,
    );
    let str_ = v8_str(c"test".p());
    let mut args4 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local(str_)]));
    tester.call_and_check_wasm_function_expected_result_string(
        Ptr::to(&mut rt::scoped(string::with_value(c"externref_null_id".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args4.p()),
        str_.p(),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_externref_null_arg() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG.p().construct(
        Some(test_test_fast_js_wasm_call_externref_null_arg),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_ExternrefNullArg".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EXTERNREF_NULL_ARG.p());
}

pub unsafe fn test_test_fast_js_wasm_call_multiple_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_SUM10.p());
    let mut args = array::to_array(Ptr::to(&mut [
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
    ]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum10".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut 55),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_multiple_args() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS.p().construct(
        Some(test_test_fast_js_wasm_call_multiple_args),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_MultipleArgs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MULTIPLE_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mixed_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_SUM_MIXED.p());
    let mut args = to_array_4::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_bigint(v8_bigint(0x80000000)),
        Local::<Value>::from_local_number(v8_num(42.0)),
        Local::<Value>::from_local_number(v8_num(0.5)),
    ]));
    tester.call_and_check_wasm_function_expected_result_f64(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum_mixed".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut ((1u32 + 0x80000000 + 42) as f64 + 0.5)),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mixed_args() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS.p().construct(
        Some(test_test_fast_js_wasm_call_mixed_args),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_MixedArgs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mistyped_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I32_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local(v8_str(c"test".p()))]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"i32_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut 0),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mistyped_args() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS.p().construct(
        Some(test_test_fast_js_wasm_call_mistyped_args),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_MistypedArgs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISTYPED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mixed_mistyped_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_SUM_MIXED.p());
    let mut args = to_array_4::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local(v8_str(c"alpha".p())),
        Local::<Value>::from_local_bigint(v8_bigint(0x80000000)),
        Local::<Value>::from_local(v8_str(c"beta".p())),
        Local::<Value>::from_local(v8_str(c"gamma".p())),
    ]));
    tester.call_and_check_wasm_function_nan(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum_mixed".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mixed_mistyped_args() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS.p().construct(
        Some(test_test_fast_js_wasm_call_mixed_mistyped_args),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_MixedMistypedArgs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MIXED_MISTYPED_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_no_args() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_NO_ARGS.p());
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"no_args".p(), rt::zeroed!(allocator<i8>))).0),
        span::new(),
        Ptr::to(&mut 42),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_no_args() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS.p().construct(
        Some(test_test_fast_js_wasm_call_no_args),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_NoArgs".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_ARGS.p());
}

pub unsafe fn test_test_fast_js_wasm_call_no_return_types() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_VOID_SQUARE.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function(
        Ptr::to(&mut rt::scoped(string::with_value(c"void_square".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_no_return_types() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES.p().construct(
        Some(test_test_fast_js_wasm_call_no_return_types),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_NoReturnTypes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_NO_RETURN_TYPES.p());
}

pub unsafe fn test_test_fast_js_wasm_call_mismatched_arity() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_SUM3.p());
    let mut args1 = to_array_2::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_number(v8_num(2.0)),
    ]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum3".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args1.p()),
        Ptr::to(&mut 3),
        false,
        false,
    );
    let mut args2 = to_array_6::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_number(v8_num(1.0)),
        Local::<Value>::from_local_number(v8_num(2.0)),
        Local::<Value>::from_local_number(v8_num(3.0)),
        Local::<Value>::from_local_number(v8_num(4.0)),
        Local::<Value>::from_local_number(v8_num(5.0)),
        Local::<Value>::from_local_number(v8_num(6.0)),
    ]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum3".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args2.p()),
        Ptr::to(&mut 6),
        false,
        false,
    );
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"sum3".p(), rt::zeroed!(allocator<i8>))).0),
        span::new(),
        Ptr::to(&mut 0),
        false,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_mismatched_arity() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY.p().construct(
        Some(test_test_fast_js_wasm_call_mismatched_arity),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_MismatchedArity".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_MISMATCHED_ARITY.p());
}

// Lazy deoptimization tests

// Lazy deoptimization tests

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_ref_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    let type_index = tester.define_array(WASM_I32.to_value_type(), true, NO_SUPER_TYPE, false);
    let ref_type = WASM_EXTERN_REF.to_value_type();
    if TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES_GUARD.begin() {
        *TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES.start().m() = [ref_type, WASM_I32.to_value_type()];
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
        *K_REF_DEOPT.p().m() = ExportedFunction {
            name: string::with_value(c"ref_deopt".p(), rt::zeroed!(allocator<i8>)),
            signature: SIG_Q_I.p(),
            locals: vector::from_initializer_list(initializer_list::of(&[WASM_I32.to_value_type()])),
            code: vector::from_initializer_list(initializer_list::of(&[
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
                0,
                0,
                EXPR_I32_CONST as u8,
                1 & (1u8 << 7).wrapping_sub(1),
                EXPR_I32_ADD as u8,
                EXPR_LOCAL_TEE as u8,
                1,
                load_store_opcode_of(MachineType::Int32(), true) as u8,
                0,
                0,
                EXPR_BLOCK as u8,
                VOID_CODE,
                EXPR_LOCAL_GET as u8,
                1,
                EXPR_I32_CONST as u8,
                ((DEOPT_LOOP_COUNT & ((1 << 7) - 1)) | 0x80) as u8,
                (((DEOPT_LOOP_COUNT >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((DEOPT_LOOP_COUNT >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((DEOPT_LOOP_COUNT >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((DEOPT_LOOP_COUNT >> 28) & ((1 << 7) - 1)) as u8,
                EXPR_I32_NE as u8,
                EXPR_BR_IF as u8,
                0,
                EXPR_LOCAL_GET as u8,
                0,
                EXPR_CALL_FUNCTION as u8,
                0,
                EXPR_DROP as u8,
                EXPR_END as u8,
                EXPR_LOCAL_GET as u8,
                0,
                GC_PREFIX as u8,
                EXPR_ARRAY_NEW_DEFAULT as u8,
                to_byte_module_type_index(type_index),
                GC_PREFIX as u8,
                EXPR_EXTERN_CONVERT_ANY as u8,
            ])),
        };
        rt::at_exit!(K_REF_DEOPT.p());
        K_REF_DEOPT_GUARD.end();
    }
    tester.declare_callback(c"callback".p(), SIG_Q_I.p(), c"env".p());
    tester.add_exported_function(K_REF_DEOPT.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_gc_function(
        Ptr::to(&mut rt::scoped(string::with_value(c"ref_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        true,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_ref_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_ref_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_RefResult".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT.p());
}

pub static TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES: rt::Late<[ValueType; 2]> = rt::Late::zeroed();

pub static TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SIG_Q_I: rt::Global<FunctionSig> = rt::Global::new(FunctionSig {
    return_count: 1,
    parameter_count: 1,
    reps: TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_REF_RESULT_TYPES.p().cast(),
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
    tester.declare_callback(c"callback".p(), TestSignatures::v_d(), c"env".p());
    tester.add_exported_function(K_I32_SQUARE_DEOPT.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_i32(
        Ptr::to(&mut rt::scoped(string::with_value(c"i32_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut (43 * 43 + 1)),
        true,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_i32_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_i32_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_I32Result".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I32_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_i64_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.declare_callback(c"callback".p(), TestSignatures::v_d(), c"env".p());
    tester.add_exported_function(K_I64_SQUARE_DEOPT.p());
    let mut args1 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_bigint(v8_bigint(42))]));
    tester.call_and_check_wasm_function_bigint(
        Ptr::to(&mut rt::scoped(string::with_value(c"i64_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args1.p()),
        v8_bigint((43i32 * 43 + 1) as isize),
        true,
    );
    // This test would fail if the result was converted into a HeapNumber through
    // a double, losing precision.
    let mut args2 = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_bigint(v8_bigint(1234567890))]));
    tester.call_and_check_wasm_function_bigint(
        Ptr::to(&mut rt::scoped(string::with_value(c"i64_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args2.p()),
        /* (1234567890 + 1)*(1234567890 + 1)+1 */ v8_bigint(1524157877488187882),
        true,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_i64_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_i64_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_I64Result".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_I64_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_f32_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.declare_callback(c"callback".p(), TestSignatures::v_d(), c"env".p());
    tester.add_exported_function(K_F32_SQUARE_DEOPT.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_f32(
        Ptr::to(&mut rt::scoped(string::with_value(c"f32_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut ((43i32 * 43 + 1) as f32)),
        true,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_f32_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_f32_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_F32Result".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F32_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_f64_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.declare_callback(c"callback".p(), TestSignatures::v_d(), c"env".p());
    tester.add_exported_function(K_F64_SQUARE_DEOPT.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function_expected_result_f32(
        Ptr::to(&mut rt::scoped(string::with_value(c"f64_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        Ptr::to(&mut ((43i32 * 43 + 1) as f32)),
        true,
        false,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_f64_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_f64_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_F64Result".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_F64_RESULT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_lazy_deopt_void_result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.declare_callback(c"callback".p(), TestSignatures::v_d(), c"env".p());
    tester.add_exported_function(K_VOID_SQUARE_DEOPT.p());
    let mut args = to_array::<Local<Value>>(Ptr::to(&mut [Local::<Value>::from_local_number(v8_num(42.0))]));
    tester.call_and_check_wasm_function(
        Ptr::to(&mut rt::scoped(string::with_value(c"void_square_deopt".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
        true,
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_lazy_deopt_void_result() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT.p().construct(
        Some(test_test_fast_js_wasm_call_lazy_deopt_void_result),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_LazyDeopt_VoidResult".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_LAZY_DEOPT_VOID_RESULT.p());
}

// Eager deoptimization tests

// Eager deoptimization tests

pub unsafe fn test_test_fast_js_wasm_call_eager_deopt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_F32_SQUARE.p());
    let result_after_deopt = tester.call_and_check_wasm_function_with_eager_deopt(
        Ptr::to(&mut rt::scoped(string::with_value(c"f32_square".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"42".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut ((42.0f64 * 42.0) as f32)),
        Ptr::to(&mut rt::scoped(string::with_value(c"{x:1,y:2}".p(), rt::zeroed!(allocator<i8>))).0),
    );
    check!(isnan(result_after_deopt), c"std::isnan(result_after_deopt)");
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_eager_deopt() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT.p().construct(
        Some(test_test_fast_js_wasm_call_eager_deopt),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_EagerDeopt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_EAGER_DEOPT.p());
}

// Exception handling tests

// Exception handling tests

pub unsafe fn test_test_fast_js_wasm_call_unreachable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_UNREACHABLE.p());
    tester.call_and_check_with_try_catch_void(
        Ptr::to(&mut rt::scoped(string::with_value(c"unreachable".p(), rt::zeroed!(allocator<i8>))).0),
        span::new(),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_unreachable() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE.p().construct(
        Some(test_test_fast_js_wasm_call_unreachable),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Unreachable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_UNREACHABLE.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_i32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_LOAD_I32.p());
    tester.call_and_check_with_try_catch(
        Ptr::to(&mut rt::scoped(string::with_value(c"load_i32".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_integer(v8_int(0x7fffffff)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_i32() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32.p().construct(
        Some(test_test_fast_js_wasm_call_trap_i32),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Trap_i32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I32.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_i64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_LOAD_I64.p());
    tester.call_and_check_with_try_catch(
        Ptr::to(&mut rt::scoped(string::with_value(c"load_i64".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_bigint(v8_bigint(0x7fffffff)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_i64() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64.p().construct(
        Some(test_test_fast_js_wasm_call_trap_i64),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Trap_i64".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_I64.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_f32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_LOAD_F32.p());
    tester.call_and_check_with_try_catch(
        Ptr::to(&mut rt::scoped(string::with_value(c"load_f32".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_number(v8_num(2147483647.0)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_f32() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32.p().construct(
        Some(test_test_fast_js_wasm_call_trap_f32),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Trap_f32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F32.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_f64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_LOAD_F64.p());
    tester.call_and_check_with_try_catch(
        Ptr::to(&mut rt::scoped(string::with_value(c"load_f64".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_number(v8_num(2147483647.0)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_f64() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64.p().construct(
        Some(test_test_fast_js_wasm_call_trap_f64),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Trap_f64".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_F64.p());
}

pub unsafe fn test_test_fast_js_wasm_call_trap_void() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_STORE_I32.p());
    let mut args = to_array_2::<Local<Value>>(Ptr::to(&mut [
        Local::<Value>::from_local_integer(v8_int(0x7fffffff)),
        Local::<Value>::from_local_integer(v8_int(42)),
    ]));
    tester.call_and_check_with_try_catch_void(
        Ptr::to(&mut rt::scoped(string::with_value(c"store_i32".p(), rt::zeroed!(allocator<i8>))).0),
        span::from_array_mut(args.p()),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_trap_void() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID.p().construct(
        Some(test_test_fast_js_wasm_call_trap_void),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_Trap_void".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_TRAP_VOID.p());
}

// BigInt

// BigInt

pub unsafe fn test_test_fast_js_wasm_call_i64_arg_expects_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I64_SQUARE.p());
    tester.call_and_check_exception_caught(
        Ptr::to(&mut rt::scoped(string::with_value(c"i64_square".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_integer(v8_int(42)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i64_arg_expects_bigint() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT.p().construct(
        Some(test_test_fast_js_wasm_call_i64_arg_expects_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I64ArgExpectsBigInt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I64_ARG_EXPECTS_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_F32_SQUARE.p());
    tester.call_and_check_exception_caught(
        Ptr::to(&mut rt::scoped(string::with_value(c"f32_square".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_bigint(v8_bigint(42)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT.p().construct(
        Some(test_test_fast_js_wasm_call_f32_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_F32ArgDoesntExpectBigInt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F32_ARG_DOESNT_EXPECT_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_F64_SQUARE.p());
    tester.call_and_check_exception_caught(
        Ptr::to(&mut rt::scoped(string::with_value(c"f64_square".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_bigint(v8_bigint(42)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT.p().construct(
        Some(test_test_fast_js_wasm_call_f64_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_F64ArgDoesntExpectBigInt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_F64_ARG_DOESNT_EXPECT_BIGINT.p());
}

pub unsafe fn test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::object!(tester = FastJSWasmCallTester::construct());
    tester.add_exported_function(K_I32_SQUARE.p());
    tester.call_and_check_exception_caught(
        Ptr::to(&mut rt::scoped(string::with_value(c"i32_square".p(), rt::zeroed!(allocator<i8>))).0),
        Local::from_local_bigint(v8_bigint(42)),
    );
}

pub static REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint() {
    REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT.p().construct(
        Some(test_test_fast_js_wasm_call_i32_arg_doesnt_expect_bigint),
        c"../../test/cctest/test-js-to-wasm.cc".p(),
        c"TestFastJSWasmCall_I32ArgDoesntExpectBigInt".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FAST_JS_WASM_CALL_I32_ARG_DOESNT_EXPECT_BIGINT.p());
}
