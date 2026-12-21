// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-tracing.cc, src/wasm/wasm-tracing.h

use crate::include::v8_maybe::New;
use crate::lib::absl::strings::internal::str_format::arg::{FormatArgImpl, Init};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate3, FormatSpecTemplate655355, FormatSpecTemplate655355_917503,
    FormatSpecTemplate_2, Streamable, print_streamable,
};
use crate::lib::absl::strings::str_format::{
    stream_format, stream_format_2, stream_format_i8, stream_format_string, stream_format_u32,
};
use crate::lib::ostream::{ostream, print_string};
use crate::lib::string::string;
use crate::lib::vector::{GlobalTrace, MemoryTrace};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::macros::{bit_cast, bit_cast_2};
use crate::src::base::memory::{read_little_endian_value, read_unaligned_value};
use crate::src::codegen::machine_type::{MachineRepresentation, element_size_in_bytes};
use crate::src::wasm::decoder::Decoder;
use crate::src::wasm::value_type::{ValueKind, is_reference, value_kind_size};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_opcodes::{WasmOpcode, WasmOpcodes};
use crate::src::wasm::wasm_tier::{ExecutionTier, execution_tier_to_string};
use crate::src::wasm::wasm_value::WasmValue;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        let mut value_matches = true;
        // For references, value_bytes holds the address, which doesn't make sense
        // to compare.
        if !is_reference(self.kind) {
            value_matches = rt::memcmp(
                self.value_bytes.p().cast::<rt::c_void>(),
                other.value_bytes.p().cast::<rt::c_void>(),
                value_kind_size(self.kind) as usize,
            ) == 0;
        }
        self.function_index == other.function_index
            && self.global_index == other.global_index
            && self.is_store == other.is_store
            && self.kind == other.kind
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
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.function_index == other.function_index
            && self.mem_index == other.mem_index
            && self.is_store == other.is_store
            && self.representation == other.representation
            && self.offset == other.offset
            && rt::memcmp(
                self.value_bytes.p().cast::<rt::c_void>(),
                other.value_bytes.p().cast::<rt::c_void>(),
                element_size_in_bytes(self.representation) as usize,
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

rt::forward!(WasmTracesForTesting as New: new() -> Self = Self::new);

pub unsafe fn print_memory_trace_string_plain(p0: *const MemoryTraceEntry, p1: *mut NativeModule, p2: *mut ostream) {
    print_memory_trace_string(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn print_global_trace_string_plain(p0: *const GlobalTraceEntry, p1: *mut NativeModule, p2: *mut ostream) {
    print_global_trace_string(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

rt::thread_local! { pub static WASM_TRACES_OBJECT: LeakyObject<WasmTracesForTesting> => |this: Ptr<LeakyObject<WasmTracesForTesting>>| unsafe {
    this.construct();
}; }

pub unsafe fn get_wasm_traces_for_testing() -> Ptr<WasmTracesForTesting> { WASM_TRACES_OBJECT.p().get() }

pub unsafe fn print_memory_trace_value_2<T: Copy, BitRepT: Copy>(ptr: Ptr<u8>, type_str: Ptr<i8>, outs: Ptr<ostream>)
where
    FormatArgImpl: Init<T> + Init<BitRepT>,
{
    let hex_value = read_little_endian_value::<BitRepT>(ptr.raw() as usize);
    let value = bit_cast::<T, _>(hex_value.p());
    let mut t = FormatSpecTemplate3::<262148, 0x9fe00, 655355>::new(c"%4s:%v / 0x%x".p());
    rt::object!(Streamable, t_2 = stream_format::<T, BitRepT, 0x9fe00>(t.p(), type_str, value.p(), hex_value.p()));
    print_streamable(outs, t_2);
}

pub unsafe fn print_memory_trace_value_u8(ptr: Ptr<u8>, type_str: Ptr<i8>, outs: Ptr<ostream>) {
    let hex_value = read_little_endian_value::<u8>(ptr.raw() as usize);
    let value = bit_cast_2(hex_value.p());
    let mut t = FormatSpecTemplate3::<262148, 655355, 655355>::new(c"%4s:%u / 0x%x".p());
    rt::object!(Streamable, t_2 = stream_format::<u8, u8, 655355>(t.p(), type_str, value.p(), hex_value.p()));
    print_streamable(outs, t_2);
}

pub unsafe fn print_memory_trace_value<T: Copy>(ptr: Ptr<u8>, type_str: Ptr<i8>, outs: Ptr<ostream>)
where
    FormatArgImpl: Init<T>,
{
    let hex_value = read_little_endian_value::<T>(ptr.raw() as usize);
    let value = bit_cast_2(hex_value.p());
    let mut t = FormatSpecTemplate3::<262148, 655355, 655355>::new(c"%4s:%v / 0x%x".p());
    rt::object!(Streamable, t_2 = stream_format::<T, T, 655355>(t.p(), type_str, value.p(), hex_value.p()));
    print_streamable(outs, t_2);
}

pub unsafe fn print_memory_trace_string(
    trace_entry: Ptr<MemoryTraceEntry>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
) {
    let wire_bytes = native_module.wire_bytes();
    let pc = wire_bytes.begin().offset(trace_entry.frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::is_prefix_opcode(opcode) {
        opcode =
            Ptr::to(&mut rt::scoped(Decoder::new(wire_bytes, 0)).0).read_prefixed_opcode_no_validation_tag(pc).first;
    }
    {
        let mut t = FormatSpecTemplate655355_917503::new(c"%-8s func %5d:0x%-4x mem %d %-12s %s %016x val: ".p());
        rt::object!(
            Streamable,
            t_2 = stream_format_i8(
                t.p(),
                execution_tier_to_string(trace_entry.tier),
                trace_entry.function_index.p(),
                trace_entry.frame_position.p(),
                trace_entry.mem_index.p(),
                WasmOpcodes::opcode_name(opcode),
                if trace_entry.is_store { Ptr::new(rt::literal(b"to  \0")) } else { Ptr::new(rt::literal(b"from\0")) },
                trace_entry.offset.p()
            )
        );
        print_streamable(outs, t_2);
    }
    match trace_entry.representation {
        MachineRepresentation::Word8 => {
            print_memory_trace_value_u8(trace_entry.value_bytes.p().cast(), c"i8".p(), outs);
        }
        MachineRepresentation::Word16 => {
            print_memory_trace_value::<u16>(trace_entry.value_bytes.p().cast(), c"i16".p(), outs);
        }
        MachineRepresentation::Word32 => {
            print_memory_trace_value::<u32>(trace_entry.value_bytes.p().cast(), c"i32".p(), outs);
        }
        MachineRepresentation::Word64 => {
            print_memory_trace_value::<usize>(trace_entry.value_bytes.p().cast(), c"i64".p(), outs);
        }
        MachineRepresentation::Float32 => {
            print_memory_trace_value_2::<f32, u32>(trace_entry.value_bytes.p().cast(), c"f32".p(), outs);
        }
        MachineRepresentation::Float64 => {
            print_memory_trace_value_2::<f64, usize>(trace_entry.value_bytes.p().cast(), c"f64".p(), outs);
        }
        MachineRepresentation::Simd128 => {
            let addr = trace_entry.value_bytes.p().cast::<u8>().raw() as usize;
            let a = read_little_endian_value::<u32>(addr);
            let b = read_little_endian_value::<u32>(addr.wrapping_add(4));
            let c = read_little_endian_value::<u32>(addr.wrapping_add(8));
            let d = read_little_endian_value::<u32>(addr.wrapping_add(12));
            let mut t = FormatSpecTemplate_2::<655355, 655355>::new(c"s128:%d %d %d %d / %08x %08x %08x %08x".p());
            rt::object!(
                Streamable,
                t_2 = stream_format_u32(t.p(), a.p(), b.p(), c.p(), d.p(), a.p(), b.p(), c.p(), d.p())
            );
            print_streamable(outs, t_2);
        }
        _ => {}
    }
}

pub unsafe fn print_global_trace_string(
    trace_entry: Ptr<GlobalTraceEntry>,
    native_module: Ptr<NativeModule>,
    outs: Ptr<ostream>,
) {
    let wire_bytes = native_module.wire_bytes();
    let pc = wire_bytes.begin().offset(trace_entry.frame_position as isize);
    let mut opcode = *pc as WasmOpcode;
    if WasmOpcodes::is_prefix_opcode(opcode) {
        opcode =
            Ptr::to(&mut rt::scoped(Decoder::new(wire_bytes, 0)).0).read_prefixed_opcode_no_validation_tag(pc).first;
    }
    let module = native_module.module();
    let type_ = module.canonical_type(module.globals.index(trace_entry.global_index as usize).type_);
    {
        let mut t = FormatSpecTemplate655355::<262148, 655355, 524292>::new(c"%-8s func %5d:0x%-4x %s %d val: %s:".p());
        let a = execution_tier_to_string(trace_entry.tier);
        let a_2 = WasmOpcodes::opcode_name(opcode);
        rt::object!(string, t_2 = type_.name());
        rt::object!(
            Streamable,
            t_3 = stream_format_string(
                t.p(),
                a,
                trace_entry.function_index.p(),
                trace_entry.frame_position.p(),
                a_2,
                trace_entry.global_index.p(),
                t_2
            )
        );
        print_streamable(outs, t_3);
    }
    if type_.is_numeric() {
        let value = WasmValue::with_raw_bytes(trace_entry.value_bytes.p().cast(), type_);
        rt::object!(string, t = value.to_string());
        print_string(outs, t);
    } else {
        let addr = read_unaligned_value::<usize>(trace_entry.value_bytes.p().cast::<u8>().raw() as usize);
        let mut t = FormatSpecTemplate::<655355>::new(c"0x%x".p());
        rt::object!(Streamable, t_2 = stream_format_2(t.p(), addr.p()));
        print_streamable(outs, t_2);
    }
}
