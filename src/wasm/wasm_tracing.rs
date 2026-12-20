// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-tracing.cc, src/wasm/wasm-tracing.h

use crate::experimental::redline::fast::scope::New;
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate262148_654848, FormatSpecTemplate262148_655355,
    FormatSpecTemplate262148_655355_262148, FormatSpecTemplate262148_655355_655355, FormatSpecTemplate655355_2,
    Streamable, print_streamable,
};
use crate::lib::absl::strings::str_format::{
    stream_format, stream_format_2, stream_format_i8, stream_format_string, stream_format_u32,
};
use crate::lib::ostream::{basic_ostream, print_string};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorGlobalTraceEntry, VectorMemoryTraceEntry, VectorWasmGlobal};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::macros::{bit_cast, bit_cast_2};
use crate::src::base::memory::{read_little_endian_value, read_unaligned_value};
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::value_type::{ValueKind, ValueTypeBase, is_reference, value_kind_size};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::{WasmOpcode, WasmOpcodes};
use crate::src::wasm::wasm_tier::{ExecutionTier, execution_tier_to_string};
use crate::src::wasm::wasm_value::WasmValue;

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
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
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

pub trait Eq: Sized {
    unsafe fn eq(this: *const Self, other: *const Self) -> bool;
}

impl Eq for GlobalTraceEntry {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { GlobalTraceEntry::eq(this, other) }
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
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).function_index == (*other).function_index
            && (*this).mem_index == (*other).mem_index
            && (*this).is_store == (*other).is_store
            && (*this).representation == (*other).representation
            && (*this).offset == (*other).offset
            && rt::memcmp(
                &raw const (*this).value_bytes as *const rt::c_void,
                &raw const (*other).value_bytes as *const rt::c_void,
                element_size_in_bytes((*this).representation) as usize,
            ) == 0
    }
}

impl Eq for MemoryTraceEntry {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { MemoryTraceEntry::eq(this, other) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTracesForTesting {
    /// Store the entry structs instead of strings for more flexibility when
    /// processing the traces and the structs are smaller in size than the strings.
    pub global_trace: VectorGlobalTraceEntry,
    pub memory_trace: VectorMemoryTraceEntry,
    /// This flag decides whether the memory and global traces are stored in the
    /// above vectors or are printed to stdout.
    pub should_store_trace: bool,
}

impl WasmTracesForTesting {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            global_trace: VectorGlobalTraceEntry::new(),
            memory_trace: VectorMemoryTraceEntry::new(),
            should_store_trace: false,
        }
    }
}

impl New for WasmTracesForTesting {
    #[inline(always)]
    unsafe fn new() -> Self { WasmTracesForTesting::new() }
}

rt::thread_local! { pub static WASM_TRACES_OBJECT: LeakyObject<WasmTracesForTesting> => |this: *mut LeakyObject<WasmTracesForTesting>| unsafe {
    LeakyObject::<WasmTracesForTesting>::construct_2(this);
}; }

pub unsafe fn get_wasm_traces_for_testing() -> *mut WasmTracesForTesting {
    LeakyObject::<WasmTracesForTesting>::get(WASM_TRACES_OBJECT.p())
}

pub unsafe fn print_memory_trace_value_2<BitRepT: Copy, T: Copy>(
    ptr: *const u8,
    type_str: *const i8,
    outs: *mut basic_ostream,
) where
    FormatArgImpl: Init<T> + Init<BitRepT>,
{
    let hex_value = read_little_endian_value::<BitRepT>(ptr as usize);
    let value = bit_cast::<BitRepT, T>(&raw const hex_value);
    {
        let mut t = rt::room!(FormatSpecTemplate262148_654848);
        rt::temp!(t_2, Streamable);
        stream_format::<0x9fe00, T, BitRepT>(
            t_2.p(),
            {
                t = FormatSpecTemplate262148_654848::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        print_streamable(outs, t_2.live());
    }
}

pub unsafe fn print_memory_trace_value_u8(ptr: *const u8, type_str: *const i8, outs: *mut basic_ostream) {
    let hex_value = read_little_endian_value::<u8>(ptr as usize);
    let value = bit_cast_2::<u8>(&raw const hex_value);
    {
        let mut t = rt::room!(FormatSpecTemplate262148_655355);
        rt::temp!(t_2, Streamable);
        stream_format::<655355, u8, u8>(
            t_2.p(),
            {
                t = FormatSpecTemplate262148_655355::new(c"%4s:%u / 0x%x".as_ptr());
                &raw const t
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        print_streamable(outs, t_2.live());
    }
}

pub unsafe fn print_memory_trace_value<T: Copy>(ptr: *const u8, type_str: *const i8, outs: *mut basic_ostream)
where
    FormatArgImpl: Init<T>,
{
    let hex_value = read_little_endian_value::<T>(ptr as usize);
    let value = bit_cast_2::<T>(&raw const hex_value);
    {
        let mut t = rt::room!(FormatSpecTemplate262148_655355);
        rt::temp!(t_2, Streamable);
        stream_format::<655355, T, T>(
            t_2.p(),
            {
                t = FormatSpecTemplate262148_655355::new(c"%4s:%v / 0x%x".as_ptr());
                &raw const t
            },
            type_str,
            &raw const value,
            &raw const hex_value,
        );
        print_streamable(outs, t_2.live());
    }
}

pub unsafe fn print_memory_trace_string(
    trace_entry: *const MemoryTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut basic_ostream,
) {
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let pc = wire_bytes.begin().offset((*trace_entry).frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::is_prefix_opcode(opcode) {
        {
            rt::temp!(t, Decoder);
            Decoder::construct(t.p(), wire_bytes, 0);
            opcode = Decoder::read_prefixed_opcode_no_validation_tag(t.live(), pc).first;
        }
    }
    {
        let mut t = rt::room!(FormatSpecTemplate262148_655355_655355);
        rt::temp!(t_2, Streamable);
        stream_format_i8(
            t_2.p(),
            {
                t = FormatSpecTemplate262148_655355_655355::new(
                    c"%-8s func %5d:0x%-4x mem %d %-12s %s %016x val: ".as_ptr(),
                );
                &raw const t
            },
            execution_tier_to_string((*trace_entry).tier),
            &raw const (*trace_entry).function_index,
            &raw const (*trace_entry).frame_position,
            &raw const (*trace_entry).mem_index,
            WasmOpcodes::opcode_name(opcode),
            if (*trace_entry).is_store { rt::literal(b"to  \0") } else { rt::literal(b"from\0") },
            &raw const (*trace_entry).offset,
        );
        print_streamable(outs, t_2.live());
    }
    match (*trace_entry).representation {
        MachineRepresentation::Word8 => {
            print_memory_trace_value_u8(&raw const (*trace_entry).value_bytes as *const u8, c"i8".as_ptr(), outs);
        }
        MachineRepresentation::Word16 => {
            print_memory_trace_value::<u16>(&raw const (*trace_entry).value_bytes as *const u8, c"i16".as_ptr(), outs);
        }
        MachineRepresentation::Word32 => {
            print_memory_trace_value::<u32>(&raw const (*trace_entry).value_bytes as *const u8, c"i32".as_ptr(), outs);
        }
        MachineRepresentation::Word64 => {
            print_memory_trace_value::<usize>(
                &raw const (*trace_entry).value_bytes as *const u8,
                c"i64".as_ptr(),
                outs,
            );
        }
        MachineRepresentation::Float32 => {
            print_memory_trace_value_2::<u32, f32>(
                &raw const (*trace_entry).value_bytes as *const u8,
                c"f32".as_ptr(),
                outs,
            );
        }
        MachineRepresentation::Float64 => {
            print_memory_trace_value_2::<usize, f64>(
                &raw const (*trace_entry).value_bytes as *const u8,
                c"f64".as_ptr(),
                outs,
            );
        }
        MachineRepresentation::Simd128 => {
            let addr = &raw const (*trace_entry).value_bytes as *const u8 as usize;
            let a = read_little_endian_value::<u32>(addr);
            let b = read_little_endian_value::<u32>(addr.wrapping_add(4));
            let c = read_little_endian_value::<u32>(addr.wrapping_add(8));
            let d = read_little_endian_value::<u32>(addr.wrapping_add(12));
            {
                let mut t = rt::room!(FormatSpecTemplate655355_2<655355, 655355>);
                rt::temp!(t_2, Streamable);
                stream_format_u32(
                    t_2.p(),
                    {
                        t = FormatSpecTemplate655355_2::<655355, 655355>::new(
                            c"s128:%d %d %d %d / %08x %08x %08x %08x".as_ptr(),
                        );
                        &raw const t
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
                print_streamable(outs, t_2.live());
            }
        }
        _ => {}
    }
}

pub unsafe fn print_global_trace_string(
    trace_entry: *const GlobalTraceEntry,
    native_module: *mut NativeModule,
    outs: *mut basic_ostream,
) {
    let wire_bytes = NativeModule::wire_bytes(native_module);
    let pc = wire_bytes.begin().offset((*trace_entry).frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::is_prefix_opcode(opcode) {
        {
            rt::temp!(t, Decoder);
            Decoder::construct(t.p(), wire_bytes, 0);
            opcode = Decoder::read_prefixed_opcode_no_validation_tag(t.live(), pc).first;
        }
    }
    let module = NativeModule::module(native_module);
    let type_ = WasmModule::canonical_type(
        module,
        (*VectorWasmGlobal::index_const(&raw const (*module).globals, (*trace_entry).global_index as usize)).type_,
    );
    {
        let mut t = rt::room!(FormatSpecTemplate262148_655355_262148);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, Streamable);
        stream_format_string(
            t_2.p(),
            {
                t = FormatSpecTemplate262148_655355_262148::new(c"%-8s func %5d:0x%-4x %s %d val: %s:".as_ptr());
                &raw const t
            },
            execution_tier_to_string((*trace_entry).tier),
            &raw const (*trace_entry).function_index,
            &raw const (*trace_entry).frame_position,
            WasmOpcodes::opcode_name(opcode),
            &raw const (*trace_entry).global_index,
            {
                ValueTypeBase::name(t_3.p(), &raw const type_.base);
                t_3.live()
            },
        );
        print_streamable(outs, t_2.live());
    }
    if type_.base.is_numeric() {
        let value = WasmValue::with_raw_bytes(&raw const (*trace_entry).value_bytes as *const u8, type_);
        {
            rt::temp!(t, basic_string<i8>);
            WasmValue::to_string(t.p(), &raw const value);
            print_string(outs, t.live());
        }
    } else {
        let addr = read_unaligned_value::<usize>(&raw const (*trace_entry).value_bytes as *const u8 as usize);
        {
            let mut t = rt::room!(FormatSpecTemplate<655355>);
            rt::temp!(t_2, Streamable);
            stream_format_2(
                t_2.p(),
                {
                    t = FormatSpecTemplate::<655355>::new(c"0x%x".as_ptr());
                    &raw const t
                },
                &raw const addr,
            );
            print_streamable(outs, t_2.live());
        }
    }
}
