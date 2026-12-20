// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-tracing.cc, src/wasm/wasm-tracing.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::{GlobalTrace, MemoryTrace, vector_WasmGlobal};
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate_262148_654848_655355, FormatSpecTemplate_262148_655355_2d9d,
    FormatSpecTemplate_262148_655355_655355, FormatSpecTemplate_262148_655355_a496, Streamable, op_shl,
    str_format_internal_FormatSpecTemplate_19611, str_format_internal_FormatSpecTemplate_fdbf1,
};
use crate::lib::third_party::abseil_cpp::absl::strings::str_format::{
    StreamFormat_const_i8_ptr_f32_u32, StreamFormat_const_i8_ptr_f64_usize, StreamFormat_const_i8_ptr_i32_db46,
    StreamFormat_const_i8_ptr_i32_e5df, StreamFormat_const_i8_ptr_u16_u16, StreamFormat_const_i8_ptr_u32_u32,
    StreamFormat_const_i8_ptr_u8_u8, StreamFormat_const_i8_ptr_usize_usize,
    StreamFormat_u32_u32_u32_u32_u32_u32_u32_u32, StreamFormat_usize,
};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::macros::{base_bit_cast_T_144_2b5b3, base_bit_cast_T_144_78137};
use crate::src::base::memory::{ReadLittleEndianValue_usize, base_ReadUnalignedValue_usize_28_77a81};
use crate::src::codegen::machine_type::{ElementSizeInBytes, MachineRepresentation, machine_representation};
use crate::src::wasm::decoder::{Decoder, Decoder_NoName};
use crate::src::wasm::value_type::{ValueKind, ValueTypeBase, is_reference, value_kind_size};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::{WasmOpcode, WasmOpcodes};
use crate::src::wasm::wasm_tier::{ExecutionTier, ExecutionTierToString};
use crate::src::wasm::wasm_value::WasmValue;

rt::thread_local! { pub static wasm_traces_object: LeakyObject<WasmTracesForTesting, 56> => |this: *mut LeakyObject<WasmTracesForTesting, 56>| unsafe {
    LeakyObject::<WasmTracesForTesting, 56>::base_ctor_233_d0465(this);
}; }

pub unsafe fn GetWasmTracesForTesting() -> *mut WasmTracesForTesting {
    LeakyObject::<WasmTracesForTesting, 56>::base_get_79fc9(wasm_traces_object.p())
}

pub unsafe fn PrintMemoryTraceValue_f64_usize(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<usize>(ptr as usize);
    let value = base_bit_cast_T_144_2b5b3::<usize, f64>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_654848_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_f64_usize(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_654848_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceValue_f32_u32(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<u32>(ptr as usize);
    let value = base_bit_cast_T_144_2b5b3::<u32, f32>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_654848_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_f32_u32(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_654848_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceValue_u8_u8(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<u8>(ptr as usize);
    let value = base_bit_cast_T_144_78137::<u8>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_655355_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_u8_u8(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_655355_655355::new(c"%4s:%u / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceValue_u32_u32(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<u32>(ptr as usize);
    let value = base_bit_cast_T_144_78137::<u32>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_655355_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_u32_u32(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_655355_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceValue_usize_usize(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<usize>(ptr as usize);
    let value = base_bit_cast_T_144_78137::<usize>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_655355_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_usize_usize(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_655355_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceValue_u16_u16(ptr: *const u8, type_str: *const i8, outs: *mut ostream) {
    let hex_value = ReadLittleEndianValue_usize::<u16>(ptr as usize);
    let value = base_bit_cast_T_144_78137::<u16>(&raw const hex_value);
    {
        let mut t_2 = rt::room!(FormatSpecTemplate_262148_655355_655355);
        rt::temp!(t_1, Streamable);
        StreamFormat_const_i8_ptr_u16_u16(
            t_1.p(),
            {
                t_2 = FormatSpecTemplate_262148_655355_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t_2
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        op_shl(outs, t_1.live());
    }
}

pub unsafe fn PrintMemoryTraceString(
    trace_entry: *const MemoryTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut ostream,
) {
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let pc = wire_bytes.begin().offset((*trace_entry).frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::IsPrefixOpcode(opcode) {
        {
            rt::temp!(t_1, Decoder);
            Decoder::ctor(t_1.p(), wire_bytes, 0);
            opcode = Decoder::read_prefixed_opcode_NoValidationTag(
                t_1.live(),
                pc,
                Decoder_NoName::new(c"prefixed opcode".as_ptr()),
            )
            .first;
        }
    }
    {
        let mut t_3 = rt::room!(FormatSpecTemplate_262148_655355_2d9d);
        rt::temp!(t_2, Streamable);
        StreamFormat_const_i8_ptr_i32_db46(
            t_2.p(),
            {
                t_3 = FormatSpecTemplate_262148_655355_2d9d::new(
                    c"%-8s func %5d:0x%-4x mem %d %-12s %s %016x val: ".as_ptr(),
                );
                &raw const t_3
            },
            ExecutionTierToString((*trace_entry).tier),
            &raw const (*trace_entry).function_index,
            &raw const (*trace_entry).frame_position,
            &raw const (*trace_entry).mem_index,
            WasmOpcodes::OpcodeName(opcode),
            if (*trace_entry).is_store {
                c"to  ".as_ptr() as *const [i8; 5]
            } else {
                c"from".as_ptr() as *const [i8; 5]
            },
            &raw const (*trace_entry).offset,
        );
        op_shl(outs, t_2.live());
    }
    match (*trace_entry).representation {
        machine_representation::kWord8 => {
            PrintMemoryTraceValue_u8_u8(&raw const (*trace_entry).value_bytes as *const u8, c"i8".as_ptr(), outs);
        }
        machine_representation::kWord16 => {
            PrintMemoryTraceValue_u16_u16(&raw const (*trace_entry).value_bytes as *const u8, c"i16".as_ptr(), outs);
        }
        machine_representation::kWord32 => {
            PrintMemoryTraceValue_u32_u32(&raw const (*trace_entry).value_bytes as *const u8, c"i32".as_ptr(), outs);
        }
        machine_representation::kWord64 => {
            PrintMemoryTraceValue_usize_usize(
                &raw const (*trace_entry).value_bytes as *const u8,
                c"i64".as_ptr(),
                outs,
            );
        }
        machine_representation::kFloat32 => {
            PrintMemoryTraceValue_f32_u32(&raw const (*trace_entry).value_bytes as *const u8, c"f32".as_ptr(), outs);
        }
        machine_representation::kFloat64 => {
            PrintMemoryTraceValue_f64_usize(&raw const (*trace_entry).value_bytes as *const u8, c"f64".as_ptr(), outs);
        }
        machine_representation::kSimd128 => {
            let addr = &raw const (*trace_entry).value_bytes as *const u8 as usize;
            let a = ReadLittleEndianValue_usize::<u32>(addr);
            let b = ReadLittleEndianValue_usize::<u32>(addr.wrapping_add(4));
            let c = ReadLittleEndianValue_usize::<u32>(addr.wrapping_add(8));
            let d = ReadLittleEndianValue_usize::<u32>(addr.wrapping_add(12));
            {
                let mut t_5 = rt::room!(str_format_internal_FormatSpecTemplate_fdbf1<655355, 655355>);
                rt::temp!(t_4, Streamable);
                StreamFormat_u32_u32_u32_u32_u32_u32_u32_u32(
                    t_4.p(),
                    {
                        t_5 = str_format_internal_FormatSpecTemplate_fdbf1::<655355, 655355>::new(
                            c"s128:%d %d %d %d / %08x %08x %08x %08x".as_ptr(),
                        );
                        &raw const t_5
                    },
                    &raw const a,
                    &raw const b,
                    &raw const c,
                    &raw const d,
                    &raw const a,
                    &raw const b,
                    &raw const c,
                    &raw const d,
                );
                op_shl(outs, t_4.live());
            }
        }
        _ => {}
    }
}

pub unsafe fn PrintGlobalTraceString(
    trace_entry: *const GlobalTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut ostream,
) {
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let pc = wire_bytes.begin().offset((*trace_entry).frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::IsPrefixOpcode(opcode) {
        {
            rt::temp!(t_1, Decoder);
            Decoder::ctor(t_1.p(), wire_bytes, 0);
            opcode = Decoder::read_prefixed_opcode_NoValidationTag(
                t_1.live(),
                pc,
                Decoder_NoName::new(c"prefixed opcode".as_ptr()),
            )
            .first;
        }
    }
    let module = NativeModule::module(native_module);
    let type_ = WasmModule::canonical_type(
        module,
        (*vector_WasmGlobal::op_index_const(&raw const (*module).globals, (*trace_entry).global_index as usize)).type_,
    );
    {
        let mut t_4 = rt::room!(FormatSpecTemplate_262148_655355_a496);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, Streamable);
        StreamFormat_const_i8_ptr_i32_e5df(
            t_2.p(),
            {
                t_4 = FormatSpecTemplate_262148_655355_a496::new(c"%-8s func %5d:0x%-4x %s %d val: %s:".as_ptr());
                &raw const t_4
            },
            ExecutionTierToString((*trace_entry).tier),
            &raw const (*trace_entry).function_index,
            &raw const (*trace_entry).frame_position,
            WasmOpcodes::OpcodeName(opcode),
            &raw const (*trace_entry).global_index,
            {
                ValueTypeBase::name(t_3.p(), &raw const type_.base);
                t_3.live()
            },
        );
        op_shl(outs, t_2.live());
    }
    if type_.base.is_numeric() {
        let value = WasmValue::new_u8_ptr(&raw const (*trace_entry).value_bytes as *const u8, type_);
        {
            rt::temp!(t_5, basic_string<i8>);
            WasmValue::to_string(t_5.p(), &raw const value);
            op_shl_i8_char_traits_i8_allocator_i8(outs, t_5.live());
        }
    } else {
        let addr = base_ReadUnalignedValue_usize_28_77a81::<usize>(
            &raw const (*trace_entry).value_bytes as *const u8 as usize,
        );
        {
            let mut t_7 = rt::room!(str_format_internal_FormatSpecTemplate_19611<655355>);
            rt::temp!(t_6, Streamable);
            StreamFormat_usize(
                t_6.p(),
                {
                    t_7 = str_format_internal_FormatSpecTemplate_19611::<655355>::new(c"0x%x".as_ptr());
                    &raw const t_7
                },
                &raw const addr,
            );
            op_shl(outs, t_6.live());
        }
    }
}

/// This struct is created in generated code, hence use low-level types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTracingInfo {
    pub offset: usize,
    pub mem_index: u32,
    /// 0 or 1
    pub is_store: u8,
    pub mem_rep: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTracingInfo {
    pub global_index: u32,
    /// 0 or 1
    pub is_store: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTraceEntry {
    pub function_index: i32,
    pub global_index: u32,
    pub frame_position: i32,
    pub tier: ExecutionTier,
    pub kind: ValueKind,
    pub is_store: bool,
    pub value_bytes: [u8; 16],
}

impl GlobalTraceEntry {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        let mut value_matches = true;
        // For references, value_bytes holds the address, which doesn't make sense
        // to compare.
        if !is_reference((*this).kind) {
            value_matches = rt::memcmp(
                &raw const (*this).value_bytes as *const rt::c_void,
                &raw const (*other).value_bytes as *const rt::c_void,
                value_kind_size((*this).kind) as usize,
            ) == 0;
        }
        (*this).function_index == (*other).function_index
            && (*this).global_index == (*other).global_index
            && (*this).is_store == (*other).is_store
            && (*this).kind == (*other).kind
            && value_matches
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTraceEntry {
    pub offset: usize,
    pub function_index: i32,
    pub mem_index: u32,
    pub frame_position: i32,
    pub tier: ExecutionTier,
    pub representation: MachineRepresentation,
    pub is_store: bool,
    pub value_bytes: [u8; 16],
}

impl MemoryTraceEntry {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).function_index == (*other).function_index
            && (*this).mem_index == (*other).mem_index
            && (*this).is_store == (*other).is_store
            && (*this).representation == (*other).representation
            && (*this).offset == (*other).offset
            && rt::memcmp(
                &raw const (*this).value_bytes as *const rt::c_void,
                &raw const (*other).value_bytes as *const rt::c_void,
                ElementSizeInBytes((*this).representation) as usize,
            ) == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracesForTesting {
    /// Store the entry structs instead of strings for more flexibility when
    /// processing the traces and the structs are smaller in size than the strings.
    pub global_trace: GlobalTrace,
    pub memory_trace: MemoryTrace,
    /// This flag decides whether the memory and global traces are stored in the
    /// above vectors or are printed to stdout.
    pub should_store_trace: bool,
}

impl WasmTracesForTesting {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { global_trace: GlobalTrace::new(), memory_trace: MemoryTrace::new(), should_store_trace: false }
    }
}
