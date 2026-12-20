// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-js-to-wasm.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_exception::TryCatch;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{BigInt, Integer, Null, Number, Primitive, String_};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __Cr_function_fn_83bf0, __policy_storage};
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_JsType, vector_ValueType};
use crate::lib::array::{
    __Cr_to_array_T_584_52ebd, __Cr_to_array_T_584_5f021, __Cr_to_array_T_584_998ed, __Cr_to_array_T_584_b10eb,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{op_shl_char_traits_i8, op_shl_i8_char_traits_i8, setfill_i8, setw};
use crate::lib::ios::{dec, hex};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::lib::string_view::basic_string_view;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_T_T_424_8b9dd,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{
    NodeObserver, NodeObserver_Observation, ObservableNodeState, node_observer_observation,
};
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType, ValueTypeBase, kNoSuperType, kWasmExternRef, kWasmI32};
use crate::src::wasm::wasm_constants::{kExternalFunction, kVoidCode};
use crate::src::wasm::wasm_module_builder::{
    WasmFunctionBuilder, WasmModuleBuilder, ZoneBuffer, wasm_module_builder_import_encoding,
};
use crate::src::wasm::wasm_opcodes::{
    kExprArrayNewDefault, kExprBlock, kExprBrIf, kExprCallFunction, kExprDrop, kExprEnd, kExprExternConvertAny,
    kExprF32Mul, kExprF32SConvertI32, kExprF64Add, kExprF64ConvertF32, kExprF64Mul, kExprF64SConvertI32,
    kExprF64SConvertI64, kExprF64UConvertI32, kExprF64UConvertI64, kExprI32Add, kExprI32Const, kExprI32ConvertI64,
    kExprI32Mul, kExprI32Ne, kExprI32SConvertF32, kExprI32SConvertF64, kExprI64Add, kExprI64Mul, kExprI64SConvertI32,
    kExprLocalGet, kExprLocalTee, kExprNop, kExprUnreachable, kGCPrefix,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::cctest::cctest::{CcTest, CompileRun, LocalContext, v8_bigint, v8_int, v8_num, v8_str};
use crate::test_::cctest::copies::lib::array::to_array_Local_Value_10;
use crate::test_::cctest::copies::src::base::logging::{CmpEQImpl_Value_i16, CmpEQImpl_mutrtcvoid_mutrtcvoid};
use crate::test_::cctest::test_api::{
    ConvertJSValue_BigInt, ConvertJSValue_f32, ConvertJSValue_f64, ConvertJSValue_i32, ConvertJSValue_mutrtcvoid,
};
use crate::test_::common::copies::src::base::logging::{CmpEQImpl_f32_f32, CmpEQImpl_f64_f64};
use crate::test_::common::node_observer_tester::{ModificationObserver, ObserveNodeScope};
use crate::test_::common::wasm::test_signatures::TestSignatures;
use crate::test_::common::wasm::wasm_macro_gen::{LoadStoreOpcodeOf, ToByte_ModuleTypeIndex};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};
use rt::offset_of;

pub const kDeoptLoopCount: i32 = 1000;

/// Validates the type of the result returned by a test function.
pub unsafe fn CheckType(result: Local<Value>) -> bool { Value::IsNumber(Local::<Value>::op_arrow(&raw const result)) }

pub unsafe fn CheckType_void(result: Local<Value>) -> bool {
    Value::IsUndefined(Local::<Value>::op_arrow(&raw const result))
}

pub unsafe fn CheckType_i32(result: Local<Value>) -> bool {
    Value::IsInt32(Local::<Value>::op_arrow(&raw const result))
}

pub unsafe fn CheckType_isize(result: Local<Value>) -> bool {
    Value::IsBigInt(Local::<Value>::op_arrow(&raw const result))
}

pub unsafe fn CheckType_Local_BigInt(result: Local<Value>) -> bool {
    Value::IsBigInt(Local::<Value>::op_arrow(&raw const result))
}

pub unsafe fn CheckType_Local_String_(result: Local<Value>) -> bool {
    Value::IsString(Local::<Value>::op_arrow(&raw const result))
}

pub unsafe fn CheckType_mutrtcvoid(result: Local<Value>) -> bool {
    Value::IsNull(Local::<Value>::op_arrow(&raw const result))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExportedFunction {
    pub name: basic_string<i8>,
    pub signature: *const Signature<ValueType>,
    pub locals: vector_ValueType,
    pub code: vector_JsType,
}

impl rt::Destroy for ExportedFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExportedFunction) { ExportedFunction::dtor(this) }
}

impl ExportedFunction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).code);
        vector_ValueType::__Cr_dtor_6810b(&raw mut (*this).locals);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name);
    }
}

pub static k_nop: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_nop() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_nop.p()).name, c"nop".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_nop.p()).signature = TestSignatures::v_v();
    (*k_nop.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_nop.p()).code,
        initializer_list::<u8> { __begin_: &[kExprNop as u8] as *const [u8; 1] as *const u8, __size_: 1 },
    );
    rt::at_exit!(k_nop.p());
}

pub static k_unreachable: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_unreachable() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_unreachable.p()).name, c"unreachable".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_unreachable.p()).signature = TestSignatures::v_v();
    (*k_unreachable.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_unreachable.p()).code,
        initializer_list::<u8> { __begin_: &[kExprUnreachable as u8] as *const [u8; 1] as *const u8, __size_: 1 },
    );
    rt::at_exit!(k_unreachable.p());
}

pub static k_i32_square: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i32_square() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_i32_square.p()).name, c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_i32_square.p()).signature = TestSignatures::i_i();
    (*k_i32_square.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_i32_square.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 0, kExprI32Mul as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_i32_square.p());
}

pub static k_i64_square: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_square() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_i64_square.p()).name, c"i64_square".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_i64_square.p()).signature = TestSignatures::l_l();
    (*k_i64_square.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_i64_square.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 0, kExprI64Mul as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_i64_square.p());
}

pub static k_externref_null_id: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_externref_null_id() {
    <basic_string<i8>>::ctor_0(
        &raw mut (*k_externref_null_id.p()).name,
        c"externref_null_id".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    (*k_externref_null_id.p()).signature = TestSignatures::a_a();
    (*k_externref_null_id.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_externref_null_id.p()).code,
        initializer_list::<u8> { __begin_: &[kExprLocalGet as u8, 0] as *const [u8; 2] as *const u8, __size_: 2 },
    );
    rt::at_exit!(k_externref_null_id.p());
}

pub static k_f32_square: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f32_square() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_f32_square.p()).name, c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_f32_square.p()).signature = TestSignatures::f_f();
    (*k_f32_square.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_f32_square.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 0, kExprF32Mul as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_f32_square.p());
}

pub static k_f64_square: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f64_square() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_f64_square.p()).name, c"f64_square".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_f64_square.p()).signature = TestSignatures::d_d();
    (*k_f64_square.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_f64_square.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 0, kExprF64Mul as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_f64_square.p());
}

pub static k_void_square: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_void_square() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_void_square.p()).name, c"void_square".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_void_square.p()).signature = TestSignatures::v_i();
    (*k_void_square.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_void_square.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 0, kExprI32Mul as u8, kExprDrop as u8]
                as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    rt::at_exit!(k_void_square.p());
}

pub static k_add: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_add() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_add.p()).name, c"add".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_add.p()).signature = TestSignatures::i_ii();
    (*k_add.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_add.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI32Add as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_add.p());
}

pub static k_i64_add: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_add() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_i64_add.p()).name, c"i64_add".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_i64_add.p()).signature = TestSignatures::l_ll();
    (*k_i64_add.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_i64_add.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprI64Add as u8] as *const [u8; 5]
                as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_i64_add.p());
}

pub static k_sum3: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum3() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_sum3.p()).name, c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_sum3.p()).signature = TestSignatures::i_iii();
    (*k_sum3.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_sum3.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                kExprLocalGet as u8,
                2,
                kExprI32Add as u8,
                kExprI32Add as u8,
            ] as *const [u8; 8] as *const u8,
            __size_: 8,
        },
    );
    rt::at_exit!(k_sum3.p());
}

pub static k_no_args: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_no_args() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_no_args.p()).name, c"no_args".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_no_args.p()).signature = TestSignatures::i_v();
    (*k_no_args.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_no_args.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprI32Const as u8,
                (42 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                (((42i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                (((42i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                ((42i32 >> 28) & ((1 << 7) - 1)) as u8,
            ] as *const [u8; 6] as *const u8,
            __size_: 6,
        },
    );
    rt::at_exit!(k_no_args.p());
}

pub static k_load_i32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i32() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_load_i32.p()).name, c"load_i32".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_load_i32.p()).signature = TestSignatures::i_i();
    (*k_load_i32.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_load_i32.p()).code,
        initializer_list::<u8> {
            __begin_: &[kExprLocalGet as u8, 0, LoadStoreOpcodeOf(MachineType::Int32(), false) as u8, 0, 0]
                as *const [u8; 5] as *const u8,
            __size_: 5,
        },
    );
    rt::at_exit!(k_load_i32.p());
}

pub static k_load_i64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_i64() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_load_i64.p()).name, c"load_i64".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_load_i64.p()).signature = TestSignatures::l_l();
    (*k_load_i64.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_load_i64.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprI32ConvertI64 as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprI64SConvertI32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    rt::at_exit!(k_load_i64.p());
}

pub static k_load_f32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f32() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_load_f32.p()).name, c"load_f32".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_load_f32.p()).signature = TestSignatures::f_f();
    (*k_load_f32.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_load_f32.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprI32SConvertF32 as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprF32SConvertI32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    rt::at_exit!(k_load_f32.p());
}

pub static k_load_f64: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_load_f64() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_load_f64.p()).name, c"load_f64".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_load_f64.p()).signature = TestSignatures::d_d();
    (*k_load_f64.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_load_f64.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprI32SConvertF64 as u8,
                LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                0,
                0,
                kExprF64SConvertI32 as u8,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    rt::at_exit!(k_load_f64.p());
}

pub static k_store_i32: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_store_i32() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_store_i32.p()).name, c"store_i32".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_store_i32.p()).signature = TestSignatures::v_ii();
    (*k_store_i32.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_store_i32.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0,
                kExprLocalGet as u8,
                1,
                LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                0,
                0,
            ] as *const [u8; 7] as *const u8,
            __size_: 7,
        },
    );
    rt::at_exit!(k_store_i32.p());
}

/// int32_t test(int32_t v0, int32_t v1, int32_t v2, int32_t v3, int32_t v4,
///              int32_t v5, int32_t v6, int32_t v7, int32_t v8, int32_t v9) {
///   return v0 + v1 + v2 + v3 + v4 + v5 + v6 + v7 + v8 + v9;
/// }
pub static kIntTypes11: rt::Const<[ValueType; 11]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static i_iiiiiiiiii: rt::Global<Signature<ValueType>> = rt::Global::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 10,
    reps_: kIntTypes11.p() as *const ValueType,
});

pub static k_sum10: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum10() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_sum10.p()).name, c"sum10".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_sum10.p()).signature = i_iiiiiiiiii.p();
    (*k_sum10.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_sum10.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                0u8,
                kExprLocalGet as u8,
                1u8,
                kExprLocalGet as u8,
                2u8,
                kExprLocalGet as u8,
                3u8,
                kExprLocalGet as u8,
                4u8,
                kExprLocalGet as u8,
                5u8,
                kExprLocalGet as u8,
                6u8,
                kExprLocalGet as u8,
                7u8,
                kExprLocalGet as u8,
                8u8,
                kExprLocalGet as u8,
                9u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
                kExprI32Add as u8,
            ] as *const [u8; 29] as *const u8,
            __size_: 29,
        },
    );
    rt::at_exit!(k_sum10.p());
}

/// double test(int32_t i32, int64_t i64, float f32, double f64) {
///   return i32 + i64 + f32 + f64;
/// }
pub static kMixedTypes5: rt::Const<[ValueType; 5]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static d_ilfd: rt::Global<Signature<ValueType>> = rt::Global::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 4,
    reps_: kMixedTypes5.p() as *const ValueType,
});

pub static k_sum_mixed: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_sum_mixed() {
    <basic_string<i8>>::ctor_0(&raw mut (*k_sum_mixed.p()).name, c"sum_mixed".as_ptr(), rt::zeroed!(allocator<i8>));
    (*k_sum_mixed.p()).signature = d_ilfd.p();
    (*k_sum_mixed.p()).locals = vector_ValueType::new();
    vector_JsType::__Cr_ctor_T_25fe7(
        &raw mut (*k_sum_mixed.p()).code,
        initializer_list::<u8> {
            __begin_: &[
                kExprLocalGet as u8,
                2,
                kExprF64ConvertF32 as u8,
                kExprLocalGet as u8,
                3,
                kExprF64Add as u8,
                kExprLocalGet as u8,
                0,
                kExprF64UConvertI32 as u8,
                kExprF64Add as u8,
                kExprLocalGet as u8,
                1,
                kExprF64UConvertI64 as u8,
                kExprF64Add as u8,
            ] as *const [u8; 14] as *const u8,
            __size_: 14,
        },
    );
    rt::at_exit!(k_sum_mixed.p());
}

/// float f32_square_deopt(float f32) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///      callback(f32);
///   }
///   return f32 * f32;
/// }
pub static k_f32_square_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f32_square_deopt() {
    {
        <basic_string<i8>>::ctor_0(
            &raw mut (*k_f32_square_deopt.p()).name,
            c"f32_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*k_f32_square_deopt.p()).signature = TestSignatures::f_f();
        let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
        vector_ValueType::__Cr_ctor_T_494ed(
            &raw mut (*k_f32_square_deopt.p()).locals,
            initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
        );
        vector_JsType::__Cr_ctor_T_25fe7(
            &raw mut (*k_f32_square_deopt.p()).code,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1024i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1024i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (0 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1024i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1024i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1024i32 >> 28) & ((1 << 7) - 1)) as u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    1u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    kExprBlock as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    1u8,
                    kExprI32Const as u8,
                    ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Ne as u8,
                    kExprBrIf as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF64ConvertF32 as u8,
                    kExprCallFunction as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF32Mul as u8,
                ] as *const [u8; 47] as *const u8,
                __size_: 47,
            },
        );
    }
    rt::at_exit!(k_f32_square_deopt.p());
}

/// double f64_square_deopt(double f64) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///      callback(f64);
///   }
///   return f64 * f64;
/// }
pub static k_f64_square_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_f64_square_deopt() {
    {
        <basic_string<i8>>::ctor_0(
            &raw mut (*k_f64_square_deopt.p()).name,
            c"f64_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*k_f64_square_deopt.p()).signature = TestSignatures::d_d();
        let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
        vector_ValueType::__Cr_ctor_T_494ed(
            &raw mut (*k_f64_square_deopt.p()).locals,
            initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
        );
        vector_JsType::__Cr_ctor_T_25fe7(
            &raw mut (*k_f64_square_deopt.p()).code,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1028i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1028i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (4 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1028i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1028i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1028i32 >> 28) & ((1 << 7) - 1)) as u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    1u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    kExprBlock as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    1u8,
                    kExprI32Const as u8,
                    ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Ne as u8,
                    kExprBrIf as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprCallFunction as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF64Mul as u8,
                ] as *const [u8; 46] as *const u8,
                __size_: 46,
            },
        );
    }
    rt::at_exit!(k_f64_square_deopt.p());
}

/// int32_t i32_square_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///      callback(i32);
///   }
///   return i32 * i32;
/// }
pub static k_i32_square_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i32_square_deopt() {
    {
        <basic_string<i8>>::ctor_0(
            &raw mut (*k_i32_square_deopt.p()).name,
            c"i32_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*k_i32_square_deopt.p()).signature = TestSignatures::i_i();
        let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
        vector_ValueType::__Cr_ctor_T_494ed(
            &raw mut (*k_i32_square_deopt.p()).locals,
            initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
        );
        vector_JsType::__Cr_ctor_T_25fe7(
            &raw mut (*k_i32_square_deopt.p()).code,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    1u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    kExprBlock as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    1u8,
                    kExprI32Const as u8,
                    ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Ne as u8,
                    kExprBrIf as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF64SConvertI32 as u8,
                    kExprCallFunction as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprI32Mul as u8,
                ] as *const [u8; 47] as *const u8,
                __size_: 47,
            },
        );
    }
    rt::at_exit!(k_i32_square_deopt.p());
}

/// int64_t i64_square_deopt(int64_t i64) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///      callback(i64);
///   }
///   return i64 * i64;
/// }
pub static k_i64_square_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_i64_square_deopt() {
    {
        <basic_string<i8>>::ctor_0(
            &raw mut (*k_i64_square_deopt.p()).name,
            c"i64_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*k_i64_square_deopt.p()).signature = TestSignatures::l_l();
        let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
        vector_ValueType::__Cr_ctor_T_494ed(
            &raw mut (*k_i64_square_deopt.p()).locals,
            initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
        );
        vector_JsType::__Cr_ctor_T_25fe7(
            &raw mut (*k_i64_square_deopt.p()).code,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1036i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1036i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (12 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1036i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1036i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1036i32 >> 28) & ((1 << 7) - 1)) as u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    1u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    kExprBlock as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    1u8,
                    kExprI32Const as u8,
                    ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Ne as u8,
                    kExprBrIf as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF64SConvertI64 as u8,
                    kExprCallFunction as u8,
                    0u8,
                    kExprEnd as u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprI64Mul as u8,
                ] as *const [u8; 47] as *const u8,
                __size_: 47,
            },
        );
    }
    rt::at_exit!(k_i64_square_deopt.p());
}

/// void void_square_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///     callback(i32);
///   }
/// }
pub static k_void_square_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub unsafe fn start_k_void_square_deopt() {
    {
        <basic_string<i8>>::ctor_0(
            &raw mut (*k_void_square_deopt.p()).name,
            c"void_square_deopt".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        (*k_void_square_deopt.p()).signature = TestSignatures::v_i();
        let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
        vector_ValueType::__Cr_ctor_T_494ed(
            &raw mut (*k_void_square_deopt.p()).locals,
            initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
        );
        vector_JsType::__Cr_ctor_T_25fe7(
            &raw mut (*k_void_square_deopt.p()).code,
            initializer_list::<u8> {
                __begin_: &[
                    kExprI32Const as u8,
                    (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1040i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1040i32 >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Const as u8,
                    (16 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                    (((1040i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((1040i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((1040i32 >> 28) & ((1 << 7) - 1)) as u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                    0u8,
                    0u8,
                    kExprI32Const as u8,
                    1 & (1u8 << 7).wrapping_sub(1),
                    kExprI32Add as u8,
                    kExprLocalTee as u8,
                    1u8,
                    LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                    0u8,
                    0u8,
                    kExprBlock as u8,
                    kVoidCode,
                    kExprLocalGet as u8,
                    1u8,
                    kExprI32Const as u8,
                    ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                    (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                    ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                    kExprI32Ne as u8,
                    kExprBrIf as u8,
                    0u8,
                    kExprLocalGet as u8,
                    0u8,
                    kExprF64SConvertI32 as u8,
                    kExprCallFunction as u8,
                    0u8,
                    kExprEnd as u8,
                ] as *const [u8; 42] as *const u8,
                __size_: 42,
            },
        );
    }
    rt::at_exit!(k_void_square_deopt.p());
}

pub type TestMode = u32;
pub const kJSToWasmInliningDisabled: TestMode = 0;
pub const kJSToWasmInliningEnabled: TestMode = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTester {
    pub allocator_: AccountingAllocator,
    pub zone_: Zone,
    pub builder_: *mut WasmModuleBuilder,
    pub test_mode_: TestMode,
    pub old_budget_: i32,
}

impl rt::Destroy for FastJSWasmCallTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut FastJSWasmCallTester) { FastJSWasmCallTester::dtor(this) }
}

impl FastJSWasmCallTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        AccountingAllocator::ctor(&raw mut (*this).allocator_);
        Zone::ctor(&raw mut (*this).zone_, &raw mut (*this).allocator_, c"FastJSWasmCallTester".as_ptr());
        (*this).builder_ = Zone::New_WasmModuleBuilder(&raw mut (*this).zone_, &raw mut (*this).zone_);
        (*this).test_mode_ = kJSToWasmInliningEnabled;
        (*this).old_budget_ = (*v8_flags.p()).invocation_count_for_turbofan.to_i32();
        WasmModuleBuilder::AddMemory((*this).builder_, 16);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).turbo_inline_js_wasm_calls, true);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_background_compile, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_osr, false); // Seems to mess with %ObserveNode.
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).invocation_count_for_turbofan, 20);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).maglev, false);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<i32>::Set_i32(&raw mut (*v8_flags.p()).invocation_count_for_turbofan, (*this).old_budget_);
        Zone::dtor(&raw mut (*this).zone_);
        AccountingAllocator::dtor(&raw mut (*this).allocator_);
    }

    #[inline]
    pub unsafe fn DeclareCallback(
        this: *mut Self,
        name: *const i8,
        signature: *mut Signature<ValueType>,
        module: *const i8,
    ) {
        WasmModuleBuilder::AddImport_FunctionSig_ptr(
            (*this).builder_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            signature,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(module),
            false,
            wasm_module_builder_import_encoding::kRegular,
        );
    }

    #[inline]
    pub unsafe fn AddExportedFunction(this: *mut Self, exported_func: *const ExportedFunction) {
        let func = WasmModuleBuilder::AddFunction((*this).builder_, (*exported_func).signature);
        for wasm_type in rt::each(
            vector_ValueType::begin_const(&raw const (*exported_func).locals).__i_,
            vector_ValueType::end_const(&raw const (*exported_func).locals).__i_,
        ) {
            WasmFunctionBuilder::AddLocal(func, *wasm_type);
        }
        WasmFunctionBuilder::EmitCode_u8_ptr(
            func,
            vector_JsType::data_const(&raw const (*exported_func).code),
            vector_JsType::size(&raw const (*exported_func).code) as u32,
        );
        WasmFunctionBuilder::Emit(func, kExprEnd);
        WasmModuleBuilder::AddExport_ImportExportKindCode(
            (*this).builder_,
            <basic_string<i8>>::to_string_view(&raw const (*exported_func).name),
            kExternalFunction,
            WasmFunctionBuilder::func_index(func),
        );
    }

    /// Executes a test function that returns a value of type T.
    #[inline]
    pub unsafe fn CallAndCheckWasmFunction_f64(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: *const f64,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        rt::check!(CheckType(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        let result =
            Maybe::<f64>::v8_ToChecked_const_dd023(&ConvertJSValue_f64::Get(result_value, LocalContext::local(env)));
        let _cmp = CmpEQImpl_f64_f64(result, *expected_result);
        rt::check!(_cmp, V8_Fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn CallAndCheckWasmFunction_f32(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: *const f32,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        rt::check!(CheckType(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        let result =
            Maybe::<f32>::v8_ToChecked_const_dd023(&ConvertJSValue_f32::Get(result_value, LocalContext::local(env)));
        let _cmp = CmpEQImpl_f32_f32(result, *expected_result);
        rt::check!(_cmp, V8_Fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn CallAndCheckWasmFunction_i32(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: *const i32,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        rt::check!(CheckType_i32(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        let result =
            Maybe::<i32>::v8_ToChecked_const_dd023(&ConvertJSValue_i32::Get(result_value, LocalContext::local(env)));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result, *expected_result);
        rt::check!(_cmp, V8_Fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn CallAndCheckWasmFunction_mutrtcvoid(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: *const *mut rt::c_void,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        rt::check!(CheckType_mutrtcvoid(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        Maybe::<*mut rt::c_void>::v8_ToChecked_const_134c3(&ConvertJSValue_mutrtcvoid::Get(
            result_value,
            LocalContext::local(env),
        ));
        let _cmp =
            CmpEQImpl_mutrtcvoid_mutrtcvoid(std::ptr::null_mut::<rt::c_void>(), std::ptr::null_mut::<rt::c_void>());
        rt::check!(_cmp, V8_Fatal, c"result == expected_result");
    }

    #[inline]
    pub unsafe fn CallAndCheckWasmFunction_Local_String_(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: *const Local<String_>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, test_ref_deopt);
        rt::check!(CheckType_Local_String_(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        let _cmp = base_CmpEQImpl_T_T_424_8b9dd::<Value, String_>(&raw const result_value, expected_result);
        rt::check!(_cmp, V8_Fatal, c"result_value == expected_result");
    }

    /// Executes a test function that returns an externref.
    #[inline]
    pub unsafe fn CallAndCheckWasmGCFunction(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, true);
        rt::check!(
            Value::IsObject(Local::<Value>::op_arrow(&raw const result_value)),
            V8_Fatal,
            c"result_value->IsObject()"
        );
    }

    /// Executes a test function that returns NaN.
    #[inline]
    pub unsafe fn CallAndCheckWasmFunctionNaN(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, false);
        rt::check!(CheckType(result_value), V8_Fatal, c"CheckType<double>(result_value)");
        let result =
            Maybe::<f64>::v8_ToChecked_const_dd023(&ConvertJSValue_f64::Get(result_value, LocalContext::local(env)));
        rt::check!(isnan_f64(result), V8_Fatal, c"std::isnan(result)");
    }

    /// Executes a test function that returns a BigInt.
    #[inline]
    pub unsafe fn CallAndCheckWasmFunctionBigInt(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        expected_result: Local<BigInt>,
        test_lazy_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, false);
        rt::check!(CheckType_Local_BigInt(result_value), V8_Fatal, c"CheckType<v8::Local<v8::BigInt>>(result_value)");
        let result = Maybe::<Local<BigInt>>::v8_ToChecked_const_dd023(&ConvertJSValue_BigInt::Get(
            result_value,
            LocalContext::local(env),
        ));
        let _cmp = CmpEQImpl_isize_isize(
            BigInt::Int64Value(Local::<BigInt>::op_arrow(&raw const result), std::ptr::null_mut::<bool>()),
            BigInt::Int64Value(Local::<BigInt>::op_arrow(&raw const expected_result), std::ptr::null_mut::<bool>()),
        );
        rt::check!(_cmp, V8_Fatal, c"result->Int64Value() == expected_result->Int64Value()");
    }

    /// Executes a test function that returns void.
    #[inline]
    pub unsafe fn CallAndCheckWasmFunction(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        test_lazy_deopt: bool,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let result_value =
            Self::DoCallAndCheckWasmFunction(this, env, exported_function_name, args, test_lazy_deopt, false);
        // NaN
        rt::check!(
            if test_lazy_deopt {
                Value::IsNumber(Local::<Value>::op_arrow(&raw const result_value))
            } else {
                Value::IsUndefined(Local::<Value>::op_arrow(&raw const result_value))
            },
            V8_Fatal,
            c"test_lazy_deopt ? result_value->IsNumber() : result_value->IsUndefined()"
        );
    }

    /// Executes a test function that triggers eager deoptimization.
    #[inline]
    pub unsafe fn CallAndCheckWasmFunctionWithEagerDeopt_f32(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: *const basic_string<i8>,
        expected_result: *const f32,
        deopt_arg: *const basic_string<i8>,
    ) -> f32 {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        let isolate = CcTest::isolate();
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::WasmModuleAsJSArray(t_8.p(), this);
                                        t_8.live()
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(&raw mut js_code, t_1.live(), c");".as_ptr());
        }
        let _js_code = rt::guard(&raw mut js_code);
        let mut result_value = Self::CompileRunWithJSWasmCallNodeObserver(this, &raw const js_code);
        rt::check!(CheckType(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        let result =
            Maybe::<f32>::v8_ToChecked_const_dd023(&ConvertJSValue_f32::Get(result_value, LocalContext::local(env)));
        let _cmp = CmpEQImpl_f32_f32(result, *expected_result);
        rt::check!(_cmp, V8_Fatal, c"result == expected_result");
        let mut deopt_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_9, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c"test(".as_ptr(), deopt_arg);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut deopt_code,
                t_9.live(),
                c");".as_ptr(),
            );
        }
        let _deopt_code = rt::guard(&raw mut deopt_code);
        result_value = CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const deopt_code));
        rt::check!(CheckType(result_value), V8_Fatal, c"CheckType<T>(result_value)");
        Maybe::<f32>::v8_ToChecked_const_dd023(&ConvertJSValue_f32::Get(result_value, LocalContext::local(env)))
    }

    /// Executes a test function that throws an exception.
    #[inline]
    pub unsafe fn CallAndCheckExceptionCaught(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: Local<Value>,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_deref(env))),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"arg".as_ptr())),
                arg
            )),
            V8_Fatal,
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let isolate = CcTest::isolate();
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(try_catch, isolate);
        let _try_catch = rt::guard(try_catch);
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::WasmModuleAsJSArray(t_8.p(), this);
                                        t_8.live()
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut js_code,
                t_1.live(),
                c"(arg));}%PrepareFunctionForOptimization(test);test();".as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const js_code));
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        TryCatch::Reset(try_catch);
        {
            rt::temp!(t_9, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_9.p(),
                c"%OptimizeFunctionOnNextCall(test); test();".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::CompileRunWithJSWasmCallNodeObserver(this, t_9.live());
        }
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }

    /// Executes a test function with a try/catch.
    #[inline]
    pub unsafe fn CallAndCheckWithTryCatch(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        arg: Local<Value>,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_deref(env))),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"arg".as_ptr())),
                arg
            )),
            V8_Fatal,
            c"(*env)->Global()->Set(env.local(), v8_str(\"arg\"), arg).FromJust()"
        );
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_6.p(), {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_7.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                        Self::WasmModuleAsJSArray(t_8.p(), this);
                                        t_8.live()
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut js_code,
                t_1.live(),
                c"(arg));  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();".as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        let result_value_interpreted = CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const js_code));
        rt::check!(CheckType_i32(result_value_interpreted), V8_Fatal, c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted = Maybe::<i32>::v8_ToChecked_const_dd023(&ConvertJSValue_i32::Get(
            result_value_interpreted,
            LocalContext::local(env),
        ));
        let result_value_compiled = CompileRun(c"%OptimizeFunctionOnNextCall(test);test();".as_ptr());
        rt::check!(CheckType_i32(result_value_compiled), V8_Fatal, c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled = Maybe::<i32>::v8_ToChecked_const_dd023(&ConvertJSValue_i32::Get(
            result_value_compiled,
            LocalContext::local(env),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result_interpreted, result_compiled);
        rt::check!(_cmp, V8_Fatal, c"result_interpreted == result_compiled");
    }

    /// Executes a test function with a try/catch calling a Wasm function returning
    /// void.
    #[inline]
    pub unsafe fn CallAndCheckWithTryCatch_void(
        this: *mut Self,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
    ) {
        rt::local!(env, LocalContext);
        LocalContext::ctor(
            env,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _env = rt::guard(env);
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                !Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_deref(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"arg".as_ptr(), {
                        to_string_usize(t_2.p(), i);
                        t_2.live()
                    });
                    t_1.live()
                }))), *args.__Cr_op_index_usize_const_83f89(i)))
            }, V8_Fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        let mut js_args = rt::room!(basic_string<i8>);
        Self::ArgsToString(&raw mut js_args, this, args.size());
        let _js_args = rt::guard(&raw mut js_args);
        let mut js_code = rt::room!(basic_string<i8>);
        {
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_3.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_7.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_8.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_9.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_10.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(t_11.p(), c"const importObj = {  env: {    callback : function(num) {}  }};let buf = new Uint8Array(".as_ptr(), {
                                                Self::WasmModuleAsJSArray(t_12.p(), this);
                                                t_12.live()
                                            });
                                            t_11.live()
                                        }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                        t_10.live()
                                    }, exported_function_name);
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut js_code,
                t_3.live(),
                c"));    return 1;  } catch (e) {    return 0;  }}%PrepareFunctionForOptimization(test);test();"
                    .as_ptr(),
            );
        }
        let _js_code = rt::guard(&raw mut js_code);
        let result_value_interpreted = CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(&raw const js_code));
        rt::check!(CheckType_i32(result_value_interpreted), V8_Fatal, c"CheckType<int32_t>(result_value_interpreted)");
        let result_interpreted = Maybe::<i32>::v8_ToChecked_const_dd023(&ConvertJSValue_i32::Get(
            result_value_interpreted,
            LocalContext::local(env),
        ));
        let result_value_compiled = CompileRun(c"%OptimizeFunctionOnNextCall(test);test();".as_ptr());
        rt::check!(CheckType_i32(result_value_compiled), V8_Fatal, c"CheckType<int32_t>(result_value_compiled)");
        let result_compiled = Maybe::<i32>::v8_ToChecked_const_dd023(&ConvertJSValue_i32::Get(
            result_value_compiled,
            LocalContext::local(env),
        ));
        let _cmp = base_CmpEQImpl_T_T_424_52daf(result_interpreted, result_compiled);
        rt::check!(_cmp, V8_Fatal, c"result_interpreted == result_compiled");
    }

    #[inline]
    pub unsafe fn DefineArray(
        this: *mut Self,
        element_type: ValueType,
        mutability: bool,
        supertype: ModuleTypeIndex,
        is_final: bool,
    ) -> ModuleTypeIndex {
        WasmModuleBuilder::AddArrayType(
            (*this).builder_,
            Zone::internal_New_T_102_41a51::<ArrayType>(
                &raw mut (*this).zone_,
                ArrayType::new(element_type, mutability, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            ),
            is_final,
            supertype,
        )
    }

    /// Convert the code of a Wasm module into a string that represents the content
    /// of a JavaScript Uint8Array, that can be loaded with
    /// WebAssembly.Module(buf).
    #[inline]
    pub unsafe fn WasmModuleAsJSArray(ret: *mut basic_string<i8>, this: *mut Self) {
        let mut buffer = ZoneBuffer::new(&raw mut (*this).zone_, ZoneBuffer::kInitialSize);
        WasmModuleBuilder::WriteTo((*this).builder_, &raw mut buffer);
        rt::local!(string_stream, stringstream);
        stringstream::ctor(string_stream);
        let _string_stream = rt::guard(string_stream);
        op_shl_char_traits_i8_i8_ptr(
            (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"[".as_ptr(),
        );
        let mut it = ZoneBuffer::begin(&raw const buffer);
        if it != ZoneBuffer::end(&raw const buffer) {
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_i32(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                    c"0x".as_ptr(),
                                ),
                                setfill_i8(b'0' as i8),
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
            ostream::__Cr_op_shl_fn_912af(
                ostream::op_shl_i32(
                    ostream::__Cr_op_shl_fn_912af(
                        op_shl_i8_char_traits_i8(
                            op_shl_char_traits_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                    c", 0x".as_ptr(),
                                ),
                                setfill_i8(b'0' as i8),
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
        op_shl_char_traits_i8_i8_ptr(
            (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"]".as_ptr(),
        );
        stringstream::str__const(ret, string_stream);
    }

    #[inline]
    pub unsafe fn DoCallAndCheckWasmFunction(
        this: *mut Self,
        env: *mut LocalContext,
        exported_function_name: *const basic_string<i8>,
        args: __Cr_span_af3c9<Local<Value>>,
        test_lazy_deopt: bool,
        test_ref_deopt: bool,
    ) -> Local<Value> {
        for i in 0..args.size() {
            rt::check!(!{
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                !Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(Local::<Object>::op_arrow(&Context::Global(LocalContext::op_deref(env))), LocalContext::local(env), Local::<Value>::new_T_373::<String_>(v8_str(<basic_string<i8>>::__Cr_c_str_const_e0295({
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"arg".as_ptr(), {
                        to_string_usize(t_2.p(), i);
                        t_2.live()
                    });
                    t_1.live()
                }))), *args.__Cr_op_index_usize_const_83f89(i)))
            }, V8_Fatal, c"(*env) ->Global() ->Set(env.local(), v8_str((\"arg\" + std::to_string(i)).c_str()), args[i]) .FromJust()");
        }
        let mut js_code = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            if test_lazy_deopt {
                Self::WasmModuleAsJSArray(t_3.p(), this);
                Self::GetJSTestCodeWithLazyDeopt(
                    &raw mut js_code,
                    this,
                    env,
                    t_3.live(),
                    exported_function_name,
                    args.size(),
                    test_ref_deopt,
                );
            } else {
                Self::WasmModuleAsJSArray(t_4.p(), this);
                Self::GetJSTestCode(&raw mut js_code, this, t_4.live(), exported_function_name, args.size());
            }
        }
        let _js_code = rt::guard(&raw mut js_code);
        Self::CompileRunWithJSWasmCallNodeObserver(this, &raw const js_code)
    }

    #[inline]
    pub unsafe fn CompileRunWithJSWasmCallNodeObserver(
        this: *mut Self,
        js_code: *const basic_string<i8>,
    ) -> Local<Value> {
        // Note: Make sure to not capture stack locations (e.g. `this`) here since
        // these lambdas are executed on another thread.
        let test_mode = (*this).test_mode_;
        rt::local!(js_wasm_call_observer, ModificationObserver);
        {
            rt::temp!(t_1, __Cr_function_703b7<*const __policy_storage, *const Node>);
            rt::temp!(t_2, __Cr_function_fn_83bf0);
            __Cr_function_703b7::<*const __policy_storage, *const Node>::__Cr_ctor_Lambda_void_Lambda_647_f6fc9(
                t_1.p(),
                FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647 { _empty: 0 },
            );
            ModificationObserver::ctor(js_wasm_call_observer, t_1.live(), {
                __Cr_function_fn_83bf0::__Cr_ctor_Lambda_void_Lambda_647_73247(
                    t_2.p(),
                    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650 { test_mode },
                );
                t_2.live()
            });
        }
        let _js_wasm_call_observer = rt::guard(js_wasm_call_observer);
        {
            let _scope =
                rt::scoped(ObserveNodeScope::new(CcTest::i_isolate(), js_wasm_call_observer as *mut NodeObserver));
            CompileRun(<basic_string<i8>>::__Cr_c_str_const_e0295(js_code))
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647 {
    pub _empty: u8,
}

impl FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) {
        let _cmp = base_CmpEQImpl_T_T_424_88ed3(IrOpcode::kJSCall, Node::opcode(node));
        rt::check!(_cmp, V8_Fatal, c"compiler::IrOpcode::kJSCall == node->opcode()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650 {
    pub test_mode: TestMode,
}

impl FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        node: *const Node,
        old_state: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        if ObservableNodeState::opcode(old_state) as i32 != Node::opcode(node) as i32 {
            let _cmp = CmpEQImpl_Value_i16(IrOpcode::kJSCall, ObservableNodeState::opcode(old_state));
            rt::check!(_cmp, V8_Fatal, c"compiler::IrOpcode::kJSCall == old_state.opcode()");
            // JS-to-Wasm inlining is disabled when targeting 32 bits if the
            // Wasm function signature contains an I64.
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(
                if (*this).test_mode == kJSToWasmInliningEnabled { IrOpcode::kJSWasmCall } else { IrOpcode::kCall },
                Node::opcode(node),
            );
            rt::check!(_cmp, V8_Fatal, c"test_mode == kJSToWasmInliningEnabled ? compiler::IrOpcode::kJSWasmCall : compiler::IrOpcode::kCall == node->opcode()");
            return node_observer_observation::kStop;
        }
        node_observer_observation::kContinue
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
    pub unsafe fn GetJSTestCode(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        wasm_module: *const basic_string<i8>,
        wasm_exported_function_name: *const basic_string<i8>,
        arity: usize,
    ) {
        let mut js_args = rt::room!(basic_string<i8>);
        Self::ArgsToString(&raw mut js_args, this, arity);
        let _js_args = rt::guard(&raw mut js_args);
        {
            rt::temp!(t_13, basic_string<i8>);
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
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_6.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_7.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_8.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_9.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_10.p(), {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_11.p(), {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_12.p(), {
                                                            op_add_i8_char_traits_i8_allocator_i8(t_13.p(), c"const importObj = {  env: { callback : function(num) {} }};let buf = new Uint8Array(".as_ptr(), wasm_module);
                                                            t_13.live()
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
                                    }, wasm_exported_function_name);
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c");".as_ptr());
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
    pub unsafe fn GetJSTestCodeWithLazyDeopt(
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
            let arg0 = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(LocalContext::op_deref(env))),
                LocalContext::local(env),
                Local::<Value>::new_T_373::<String_>(v8_str(c"arg0".as_ptr())),
            ));
            bigint_arg = Value::IsBigInt(Local::<Value>::op_arrow(&raw const arg0));
        }
        let mut js_args = rt::room!(basic_string<i8>);
        Self::ArgsToString(&raw mut js_args, this, arity);
        let _js_args = rt::guard(&raw mut js_args);
        {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_5.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_6.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_7.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_8.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8(t_9.p(), c"const importObj = {  env: {    callback : function(num) {      n = 1;  b = 1;    }  }};let buf = new Uint8Array(".as_ptr(), wasm_module);
                                            t_9.live()
                                        }, c");let module = new WebAssembly.Module(buf);let instance = new WebAssembly.Instance(module, importObj);let ".as_ptr());
                                        t_8.live()
                                    }, wasm_exported_function_name);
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
                    to_string_i32(t_10.p(), kDeoptLoopCount);
                    t_10.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(ret, t_1.live(), c" + 5; i++) {".as_ptr());
        }
        let _code = rt::guard(ret);
        {
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_20, basic_string<i8>);
            rt::temp!(t_19, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            if bigint_arg {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_11.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_12.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_13.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_14.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t_14.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_13.live()
                            },
                            &raw const js_args,
                        );
                        t_12.live()
                    },
                    c" + BigInt(b))) + BigInt(n);".as_ptr(),
                );
            } else if test_ref_deopt {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_11.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_15.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_16.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_17.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t_17.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_16.live()
                            },
                            &raw const js_args,
                        );
                        t_15.live()
                    },
                    c" + b));".as_ptr(),
                );
            } else {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_11.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_18.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_19.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_20.p(),
                                            c"    result = %ObserveNode(".as_ptr(),
                                            wasm_exported_function_name,
                                        );
                                        t_20.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_19.live()
                            },
                            &raw const js_args,
                        );
                        t_18.live()
                    },
                    c" + b)) + n;".as_ptr(),
                );
            }
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_11.live());
        }
        {
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_21, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_21.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_22.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_23.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_24.p(),
                                        c"  }  return result;}%PrepareFunctionForOptimization(test);test(".as_ptr(),
                                        &raw const js_args,
                                    );
                                    t_24.live()
                                },
                                c");%OptimizeFunctionOnNextCall(test);test(".as_ptr(),
                            );
                            t_23.live()
                        },
                        &raw const js_args,
                    );
                    t_22.live()
                },
                c");".as_ptr(),
            );
            <basic_string<i8>>::op_add_assign_string_ref(ret, t_21.live());
        }
        core::mem::forget(_code);
    }

    /// Format a string that represents the set of arguments passed to a test
    /// function, in the form 'arg0, arg1, ..., argN-1'.
    /// The value of these args is set by GetJSTestCodeWithLazyDeopt.
    #[inline]
    pub unsafe fn ArgsToString(ret: *mut basic_string<i8>, this: *mut Self, arity: usize) {
        rt::local!(string_stream, stringstream);
        stringstream::ctor(string_stream);
        let _string_stream = rt::guard(string_stream);
        for i in 0..arity {
            if i > 0 {
                op_shl_char_traits_i8_i8_ptr(
                    (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c", ".as_ptr(),
                );
            }
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    (string_stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"arg".as_ptr(),
                ),
                i,
            );
        }
        stringstream::str__const(ret, string_stream);
    }
}

pub unsafe fn TestTestFastJSWasmCall_Nop() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_nop.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"nop".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_eeca1(),
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_Nop: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Nop() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Nop.p(),
        Some(TestTestFastJSWasmCall_Nop),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Nop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Nop.p());
}

pub unsafe fn TestTestFastJSWasmCall_I32Arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i32_square.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &(42 * 42),
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_I32Arg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I32Arg() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I32Arg.p(),
        Some(TestTestFastJSWasmCall_I32Arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I32Arg.p());
}

pub unsafe fn TestTestFastJSWasmCall_I32ArgNotSmi() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_add.p());
    let mut args = __Cr_to_array_T_584_b10eb::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<Number>(v8_num(2147483647.0)),
        Local::<Value>::new_T_373::<Integer>(v8_int(1)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"add".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<2>(&raw mut args),
            &i32::MIN,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_I32ArgNotSmi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I32ArgNotSmi() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I32ArgNotSmi.p(),
        Some(TestTestFastJSWasmCall_I32ArgNotSmi),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32ArgNotSmi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I32ArgNotSmi.p());
}

pub unsafe fn TestTestFastJSWasmCall_F32Arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_f32_square.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_f32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &((42.0f64 * 42.0) as f32),
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_F32Arg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_F32Arg() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_F32Arg.p(),
        Some(TestTestFastJSWasmCall_F32Arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F32Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_F32Arg.p());
}

pub unsafe fn TestTestFastJSWasmCall_F64Arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_f64_square.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_f64(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &(42.0 * 42.0),
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_F64Arg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_F64Arg() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_F64Arg.p(),
        Some(TestTestFastJSWasmCall_F64Arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F64Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_F64Arg.p());
}

pub unsafe fn TestTestFastJSWasmCall_I64Arg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i64_square.p());
    let mut args =
        __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<BigInt>(v8_bigint(1234567890))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionBigInt(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            v8_bigint((1234567890i64 * 1234567890) as isize),
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_I64Arg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I64Arg() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I64Arg.p(),
        Some(TestTestFastJSWasmCall_I64Arg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64Arg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I64Arg.p());
}

pub unsafe fn TestTestFastJSWasmCall_I64NegativeResult() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i64_add.p());
    let mut args = __Cr_to_array_T_584_b10eb::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<BigInt>(v8_bigint(1)),
        Local::<Value>::new_T_373::<BigInt>(v8_bigint(-2)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i64_add".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionBigInt(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<2>(&raw mut args),
            v8_bigint(-1),
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_I64NegativeResult: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I64NegativeResult() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I64NegativeResult.p(),
        Some(TestTestFastJSWasmCall_I64NegativeResult),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64NegativeResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I64NegativeResult.p());
}

pub unsafe fn TestTestFastJSWasmCall_ExternrefNullArg() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_externref_null_id.p());
    let v8_null = Null(CcTest::isolate());
    let mut args1 = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Primitive>(v8_null)]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_mutrtcvoid(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args1),
            &std::ptr::null_mut::<rt::c_void>(),
            false,
            false,
        );
    }
    let mut args2 = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_2.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args2),
            &42,
            false,
            false,
        );
    }
    let mut args3 = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<BigInt>(v8_bigint(42))]);
    {
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_3.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionBigInt(
            tester,
            t_3.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args3),
            v8_bigint(42),
            false,
        );
    }
    let str_ = v8_str(c"test".as_ptr());
    let mut args4 = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<String_>(str_)]);
    {
        rt::temp!(t_4, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_4.p(), c"externref_null_id".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_Local_String_(
            tester,
            t_4.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args4),
            &raw const str_,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_ExternrefNullArg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_ExternrefNullArg() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_ExternrefNullArg.p(),
        Some(TestTestFastJSWasmCall_ExternrefNullArg),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_ExternrefNullArg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_ExternrefNullArg.p());
}

pub unsafe fn TestTestFastJSWasmCall_MultipleArgs() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_sum10.p());
    let mut args = to_array_Local_Value_10(&mut [
        Local::<Value>::new_T_373::<Number>(v8_num(1.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(2.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(3.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(4.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(5.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(6.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(7.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(8.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(9.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(1e01)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"sum10".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<10>(&raw mut args),
            &55,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_MultipleArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_MultipleArgs() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_MultipleArgs.p(),
        Some(TestTestFastJSWasmCall_MultipleArgs),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MultipleArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_MultipleArgs.p());
}

pub unsafe fn TestTestFastJSWasmCall_MixedArgs() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_sum_mixed.p());
    let mut args = __Cr_to_array_T_584_5f021::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<Number>(v8_num(1.0)),
        Local::<Value>::new_T_373::<BigInt>(v8_bigint(0x80000000)),
        Local::<Value>::new_T_373::<Number>(v8_num(42.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(0.5)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"sum_mixed".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_f64(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<4>(&raw mut args),
            &((1u32 + 0x80000000 + 42) as f64 + 0.5),
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_MixedArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_MixedArgs() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_MixedArgs.p(),
        Some(TestTestFastJSWasmCall_MixedArgs),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MixedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_MixedArgs.p());
}

pub unsafe fn TestTestFastJSWasmCall_MistypedArgs() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i32_square.p());
    let mut args =
        __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<String_>(v8_str(c"test".as_ptr()))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &0,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_MistypedArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_MistypedArgs() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_MistypedArgs.p(),
        Some(TestTestFastJSWasmCall_MistypedArgs),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MistypedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_MistypedArgs.p());
}

pub unsafe fn TestTestFastJSWasmCall_MixedMistypedArgs() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_sum_mixed.p());
    let mut args = __Cr_to_array_T_584_5f021::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<String_>(v8_str(c"alpha".as_ptr())),
        Local::<Value>::new_T_373::<BigInt>(v8_bigint(0x80000000)),
        Local::<Value>::new_T_373::<String_>(v8_str(c"beta".as_ptr())),
        Local::<Value>::new_T_373::<String_>(v8_str(c"gamma".as_ptr())),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"sum_mixed".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionNaN(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<4>(&raw mut args),
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_MixedMistypedArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_MixedMistypedArgs() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_MixedMistypedArgs.p(),
        Some(TestTestFastJSWasmCall_MixedMistypedArgs),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MixedMistypedArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_MixedMistypedArgs.p());
}

pub unsafe fn TestTestFastJSWasmCall_NoArgs() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_no_args.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"no_args".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_eeca1(),
            &42,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_NoArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_NoArgs() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_NoArgs.p(),
        Some(TestTestFastJSWasmCall_NoArgs),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_NoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_NoArgs.p());
}

pub unsafe fn TestTestFastJSWasmCall_NoReturnTypes() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_void_square.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"void_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_NoReturnTypes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_NoReturnTypes() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_NoReturnTypes.p(),
        Some(TestTestFastJSWasmCall_NoReturnTypes),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_NoReturnTypes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_NoReturnTypes.p());
}

pub unsafe fn TestTestFastJSWasmCall_MismatchedArity() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_sum3.p());
    let mut args1 = __Cr_to_array_T_584_b10eb::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<Number>(v8_num(1.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(2.0)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<2>(&raw mut args1),
            &3,
            false,
            false,
        );
    }
    let mut args2 = __Cr_to_array_T_584_998ed::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<Number>(v8_num(1.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(2.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(3.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(4.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(5.0)),
        Local::<Value>::new_T_373::<Number>(v8_num(6.0)),
    ]);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_2.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<6>(&raw mut args2),
            &6,
            false,
            false,
        );
    }
    {
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_3.p(), c"sum3".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_3.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_eeca1(),
            &0,
            false,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_MismatchedArity: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_MismatchedArity() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_MismatchedArity.p(),
        Some(TestTestFastJSWasmCall_MismatchedArity),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_MismatchedArity".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_MismatchedArity.p());
}

// Lazy deoptimization tests

// Lazy deoptimization tests

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_RefResult() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    let type_index = FastJSWasmCallTester::DefineArray(tester, kWasmI32.to_ValueType(), true, kNoSuperType, false);
    let kRefType = kWasmExternRef.base.to_ValueType();
    if TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes_guard.begin() {
        *TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes.start() = [kRefType, kWasmI32.to_ValueType()];
        TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes_guard.end();
    }
    // WasmRef ref_deopt(int32_t i32) {
    //   static int count = 0;
    //   if (++count == kDeoptLoopCount) {
    //      callback(i32);
    //   }
    //   return (ExternRef)new WasmArrayNewDefault(type_index, 2);
    // }
    if TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt_guard.begin() {
        {
            <basic_string<i8>>::ctor_0(
                &raw mut (*TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p()).name,
                c"ref_deopt".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            (*TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p()).signature =
                TestTestFastJSWasmCall_LazyDeopt_RefResult_sig_q_i.p();
            let t_2: [ValueType; 1] = [kWasmI32.to_ValueType()];
            vector_ValueType::__Cr_ctor_T_494ed(
                &raw mut (*TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p()).locals,
                initializer_list::<ValueType> { __begin_: &raw const t_2 as *const ValueType, __size_: 1 },
            );
            vector_JsType::__Cr_ctor_T_25fe7(
                &raw mut (*TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p()).code,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprI32Const as u8,
                        (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                        kExprI32Const as u8,
                        (8 & (1u8 << 7).wrapping_sub(1)) | 0x80,
                        (((1032i32 >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((1032i32 >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((1032i32 >> 28) & ((1 << 7) - 1)) as u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), false) as u8,
                        0u8,
                        0u8,
                        kExprI32Const as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kExprI32Add as u8,
                        kExprLocalTee as u8,
                        1u8,
                        LoadStoreOpcodeOf(MachineType::Int32(), true) as u8,
                        0u8,
                        0u8,
                        kExprBlock as u8,
                        kVoidCode,
                        kExprLocalGet as u8,
                        1u8,
                        kExprI32Const as u8,
                        ((kDeoptLoopCount & ((1 << 7) - 1)) | 0x80) as u8,
                        (((kDeoptLoopCount >> 7) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((kDeoptLoopCount >> 14) & ((1 << 7) - 1)) | 0x80) as u8,
                        (((kDeoptLoopCount >> 21) & ((1 << 7) - 1)) | 0x80) as u8,
                        ((kDeoptLoopCount >> 28) & ((1 << 7) - 1)) as u8,
                        kExprI32Ne as u8,
                        kExprBrIf as u8,
                        0u8,
                        kExprLocalGet as u8,
                        0u8,
                        kExprCallFunction as u8,
                        0u8,
                        kExprDrop as u8,
                        kExprEnd as u8,
                        kExprLocalGet as u8,
                        0u8,
                        kGCPrefix as u8,
                        kExprArrayNewDefault as u8,
                        ToByte_ModuleTypeIndex(type_index),
                        kGCPrefix as u8,
                        kExprExternConvertAny as u8,
                    ] as *const [u8; 49] as *const u8,
                    __size_: 49,
                },
            );
        }
        rt::at_exit!(TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p());
        TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt_guard.end();
    }
    FastJSWasmCallTester::DeclareCallback(
        tester,
        c"callback".as_ptr(),
        TestTestFastJSWasmCall_LazyDeopt_RefResult_sig_q_i.p(),
        c"env".as_ptr(),
    );
    FastJSWasmCallTester::AddExportedFunction(tester, TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_3.p(), c"ref_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmGCFunction(
            tester,
            t_3.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            true,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_RefResult: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_RefResult() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_RefResult.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_RefResult),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_RefResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_RefResult.p());
}

pub static TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes: rt::Late<[ValueType; 2]> = rt::Late::zeroed();

pub static TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static TestTestFastJSWasmCall_LazyDeopt_RefResult_sig_q_i: rt::Global<Signature<ValueType>> =
    rt::Global::new(Signature::<ValueType> {
        return_count_: 1,
        parameter_count_: 1,
        reps_: TestTestFastJSWasmCall_LazyDeopt_RefResult_kTypes.p() as *const ValueType,
    });

/// WasmRef ref_deopt(int32_t i32) {
///   static int count = 0;
///   if (++count == kDeoptLoopCount) {
///      callback(i32);
///   }
///   return (ExternRef)new WasmArrayNewDefault(type_index, 2);
/// }
pub static TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt: rt::Global<ExportedFunction> = rt::Global::zeroed();

pub static TestTestFastJSWasmCall_LazyDeopt_RefResult_k_ref_deopt_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_I32Result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::DeclareCallback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::AddExportedFunction(tester, k_i32_square_deopt.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i32_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_i32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &(43 * 43 + 1),
            true,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_I32Result: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_I32Result() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_I32Result.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_I32Result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_I32Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_I32Result.p());
}

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_I64Result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::DeclareCallback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::AddExportedFunction(tester, k_i64_square_deopt.p());
    let mut args1 = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<BigInt>(v8_bigint(42))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionBigInt(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args1),
            v8_bigint((43i32 * 43 + 1) as isize),
            true,
        );
    }
    // This test would fail if the result was converted into a HeapNumber through
    // a double, losing precision.
    let mut args2 =
        __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<BigInt>(v8_bigint(1234567890))]);
    {
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_2.p(), c"i64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionBigInt(
            tester,
            t_2.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args2),
            /* (1234567890 + 1)*(1234567890 + 1)+1 */ v8_bigint(1524157877488187882),
            true,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_I64Result: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_I64Result() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_I64Result.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_I64Result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_I64Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_I64Result.p());
}

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_F32Result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::DeclareCallback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::AddExportedFunction(tester, k_f32_square_deopt.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f32_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_f32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &((43i32 * 43 + 1) as f32),
            true,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_F32Result: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_F32Result() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_F32Result.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_F32Result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_F32Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_F32Result.p());
}

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_F64Result() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::DeclareCallback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::AddExportedFunction(tester, k_f64_square_deopt.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f64_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction_f32(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            &((43i32 * 43 + 1) as f32),
            true,
            false,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_F64Result: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_F64Result() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_F64Result.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_F64Result),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_F64Result".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_F64Result.p());
}

pub unsafe fn TestTestFastJSWasmCall_LazyDeopt_VoidResult() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::DeclareCallback(tester, c"callback".as_ptr(), TestSignatures::v_d(), c"env".as_ptr());
    FastJSWasmCallTester::AddExportedFunction(tester, k_void_square_deopt.p());
    let mut args = __Cr_to_array_T_584_52ebd::<Value>(&mut [Local::<Value>::new_T_373::<Number>(v8_num(42.0))]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"void_square_deopt".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunction(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<1>(&raw mut args),
            true,
        );
    }
}

pub static register_test_TestFastJSWasmCall_LazyDeopt_VoidResult: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_LazyDeopt_VoidResult() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_LazyDeopt_VoidResult.p(),
        Some(TestTestFastJSWasmCall_LazyDeopt_VoidResult),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_LazyDeopt_VoidResult".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_LazyDeopt_VoidResult.p());
}

// Eager deoptimization tests

// Eager deoptimization tests

pub unsafe fn TestTestFastJSWasmCall_EagerDeopt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_f32_square.p());
    let result_after_deopt: f32 = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWasmFunctionWithEagerDeopt_f32(
            tester,
            t_1.live(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), c"42".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            &((42.0f64 * 42.0) as f32),
            {
                <basic_string<i8>>::ctor_0(t_3.p(), c"{x:1,y:2}".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            },
        )
    };
    rt::check!(isnan(result_after_deopt), V8_Fatal, c"std::isnan(result_after_deopt)");
}

pub static register_test_TestFastJSWasmCall_EagerDeopt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_EagerDeopt() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_EagerDeopt.p(),
        Some(TestTestFastJSWasmCall_EagerDeopt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_EagerDeopt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_EagerDeopt.p());
}

// Exception handling tests

// Exception handling tests

pub unsafe fn TestTestFastJSWasmCall_Unreachable() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_unreachable.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"unreachable".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch_void(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_eeca1(),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Unreachable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Unreachable() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Unreachable.p(),
        Some(TestTestFastJSWasmCall_Unreachable),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Unreachable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Unreachable.p());
}

pub unsafe fn TestTestFastJSWasmCall_Trap_i32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_load_i32.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"load_i32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<Integer>(v8_int(0x7fffffff)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Trap_i32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Trap_i32() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Trap_i32.p(),
        Some(TestTestFastJSWasmCall_Trap_i32),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_i32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Trap_i32.p());
}

pub unsafe fn TestTestFastJSWasmCall_Trap_i64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_load_i64.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"load_i64".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<BigInt>(v8_bigint(0x7fffffff)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Trap_i64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Trap_i64() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Trap_i64.p(),
        Some(TestTestFastJSWasmCall_Trap_i64),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_i64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Trap_i64.p());
}

pub unsafe fn TestTestFastJSWasmCall_Trap_f32() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_load_f32.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"load_f32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<Number>(v8_num(2147483647.0)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Trap_f32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Trap_f32() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Trap_f32.p(),
        Some(TestTestFastJSWasmCall_Trap_f32),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_f32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Trap_f32.p());
}

pub unsafe fn TestTestFastJSWasmCall_Trap_f64() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_load_f64.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"load_f64".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<Number>(v8_num(2147483647.0)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Trap_f64: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Trap_f64() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Trap_f64.p(),
        Some(TestTestFastJSWasmCall_Trap_f64),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_f64".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Trap_f64.p());
}

pub unsafe fn TestTestFastJSWasmCall_Trap_void() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_store_i32.p());
    let mut args = __Cr_to_array_T_584_b10eb::<Local<Value>>(&mut [
        Local::<Value>::new_T_373::<Integer>(v8_int(0x7fffffff)),
        Local::<Value>::new_T_373::<Integer>(v8_int(42)),
    ]);
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"store_i32".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckWithTryCatch_void(
            tester,
            t_1.live(),
            <__Cr_span_af3c9<Local<Value>>>::__Cr_new_T_456_04e8d::<2>(&raw mut args),
        );
    }
}

pub static register_test_TestFastJSWasmCall_Trap_void: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_Trap_void() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_Trap_void.p(),
        Some(TestTestFastJSWasmCall_Trap_void),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_Trap_void".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_Trap_void.p());
}

// BigInt

// BigInt

pub unsafe fn TestTestFastJSWasmCall_I64ArgExpectsBigInt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i64_square.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckExceptionCaught(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<Integer>(v8_int(42)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_I64ArgExpectsBigInt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I64ArgExpectsBigInt() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I64ArgExpectsBigInt.p(),
        Some(TestTestFastJSWasmCall_I64ArgExpectsBigInt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I64ArgExpectsBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I64ArgExpectsBigInt.p());
}

pub unsafe fn TestTestFastJSWasmCall_F32ArgDoesntExpectBigInt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_f32_square.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckExceptionCaught(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<BigInt>(v8_bigint(42)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_F32ArgDoesntExpectBigInt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_F32ArgDoesntExpectBigInt() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_F32ArgDoesntExpectBigInt.p(),
        Some(TestTestFastJSWasmCall_F32ArgDoesntExpectBigInt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F32ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_F32ArgDoesntExpectBigInt.p());
}

pub unsafe fn TestTestFastJSWasmCall_F64ArgDoesntExpectBigInt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_f64_square.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"f64_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckExceptionCaught(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<BigInt>(v8_bigint(42)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_F64ArgDoesntExpectBigInt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_F64ArgDoesntExpectBigInt() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_F64ArgDoesntExpectBigInt.p(),
        Some(TestTestFastJSWasmCall_F64ArgDoesntExpectBigInt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_F64ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_F64ArgDoesntExpectBigInt.p());
}

pub unsafe fn TestTestFastJSWasmCall_I32ArgDoesntExpectBigInt() {
    let _scope = rt::scoped(HandleScope::new(CcTest::isolate()));
    rt::local!(tester, FastJSWasmCallTester);
    FastJSWasmCallTester::ctor(tester);
    let _tester = rt::guard(tester);
    FastJSWasmCallTester::AddExportedFunction(tester, k_i32_square.p());
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), c"i32_square".as_ptr(), rt::zeroed!(allocator<i8>));
        FastJSWasmCallTester::CallAndCheckExceptionCaught(
            tester,
            t_1.live(),
            Local::<Value>::new_T_373::<BigInt>(v8_bigint(42)),
        );
    }
}

pub static register_test_TestFastJSWasmCall_I32ArgDoesntExpectBigInt: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFastJSWasmCall_I32ArgDoesntExpectBigInt() {
    CcTest::ctor(
        register_test_TestFastJSWasmCall_I32ArgDoesntExpectBigInt.p(),
        Some(TestTestFastJSWasmCall_I32ArgDoesntExpectBigInt),
        c"../../test/cctest/test-js-to-wasm.cc".as_ptr(),
        c"TestFastJSWasmCall_I32ArgDoesntExpectBigInt".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFastJSWasmCall_I32ArgDoesntExpectBigInt.p());
}
