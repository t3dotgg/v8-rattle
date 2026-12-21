// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/decoder.h

use std::ptr;
use crate::builtin::__va_list_tag;
use crate::lib::array::array;
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::base::logging::{check_lt, unreachable};
use crate::src::base::memory::read_little_endian_value;
use crate::src::base::strings::vsnprintf;
use crate::src::base::vector::Vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::base::bits::{
    count_trailing_zeros_non_zero_u16, count_trailing_zeros_non_zero_u32, count_trailing_zeros_non_zero_usize,
};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::utils::printf;
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::{WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{EXPR_UNREACHABLE, WasmOpcode};
use crate::src::wasm::wasm_result::{Result, WasmError};
use rt::{Place as _, Ptr, Text as _};

macro_rules! trace_if {
    ($cond:expr, $a:expr, $a_2:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_value()
            && !matches!($cond, crate::src::wasm::decoder::TraceFlag::NoTrace)
        {
            crate::src::utils::utils::printf($a, rt::va!($a_2));
        }
    };
    ($cond:expr, $a:expr, $a_2:expr, $a_3:expr) => {
        if crate::src::flags::flags::FlagValues::TRACE_WASM_DECODER.to_value()
            && !matches!($cond, crate::src::wasm::decoder::TraceFlag::NoTrace)
        {
            crate::src::utils::utils::printf($a, rt::va!($a_2, $a_3));
        }
    };
}
pub(crate) use trace_if;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ITracer {
    pub vptr: Ptr<rt::Table>,
}

impl ITracer {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(I_TRACER_VTABLE)) } }
}

pub static NO_TRACE: rt::Const<Ptr<ITracer>> = rt::Const::new(Ptr::null());

impl ITracer {
    /// Hooks for extracting byte offsets of things.
    #[inline(always)]
    pub unsafe fn type_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).type_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn import_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).import_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn imports_done(&self, module: Ptr<WasmModule>) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).imports_done)(self.p().raw(), module.raw())
    }

    #[inline(always)]
    pub unsafe fn table_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).table_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn memory_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).memory_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn tag_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).tag_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn global_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).global_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn start_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).start_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn element_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).element_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn data_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).data_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn string_offset(&self, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).string_offset)(self.p().raw(), offset)
    }

    #[inline(always)]
    pub unsafe fn rec_group_offset(&self, offset: u32, group_size: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).rec_group_offset)(self.p().raw(), offset, group_size)
    }

    /// Hooks for annotated hex dumps.
    #[inline(always)]
    pub unsafe fn bytes(&self, start: Ptr<u8>, count: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).bytes)(self.p().raw(), start.raw(), count)
    }

    #[inline(always)]
    pub unsafe fn description(&self, desc: Ptr<i8>) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description)(self.p().raw(), desc.raw())
    }

    #[inline(always)]
    pub unsafe fn description_with_length(&self, desc: Ptr<i8>, length: usize) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_2)(self.p().raw(), desc.raw(), length)
    }

    #[inline(always)]
    pub unsafe fn description_u32(&self, number: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_3)(self.p().raw(), number)
    }

    #[inline(always)]
    pub unsafe fn description_usize(&self, number: usize) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_4)(self.p().raw(), number)
    }

    #[inline(always)]
    pub unsafe fn description_value_type(&self, type_: ValueType) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_5)(self.p().raw(), rt::same_bytes(type_))
    }

    #[inline(always)]
    pub unsafe fn description_heap_type(&self, type_: HeapType) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_6)(self.p().raw(), rt::same_bytes(type_))
    }

    #[inline(always)]
    pub unsafe fn description_function_sig(&self, sig: Ptr<FunctionSig>) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).description_7)(self.p().raw(), sig.raw())
    }

    #[inline(always)]
    pub unsafe fn next_line(&self) { ((*self.p().cast::<Ptr<ITracerVtable>>()).next_line)(self.p().raw()) }

    #[inline(always)]
    pub unsafe fn next_line_if_full(&self) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).next_line_if_full)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn next_line_if_non_empty(&self) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).next_line_if_non_empty)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn initializer_expression(&self, start: Ptr<u8>, end: Ptr<u8>, expected_type: ValueType) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).initializer_expression)(
            self.p().raw(),
            start.raw(),
            end.raw(),
            rt::same_bytes(expected_type),
        )
    }

    #[inline(always)]
    pub unsafe fn function_body(&self, func: Ptr<WasmFunction>, start: Ptr<u8>) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).function_body)(self.p().raw(), func.raw(), start.raw())
    }

    #[inline(always)]
    pub unsafe fn function_name(&self, func_index: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).function_name)(self.p().raw(), func_index)
    }

    #[inline(always)]
    pub unsafe fn name_section(&self, start: Ptr<u8>, end: Ptr<u8>, offset: u32) {
        ((*self.p().cast::<Ptr<ITracerVtable>>()).name_section)(self.p().raw(), start.raw(), end.raw(), offset)
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ITracerVtable {
    pub type_offset: unsafe fn(*mut ITracer, u32),
    pub import_offset: unsafe fn(*mut ITracer, u32),
    pub imports_done: unsafe fn(*mut ITracer, *const WasmModule),
    pub table_offset: unsafe fn(*mut ITracer, u32),
    pub memory_offset: unsafe fn(*mut ITracer, u32),
    pub tag_offset: unsafe fn(*mut ITracer, u32),
    pub global_offset: unsafe fn(*mut ITracer, u32),
    pub start_offset: unsafe fn(*mut ITracer, u32),
    pub element_offset: unsafe fn(*mut ITracer, u32),
    pub data_offset: unsafe fn(*mut ITracer, u32),
    pub string_offset: unsafe fn(*mut ITracer, u32),
    pub rec_group_offset: unsafe fn(*mut ITracer, u32, u32),
    pub bytes: unsafe fn(*mut ITracer, *const u8, u32),
    pub description: unsafe fn(*mut ITracer, *const i8),
    pub description_2: unsafe fn(*mut ITracer, *const i8, usize),
    pub description_3: unsafe fn(*mut ITracer, u32),
    pub description_4: unsafe fn(*mut ITracer, usize),
    pub description_5: unsafe fn(*mut ITracer, u32),
    pub description_6: unsafe fn(*mut ITracer, u32),
    pub description_7: unsafe fn(*mut ITracer, *const FunctionSig),
    pub next_line: unsafe fn(*mut ITracer),
    pub next_line_if_full: unsafe fn(*mut ITracer),
    pub next_line_if_non_empty: unsafe fn(*mut ITracer),
    pub initializer_expression: unsafe fn(*mut ITracer, *const u8, *const u8, u32),
    pub function_body: unsafe fn(*mut ITracer, *const WasmFunction, *const u8),
    pub function_name: unsafe fn(*mut ITracer, u32),
    pub name_section: unsafe fn(*mut ITracer, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut ITracer),
    pub delete: unsafe fn(*mut ITracer),
}

pub static I_TRACER_VTABLE: rt::Const<(rt::VTable<ITracerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ITracerVtable {
        type_offset: |p0, p1| rt::pure_virtual(),
        import_offset: |p0, p1| rt::pure_virtual(),
        imports_done: |p0, p1| rt::pure_virtual(),
        table_offset: |p0, p1| rt::pure_virtual(),
        memory_offset: |p0, p1| rt::pure_virtual(),
        tag_offset: |p0, p1| rt::pure_virtual(),
        global_offset: |p0, p1| rt::pure_virtual(),
        start_offset: |p0, p1| rt::pure_virtual(),
        element_offset: |p0, p1| rt::pure_virtual(),
        data_offset: |p0, p1| rt::pure_virtual(),
        string_offset: |p0, p1| rt::pure_virtual(),
        rec_group_offset: |p0, p1, p2| rt::pure_virtual(),
        bytes: |p0, p1, p2| rt::pure_virtual(),
        description: |p0, p1| rt::pure_virtual(),
        description_2: |p0, p1, p2| rt::pure_virtual(),
        description_3: |p0, p1| rt::pure_virtual(),
        description_4: |p0, p1| rt::pure_virtual(),
        description_5: |p0, p1| rt::pure_virtual(),
        description_6: |p0, p1| rt::pure_virtual(),
        description_7: |p0, p1| rt::pure_virtual(),
        next_line: |p0| rt::pure_virtual(),
        next_line_if_full: |p0| rt::pure_virtual(),
        next_line_if_non_empty: |p0| rt::pure_virtual(),
        initializer_expression: |p0, p1, p2, p3| rt::pure_virtual(),
        function_body: |p0, p1, p2| rt::pure_virtual(),
        function_name: |p0, p1| rt::pure_virtual(),
        name_section: |p0, p1, p2, p3| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// A helper utility to decode bytes, integers, fields, varints, etc, from
/// a buffer of bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Decoder {
    pub vptr: Ptr<rt::Table>,
    pub start: Ptr<u8>,
    pub pc: Ptr<u8>,
    pub end: Ptr<u8>,
    /// The offset of the current buffer in the module. Needed for streaming.
    pub buffer_offset: u32,
    pub error: WasmError,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoValidationTag {
    pub _empty: u8,
}

impl NoValidationTag {
    pub const VALIDATE: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FullValidationTag {
    pub _empty: u8,
}

impl FullValidationTag {
    pub const VALIDATE: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderNoName {
    pub _empty: u8,
}

impl DecoderNoName {
    /// NOLINT(runtime/explicit)
    #[inline]
    pub unsafe fn new(p1: Ptr<i8>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn to_str(self) -> Ptr<i8> { unreachable!() }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TraceFlag {
    Trace = 1,
    NoTrace = 0,
}

impl TraceFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Trace as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Decoder {
    #[inline]
    pub unsafe fn with_start(start: Ptr<u8>, end: Ptr<u8>, buffer_offset: u32) -> Self {
        let this = rt::room!(Self);
        this.construct(start, start, end, buffer_offset);
        this
    }

    #[inline]
    pub unsafe fn new(bytes: Vector<u8>, buffer_offset: u32) -> Self {
        Self::with_start(bytes.begin(), bytes.end(), buffer_offset)
    }

    #[inline]
    pub unsafe fn construct(&self, start: Ptr<u8>, pc: Ptr<u8>, end: Ptr<u8>, buffer_offset: u32) {
        self.m().vptr = Ptr::new(rt::table!(DECODER_VTABLE));
        self.m().start = start;
        self.m().pc = pc;
        self.m().end = end;
        self.m().buffer_offset = buffer_offset;
        self.m().error = WasmError::new();
        rt::dcheck!(start <= pc);
        rt::dcheck!(pc <= end);
        rt::dcheck!(rt::ptr_diff(end, start) as u32 as isize == rt::ptr_diff(end, start));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DECODER_VTABLE));
        self.error.destroy();
    }

    /// Reads an 8-bit unsigned integer.
    #[inline]
    pub unsafe fn read_u8<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, msg: T) -> u8
    where
        Self: ReadLittleEndian<T, ValidationTag>,
    {
        <Self as ReadLittleEndian<T, ValidationTag>>::read_little_endian(self, pc, msg)
    }

    /// Reads a 32-bit unsigned integer (little endian).
    #[inline]
    pub unsafe fn read_u32<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, msg: T) -> u32
    where
        Self: ReadLittleEndian_2<T, ValidationTag>,
    {
        <Self as ReadLittleEndian_2<T, ValidationTag>>::read_little_endian(self, pc, msg)
    }

    /// Reads a 64-bit unsigned integer (little endian).
    #[inline]
    pub unsafe fn read_u64<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, msg: T) -> usize
    where
        Self: ReadLittleEndian_3<T, ValidationTag>,
    {
        <Self as ReadLittleEndian_3<T, ValidationTag>>::read_little_endian(self, pc, msg)
    }

    /// Reads a variable-length unsigned integer (little endian). Returns the read
    /// value and the number of bytes read.
    #[inline]
    pub unsafe fn read_u32v<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, name: T) -> pair<u32, u32>
    where
        Self: ReadLeb_2<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>,
    {
        <Self as ReadLeb_2<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>>::read_leb(self, pc, name)
    }

    /// Reads a variable-length signed integer (little endian). Returns the read
    /// value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i32v<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, name: T) -> pair<i32, u32>
    where
        Self: ReadLeb_3<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>,
    {
        <Self as ReadLeb_3<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>>::read_leb(self, pc, name)
    }

    /// Reads a variable-length unsigned integer (little endian). Returns the read
    /// value and the number of bytes read.
    #[inline]
    pub unsafe fn read_u64v<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, name: T) -> pair<usize, u32>
    where
        Self: ReadLeb_4<T, ValidationTag>,
    {
        <Self as ReadLeb_4<T, ValidationTag>>::read_leb(self, pc, name)
    }

    /// Reads a variable-length signed integer (little endian). Returns the read
    /// value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i64v<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32>
    where
        Self: ReadLeb<T, ValidationTag, 64, 64, usize, 64>,
    {
        <Self as ReadLeb<T, ValidationTag, 64, 64, usize, 64>>::read_leb(self, pc, name)
    }

    /// Reads a variable-length 33-bit signed integer (little endian). Returns the
    /// read value and the number of bytes read.
    #[inline]
    pub unsafe fn read_i33v<ValidationTag: Copy, T: Copy>(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32>
    where
        Self: ReadLeb<T, ValidationTag, 33, 33, u16, 0>,
    {
        <Self as ReadLeb<T, ValidationTag, 33, 33, u16, 0>>::read_leb(self, pc, name)
    }

    #[inline(never)]
    pub unsafe fn errorf_with_3_args<Args0: Copy, Args1: Copy, Args2: Copy>(
        &self,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) where
        Self: ErrorfStr<Args0, Args1, Args2>,
    {
        <Self as ErrorfStr<Args0, Args1, Args2>>::errorf(self, self.pc_offset(), format, args, args_2, args_3);
    }

    #[inline(never)]
    pub unsafe fn errorf_with_2_args<Args0: Copy, Args1: Copy>(&self, format: Ptr<i8>, args: Args0, args_2: Args1)
    where
        Self: ErrorfWithArgs<Args0, Args1>,
    {
        <Self as ErrorfWithArgs<Args0, Args1>>::errorf(self, self.pc_offset(), format, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn errorf<Args1: Copy, Args2: Copy>(
        &self,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: Args1,
        args_3: Args2,
        args_4: Ptr<i8>,
    ) where
        Self: ErrorfStrU32<Args1, Args2>,
    {
        <Self as ErrorfStrU32<Args1, Args2>>::errorf(self, self.pc_offset(), format, args, args_2, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn errorf_with_arg<Args0: Copy>(&self, format: Ptr<i8>, args: Args0)
    where
        Self: Errorf<Args0>,
    {
        <Self as Errorf<Args0>>::errorf(self, self.pc_offset(), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_str_with_4_args<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
        args_4: Args3,
    ) where
        Self: ErrorfStrWithArgs<Args0, Args1, Args2, Args3>,
    {
        <Self as ErrorfStrWithArgs<Args0, Args1, Args2, Args3>>::errorf(
            self,
            self.pc_offset_with_pc(pc),
            format,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_str_with_2_args<Args0: Copy, Args1: Copy>(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
    ) where
        Self: ErrorfWithArgs<Args0, Args1>,
    {
        <Self as ErrorfWithArgs<Args0, Args1>>::errorf(self, self.pc_offset_with_pc(pc), format, args, args_2);
    }

    #[inline(never)]
    pub unsafe fn errorf_str<Args0: Copy, Args1: Copy, Args3: Copy>(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Ptr<i8>,
        args_4: Args3,
        args_5: Ptr<i8>,
    ) where
        Self: ErrorfStrI32<Args0, Args1, Args3>,
    {
        <Self as ErrorfStrI32<Args0, Args1, Args3>>::errorf(
            self,
            self.pc_offset_with_pc(pc),
            format,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_str_with_3_args<Args0: Copy, Args1: Copy, Args2: Copy>(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Args2,
    ) where
        Self: ErrorfStr<Args0, Args1, Args2>,
    {
        <Self as ErrorfStr<Args0, Args1, Args2>>::errorf(
            self,
            self.pc_offset_with_pc(pc),
            format,
            args,
            args_2,
            args_3,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_str_with_arg<Args0: Copy>(&self, pc: Ptr<u8>, format: Ptr<i8>, args: Args0)
    where
        Self: Errorf<Args0>,
    {
        <Self as Errorf<Args0>>::errorf(self, self.pc_offset_with_pc(pc), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u8(&self, offset: u32, format: Ptr<i8>, args: u8, args_2: u8) {
        self.verrorf(offset, format, rt::va!(args as i32, args_2 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32(&self, offset: u32, format: Ptr<i8>, args: u8) {
        self.verrorf(offset, format, rt::va!(args as i32));
    }

    /// Converts the given value to a {Result}, copying the error if necessary.
    #[inline]
    pub unsafe fn to_result<T: Copy>(&self, ret: Ptr<Result<T>>, val: Ptr<T>)
    where
        Result<T>: New + NewWithValue<Ptr<T>>,
    {
        if self.failed() {
            if FlagValues::TRACE_WASM_DECODER.to_value() {
                printf(c"Result error: %s\n".p(), rt::va!(self.error.message().c_str()));
            }
            *ret.m() = { <Result<T> as New>::new(Ptr::to(&mut rt::scoped(WasmError::new_copy(self.error.p())).0)) };
            return;
        }
        *ret.m() = <Result<T> as NewWithValue<Ptr<T>>>::new(val);
    }

    #[inline]
    pub unsafe fn consume_little_endian<const N: bool>(&self, name: Ptr<i8>) -> u8 {
        trace_if!(TraceFlag::from_raw(N as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        if !self.check_available(size_of::<u8>() as u32) {
            self.trace_off_end();
            self.m().pc = self.end;
            return 0;
        }
        let val = self.read_little_endian_u8_no_validation_tag(self.pc, DecoderNoName::new(name));
        self.trace_byte_range(self.pc, self.pc.add(size_of::<u8>()));
        trace_if!(TraceFlag::from_raw(N as u8), c"= %d\n".p(), val as i32);
        self.m().pc = self.pc.add(size_of::<u8>());
        val
    }

    /// The implementation of LEB-decoding; returns the value and the number of
    /// bytes read.
    #[inline(always)]
    pub unsafe fn read_leb_i32_full_validation_tag<const N: bool>(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<i32, u32> {
        trace_if!(TraceFlag::from_raw(N as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        // Fast path for single-byte integers.
        if (!FullValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(N as u8), c"%02x ".p(), *pc as i32);
            let mut result = *pc as i32;
            // Perform sign extension.
            let sign_ext_shift = (8 * size_of::<i32>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(N as u8), c"= %li\n".p(), result as isize);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<i32, u32>::new_i32();
        if !matches!(TraceFlag::from_raw(N as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value() {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte::<N>(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self.read_leb_swar_i32::<FullValidationTag, _, { FullValidationTag::VALIDATE }, true>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_full_validation_tag<const SIZE_IN_BITS: usize, const N: i32, T: Copy, const M: i32>(
        &self,
        pc: Ptr<u8>,
        name: Ptr<i8>,
    ) -> pair<isize, u32>
    where
        Self: ReadLebSwar<Ptr<i8>, FullValidationTag, SIZE_IN_BITS, T, { FullValidationTag::VALIDATE }, true, M>,
    {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        // Fast path for single-byte integers.
        if (!FullValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), result);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<isize, u32>::new_isize();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_isize_full_validation_tag::<N>(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(&mut <Self as ReadLebSwar<
                Ptr<i8>,
                FullValidationTag,
                SIZE_IN_BITS,
                T,
                { FullValidationTag::VALIDATE },
                true,
                M,
            >>::read_leb_swar(self, pc, name)));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_isize_no_validation_tag<const SIZE_IN_BITS: usize, const N: i32, T: Copy, const M: i32>(
        &self,
        pc: Ptr<u8>,
        name: DecoderNoName,
    ) -> pair<isize, u32>
    where
        Self: ReadLebSwar<DecoderNoName, NoValidationTag, SIZE_IN_BITS, T, { NoValidationTag::VALIDATE }, false, M>,
    {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name.to_str());
        // Fast path for single-byte integers.
        if (!NoValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let mut result = *pc as isize;
            // Perform sign extension.
            let sign_ext_shift = (8 * size_of::<isize>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), result);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<isize, u32>::new_isize();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_isize_no_validation_tag::<N>(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(&mut <Self as ReadLebSwar<
                DecoderNoName,
                NoValidationTag,
                SIZE_IN_BITS,
                T,
                { NoValidationTag::VALIDATE },
                false,
                M,
            >>::read_leb_swar(self, pc, name)));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb<const N: bool>(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<u32, u32> {
        trace_if!(TraceFlag::from_raw(N as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        // Fast path for single-byte integers.
        if (!FullValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(N as u8), c"%02x ".p(), *pc as i32);
            let result = *pc as u32;
            trace_if!(TraceFlag::from_raw(N as u8), c"= %lu\n".p(), result as usize);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<u32, u32>::new_u32();
        if !matches!(TraceFlag::from_raw(N as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value() {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_u32_full_validation_tag::<N>(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self
                    .read_leb_swar_u32_u16::<FullValidationTag, _, { FullValidationTag::VALIDATE }, true>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte_no_is_signed<const N: i32>(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        (byte as u32) < 1 << (N - ((N + 6) / 7 - 1) * 7)
    }

    #[inline(always)]
    pub unsafe fn is_valid_leb_last_byte<const N: i32>(byte: u8) -> bool {
        // The final (kMaxLength-th) byte of an N-bit LEB128 encodes only the
        // remaining {kUsedBits} bits; e.g. for a 32-bit LEB128 (kMaxLength == 5):
        //   kUsedBits = 4  (== 32 - (5 - 1) * 7)
        // - For unsigned values, bit 7 (continuation bit) and bits [kUsedBits .. 6]
        //   must all be 0, i.e. {byte < (1U << kUsedBits)}.
        // - For signed values, bit 7 must be 0 and the unused bits [kUsedBits .. 6]
        //   must sign-extend the highest used payload bit (bit kUsedBits - 1).
        //   In {u ^ (u << 1)}:
        //   * bit 8 equals bit 7 of {byte} (since bit 8 of {u} is 0), so masking
        //     with 0x100U checks that the continuation bit is 0;
        //   * each bit i in [kUsedBits .. 6] is 0 iff bit i of {byte} equals bit
        //     (i - 1), so masking with (0x7fU & (0xffU << kUsedBits)) checks that
        //     all unused payload bits equal bit (kUsedBits - 1).
        let invalid_mask: u32 = 0x100 | (0x7f & (0xff << (N - ((N + 6) / 7 - 1) * 7)));
        let u = byte as u32;
        ((u ^ (u << 1)) & invalid_mask) == 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_usize_no_validate(word: usize, terminators: usize) -> bool {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        // DCHECK(valid);
        true
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar(word: u16, terminators: u16) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_usize_validate<const SIZE_IN_BITS: usize, const IS_SIGNED: bool, const N: i32>(
        word: usize,
        terminators: usize,
    ) -> bool
    where
        Self: IsValidLebLastByte<SIZE_IN_BITS, IS_SIGNED, N>,
    {
        // If any of bytes 0..3 terminates, no extra-bits check is needed:
        // substitute 0 (always valid) so both length-overflow (byte 4 bit 7) and
        // extra-bits validation collapse into a single branchless check.
        let last_byte = if terminators as u32 != 0 { 0i32 } else { (word >> 32) as u8 as i32 } as u8;
        let valid = <Self as IsValidLebLastByte<SIZE_IN_BITS, IS_SIGNED, N>>::is_valid_leb_last_byte(last_byte);
        valid
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_u32(word: u32, terminators: u32) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    #[inline(always)]
    pub unsafe fn can_decode_leb_swar_usize_64(word: usize, terminators: usize) -> bool {
        // Narrow SWAR load (2B for 32/33-bit LEB, or 4B/8B for 64-bit LEB): any
        // terminator in {word} fits in the target type without overflowing.
        terminators != 0
    }

    /// Packs the low 7 payload bits of each byte in {word} into a contiguous
    /// integer via pairwise SWAR stages:
    ///   bytes:    [.ddddddd .ccccccc .bbbbbbb .aaaaaaa]
    ///   pairs:    [..dddddd dccccccc ..bbbbbb baaaaaaa]  (14-bit halves)
    ///   gathered: [....dddd dddccccc ccbbbbbb baaaaaaa]  (28 contiguous bits)
    #[inline(always)]
    pub unsafe fn gather_leb_bytes(word: u16) -> usize {
        let low = word as u32;
        let pairs = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        pairs as usize
    }

    /// Multi-byte LEB decoding is split into V8_PRESERVE_MOST functions chained
    /// via V8_MUSTTAIL:
    /// 1. {read_leb_swar}: branchless SWAR decode over a {SwarWord} load
    ///    (starting with {uint16_t} for 2B u32v/i33v or {uint32_t} for <= 4B u64v
    ///    to avoid callee-saved register spills on the common short cases, then
    ///    chaining to {uint64_t} for up to 8 bytes).
    /// 2. {read_leb_byte_by_byte}: cold byte-by-byte loop for < 8-byte buffer
    ///    tails near {end}, 9..10-byte 64-bit LEBs, --trace-wasm-decoder, and
    ///    error reporting. Isolating {errorf}/{error} here prevents their
    ///    argument-register setup from forcing callee-saved register spills in
    ///    {read_leb_swar}.
    #[inline(never)]
    pub unsafe fn read_leb_swar_i32<ValidationTag: Copy, T: Copy, const N: bool, const M: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<i32, u32>
    where
        Self:
            CanDecodeLebSwar<32, true, M> + ReadLebByteByByte_4<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>,
    {
        let swar_width = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<usize>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let word = read_little_endian_value::<usize>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 0x8080808080808000;
            if <Self as CanDecodeLebSwar<32, true, M>>::can_decode_leb_swar(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_usize(terminators) >> 3) + 1;
                let gathered = Self::gather_leb_bytes_32(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair::with_u1((gathered.wrapping_shl(shift) as isize).wrapping_shr(shift) as i32, length);
            }
        }
        <Self as ReadLebByteByByte_4<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>>::read_leb_byte_by_byte(
            self, pc, name,
        )
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar<
        ValidationTag: Copy,
        const SIZE_IN_BITS: usize,
        T: Copy,
        const N: bool,
        const M: bool,
        const K: i32,
    >(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<isize, u32>
    where
        Self: CanDecodeLebSwar<SIZE_IN_BITS, true, M>
            + GatherLebBytes<SIZE_IN_BITS>
            + ReadLebByteByByte<T, ValidationTag, SIZE_IN_BITS, K>,
    {
        let swar_width = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<usize>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let word = read_little_endian_value::<usize>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 0x8080808080808000;
            if <Self as CanDecodeLebSwar<SIZE_IN_BITS, true, M>>::can_decode_leb_swar(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_usize(terminators) >> 3) + 1;
                let gathered = <Self as GatherLebBytes<SIZE_IN_BITS>>::gather_leb_bytes(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair::with_u1((gathered.wrapping_shl(shift) as isize).wrapping_shr(shift), length);
            }
        }
        <Self as ReadLebByteByByte<T, ValidationTag, SIZE_IN_BITS, K>>::read_leb_byte_by_byte(self, pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_isize<ValidationTag: Copy, T: Copy, const N: bool, const M: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<isize, u32>
    where
        Self: CanDecodeLebSwar<33, true, M> + ReadLebByteByByte<T, ValidationTag, 33, 33>,
    {
        let swar_width = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<u16>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let word = read_little_endian_value::<u16>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 32768;
            if Self::can_decode_leb_swar(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_u16(terminators) >> 3) + 1;
                let gathered = Self::gather_leb_bytes(word);
                // For signed LEBs, {word} was gathered unmasked in parallel with
                // {ctz}; a single 64-bit shift pair both discards trailing bytes
                // above {7 * length} bits and sign-extends bit (7 * length - 1).
                let shift: u32 = 64u32.wrapping_sub(7u32.wrapping_mul(length));
                return pair::with_u1((gathered.wrapping_shl(shift) as isize).wrapping_shr(shift), length);
            }
        }
        self.read_leb_swar::<ValidationTag, 33, _, N, M, 33>(pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_usize<ValidationTag: Copy, T: Copy, const N: bool, const M: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<u32, u32>
    where
        Self:
            CanDecodeLebSwar<32, false, M> + ReadLebByteByByte_2<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>,
    {
        let swar_width = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<usize>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let mut word = read_little_endian_value::<usize>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 0x8080808080808000;
            if <Self as CanDecodeLebSwar<32, false, M>>::can_decode_leb_swar(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_usize(terminators) >> 3) + 1;
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_32(word);
                return pair::with_u1(gathered as u32, length);
            }
        }
        <Self as ReadLebByteByByte_2<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>>::read_leb_byte_by_byte(
            self, pc, name,
        )
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_u32_u16<ValidationTag: Copy, T: Copy, const N: bool, const M: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<u32, u32>
    where
        Self:
            CanDecodeLebSwar<32, false, M> + ReadLebByteByByte_2<T, ValidationTag, { TraceFlag::NoTrace as u8 }, false>,
    {
        let swar_width = size_of::<u16>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<u16>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let mut word = read_little_endian_value::<u16>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 32768;
            if Self::can_decode_leb_swar(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_u16(terminators) >> 3) + 1;
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes(word);
                return pair::with_u1(gathered as u32, length);
            }
        }
        self.read_leb_swar_u32_usize::<ValidationTag, _, N, M>(pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_u32<ValidationTag: Copy, T: Copy, const N: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<usize, u32>
    where
        Self: ReadLebByteByByte_3<T, ValidationTag>,
    {
        let swar_width = size_of::<u32>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<u32>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let mut word = read_little_endian_value::<u32>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 2155905024;
            if Self::can_decode_leb_swar_u32(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_u32(terminators) >> 3) + 1;
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_u32(word);
                return pair::with_u1(gathered, length);
            }
        }
        self.read_leb_swar_usize_usize::<ValidationTag, _, N>(pc, name)
    }

    #[inline(never)]
    pub unsafe fn read_leb_swar_usize_usize<ValidationTag: Copy, T: Copy, const N: bool>(
        &self,
        pc: Ptr<u8>,
        name: T,
    ) -> pair<usize, u32>
    where
        Self: ReadLebByteByByte_3<T, ValidationTag>,
    {
        let swar_width = size_of::<usize>() as i32;
        // In NoValidationTag mode, reaching {read_leb_swar} implies
        // (pc[0] & 0x80) != 0, so at least 2 bytes are guaranteed in bounds; wider
        // loads (4 or 8 bytes) must still check {end - pc >= kSwarWidth} so a
        // shorter LEB near {end} never reads past the buffer.
        let must_check_bounds = N || size_of::<usize>() as i32 > 2;
        if !must_check_bounds || rt::ptr_diff(self.end, pc) >= swar_width as isize {
            // DCHECK_LE(kSwarWidth, end - pc);
            let mut word = read_little_endian_value::<usize>(pc.raw() as usize);
            // DCHECK_NE(0, word & 0x80);
            // Byte 0 is guaranteed to have its continuation bit set, so only check
            // bytes 1..kSwarWidth-1 for a terminating byte (MSB == 0). For
            // SwarWord == uint16_t, only bit 15 can be set in {terminators}, so
            // Clang folds {length} to the constant 2 without emitting {tzcnt}.
            let terminators = !word & 0x8080808080808000;
            if Self::can_decode_leb_swar_usize_64(word, terminators) {
                // DCHECK_NE(0, terminators);
                let length = (count_trailing_zeros_non_zero_usize(terminators) >> 3) + 1;
                // Zero out trailing bytes past the first terminator before gathering.
                word &= terminators ^ terminators.wrapping_sub(1);
                let gathered = Self::gather_leb_bytes_64_usize(word);
                return pair::with_u1(gathered, length);
            }
        }
        <Self as ReadLebByteByByte_3<T, ValidationTag>>::read_leb_byte_by_byte(self, pc, name)
    }

    /// Cold fallback for LEBs near {end} (< 8 bytes left in buffer), 9..10-byte
    /// 64-bit LEBs, --trace-wasm-decoder, and malformed LEBs (reporting the exact
    /// error offset and message).
    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte<const N: bool>(&self, mut pc: Ptr<u8>, name: Ptr<i8>) -> pair<i32, u32> {
        let max_length: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (32 + 6) / 7 - 1;
            let at_end = FullValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(N as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::TRACE_WASM_DECODER.to_value()
                    && !matches!(TraceFlag::from_raw(N as u8), TraceFlag::NoTrace)
                {
                    printf(if at_end { c"<end> ".p() } else { c"<length overflow> ".p() }, rt::va!());
                }
                self.errorf_str_with_2_args::<Ptr<i8>, _>(
                    pc,
                    c"%s while decoding %s".p(),
                    if at_end { c"reached end".p() } else { c"length overflow".p() },
                    name,
                );
                return pair::with_u1_5(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte::<32>(b);
                if !valid_extra_bits {
                    self.error_with_pc(pc, c"extra bits in varint".p());
                    return pair::with_u1_5(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift = ((8 * size_of::<i32>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result = (result.wrapping_shl(sign_ext_shift as u32) as i32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(N as u8), c"= %li\n".p(), signed_result as isize);
            return pair::with_u1(signed_result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_full_validation_tag<const N: i32>(
        &self,
        mut pc: Ptr<u8>,
        name: Ptr<i8>,
    ) -> pair<isize, u32> {
        let max_length: i32 = (N + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (N + 6) / 7 - 1;
            let at_end = FullValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::TRACE_WASM_DECODER.to_value()
                    && !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace)
                {
                    printf(if at_end { c"<end> ".p() } else { c"<length overflow> ".p() }, rt::va!());
                }
                self.errorf_str_with_2_args::<Ptr<i8>, _>(
                    pc,
                    c"%s while decoding %s".p(),
                    if at_end { c"reached end".p() } else { c"length overflow".p() },
                    name,
                );
                return pair::<isize, u32>::with_u1_isize(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte::<N>(b);
                if !valid_extra_bits {
                    self.error_with_pc(pc, c"extra bits in varint".p());
                    return pair::<isize, u32>::with_u1_isize(0, 0);
                }
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), signed_result);
            return pair::with_u1(signed_result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_isize_no_validation_tag<const N: i32>(
        &self,
        mut pc: Ptr<u8>,
        name: DecoderNoName,
    ) -> pair<isize, u32> {
        let max_length: i32 = (N + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (N + 6) / 7 - 1;
            let at_end = NoValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift = ((8 * size_of::<isize>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result =
                (result.wrapping_shl(sign_ext_shift as u32) as isize).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), signed_result);
            return pair::with_u1(signed_result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_u32_full_validation_tag<const N: bool>(
        &self,
        mut pc: Ptr<u8>,
        name: Ptr<i8>,
    ) -> pair<u32, u32> {
        let max_length: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (32 + 6) / 7 - 1;
            let at_end = FullValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(N as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::TRACE_WASM_DECODER.to_value()
                    && !matches!(TraceFlag::from_raw(N as u8), TraceFlag::NoTrace)
                {
                    printf(if at_end { c"<end> ".p() } else { c"<length overflow> ".p() }, rt::va!());
                }
                self.errorf_str_with_2_args::<Ptr<i8>, _>(
                    pc,
                    c"%s while decoding %s".p(),
                    if at_end { c"reached end".p() } else { c"length overflow".p() },
                    name,
                );
                return pair::<u32, u32>::with_u1_u32(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_no_is_signed::<32>(b);
                if !valid_extra_bits {
                    self.error_with_pc(pc, c"extra bits in varint".p());
                    return pair::<u32, u32>::with_u1_u32(0, 0);
                }
            }
            trace_if!(TraceFlag::from_raw(N as u8), c"= %lu\n".p(), result as usize);
            return pair::with_u1(result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    /// Reads a prefixed-opcode, possibly with variable-length index.
    /// Returns the read opcode and the number of bytes that make up this opcode,
    /// *including* the prefix byte. For most opcodes, it will be 2.
    #[inline]
    pub unsafe fn read_prefixed_opcode_full_validation_tag(&self, pc: Ptr<u8>) -> pair<u32, u32> {
        // Prefixed opcodes all use LEB128 encoding.
        let pair { first: index, second: index_length } =
            self.read_u32v::<FullValidationTag, Ptr<i8>>(pc.add(1), c"prefixed opcode index".p());
        let length = index_length.wrapping_add(1); // 1 for prefix byte.
        // Only support opcodes that go up to 0xFFF (when decoded). Anything
        // bigger will need more than 2 bytes, and the '<< 12' below will be wrong.
        if FullValidationTag::VALIDATE && index > 0xfff {
            self.errorf_str_with_arg(pc, c"Invalid prefixed opcode %d".p(), index);
            // On validation failure we return "unreachable" (opcode 0).
            return pair::with_u1_5(EXPR_UNREACHABLE, 0);
        }
        if index > 0xff {
            return pair::with_u1(((*pc as u32) << 12) | index, length);
        }
        pair::with_u1(((*pc as u32) << 8) | index, length)
    }

    #[inline]
    pub unsafe fn read_prefixed_opcode_no_validation_tag(&self, pc: Ptr<u8>) -> pair<u32, u32> {
        // Prefixed opcodes all use LEB128 encoding.
        let pair { first: index, second: index_length } =
            self.read_u32v::<NoValidationTag, _>(pc.add(1), DecoderNoName::new(c"prefixed opcode index".p()));
        let length = index_length.wrapping_add(1); // 1 for prefix byte.
        // Only support opcodes that go up to 0xFFF (when decoded). Anything
        // bigger will need more than 2 bytes, and the '<< 12' below will be wrong.
        if NoValidationTag::VALIDATE && index > 0xfff {
            self.errorf_str_with_arg(pc, c"Invalid prefixed opcode %d".p(), index);
            // On validation failure we return "unreachable" (opcode 0).
            return pair::with_u1_5(EXPR_UNREACHABLE, 0);
        }
        if index > 0xff {
            return pair::with_u1(((*pc as u32) << 12) | index, length);
        }
        pair::with_u1(((*pc as u32) << 8) | index, length)
    }

    /// Reads a 8-bit unsigned integer (byte) and advances {pc}.
    #[inline]
    pub unsafe fn consume_u8(&self, name: Ptr<i8>) -> u8 { self.consume_little_endian::<true>(name) }

    #[inline]
    pub unsafe fn consume_u8_with_tracer(&self, name: Ptr<i8>, tracer: Ptr<ITracer>) -> u8 {
        if !tracer.is_null() {
            tracer.bytes(self.pc, size_of::<u8>() as u32);
            tracer.description(name);
        }
        self.consume_little_endian::<false>(name)
    }

    /// Reads a single 32-bit unsigned integer (little endian) and advances {pc}.
    #[inline]
    pub unsafe fn consume_u32(&self, name: Ptr<i8>, tracer: Ptr<ITracer>) -> u32 {
        if !tracer.is_null() {
            tracer.bytes(self.pc, size_of::<u32>() as u32);
            tracer.description(name);
        }
        self.consume_little_endian_u32(name)
    }

    /// Reads a LEB128 variable-length unsigned 32-bit integer and advances {pc}.
    #[inline]
    pub unsafe fn consume_u32v(&self, name: Ptr<i8>) -> u32 {
        let pair { first: result, second: length } = self.read_leb::<true>(self.pc, name);
        self.m().pc = self.pc.offset(length as isize);
        result
    }

    #[inline]
    pub unsafe fn consume_u32v_with_tracer(&self, name: Ptr<i8>, tracer: Ptr<ITracer>) -> u32 {
        let pair { first: result, second: length } = self.read_leb::<false>(self.pc, name);
        if !tracer.is_null() {
            tracer.bytes(self.pc, length);
            tracer.description(name);
        }
        self.m().pc = self.pc.offset(length as isize);
        result
    }

    /// Reads a LEB128 variable-length signed 32-bit integer and advances {pc}.
    #[inline]
    pub unsafe fn consume_i32v(&self, name: Ptr<i8>) -> i32 {
        let pair { first: result, second: length } = self.read_leb_i32_full_validation_tag::<true>(self.pc, name);
        self.m().pc = self.pc.offset(length as isize);
        result
    }

    /// Reads a LEB128 variable-length unsigned 64-bit integer and advances {pc}.
    #[inline]
    pub unsafe fn consume_u64v(&self, name: Ptr<i8>, tracer: Ptr<ITracer>) -> usize {
        let pair { first: result, second: length } = self.read_leb_usize_full_validation_tag(self.pc, name);
        if !tracer.is_null() {
            tracer.bytes(self.pc, length);
            tracer.description(name);
        }
        self.m().pc = self.pc.offset(length as isize);
        result
    }

    /// Consume {size} bytes and send them to the bit bucket, advancing {pc}.
    #[inline]
    pub unsafe fn consume_bytes(&self, size: u32, name: Ptr<i8>) {
        // Only trace if the name is not null.
        if FlagValues::TRACE_WASM_DECODER.to_value() && !name.is_null() {
            printf(c"  +%u  %-20s: %u bytes\n".p(), rt::va!(self.pc_offset(), name, size));
        }
        if self.check_available(size) {
            self.m().pc = self.pc.offset(size as isize);
        } else {
            self.m().pc = self.end;
        }
    }

    #[inline]
    pub unsafe fn consume_bytes_with_tracer(&self, size: u32, name: Ptr<i8>, tracer: Ptr<ITracer>) {
        if !tracer.is_null() {
            tracer.bytes(self.pc, size);
            tracer.description(name);
        }
        self.consume_bytes(size, Ptr::null());
    }

    #[inline]
    // DCHECK_LE(pc, end);
    // DCHECK_GE(kMaxUInt32, end - pc);
    pub unsafe fn available_bytes(&self) -> u32 { rt::ptr_diff(self.end, self.pc) as u32 }

    /// Check that at least {size} bytes exist between {pc} and {end}.
    #[inline]
    pub unsafe fn check_available(&self, size: u32) -> bool {
        if size > self.available_bytes() {
            self.errorf_str_with_arg(self.pc, c"expected %u bytes, fell off end".p(), size);
            return false;
        }
        true
    }

    /// Do not inline error methods. This has measurable impact on validation time,
    /// see https://crbug.com/910432.
    #[inline(never)]
    pub unsafe fn error_with_msg(&self, msg: Ptr<i8>) { self.errorf_u32_with_arg(self.pc_offset(), c"%s".p(), msg); }

    #[inline(never)]
    pub unsafe fn error_with_pc(&self, pc: Ptr<u8>, msg: Ptr<i8>) {
        self.errorf_u32_with_arg(self.pc_offset_with_pc(pc), c"%s".p(), msg);
    }

    #[inline(never)]
    pub unsafe fn error_with_offset(&self, offset: u32, msg: Ptr<i8>) {
        self.errorf_u32_with_arg(offset, c"%s".p(), msg);
    }

    #[inline(never)]
    pub unsafe fn errorf_wasm_opcode(&self, format: Ptr<i8>, args: WasmOpcode) {
        self.errorf_u32_wasm_opcode(self.pc_offset(), format, args);
    }

    #[inline(never)]
    pub unsafe fn errorf_str_i32(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: i32,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: u32,
        args_5: Ptr<i8>,
        args_6: u32,
    ) {
        self.errorf_u32_i32_u32(self.pc_offset_with_pc(pc), format, args, args_2, args_3, args_4, args_5, args_6);
    }

    #[inline(never)]
    pub unsafe fn errorf_str_u32(
        &self,
        pc: Ptr<u8>,
        format: Ptr<i8>,
        args: u32,
        args_2: u32,
        args_3: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
    ) {
        self.errorf_u32_with_8_args(
            self.pc_offset_with_pc(pc),
            format,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_4_args(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_3_args(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_2_args(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: Ptr<i8>) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_i32(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: i32,
        args_3: Ptr<i8>,
        args_4: Ptr<i8>,
        args_5: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_i32(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: i32, args_3: i32) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u8_2(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u8, args_3: u8) {
        self.verrorf(offset, format, rt::va!(args, args_2 as i32, args_3 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u8(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u8) {
        self.verrorf(offset, format, rt::va!(args, args_2 as i32));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_u32(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: u32,
        args_3: Ptr<i8>,
        args_4: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u32_str(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: u32,
        args_3: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_u32_2(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: u32,
        args_3: i32,
        args_4: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_u32_3(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: u32,
        args_3: u32,
        args_4: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u32_u32(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: u32) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u32_usize(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: u32,
        args_3: usize,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_u32(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_usize(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: usize,
        args_3: Ptr<i8>,
        args_4: u32,
        args_5: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_usize_2(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: usize,
        args_3: Ptr<i8>,
        args_4: usize,
        args_5: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_usize(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: usize,
        args_3: usize,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_module_type_index(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: ModuleTypeIndex,
        args_3: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, rt::word_of::<ModuleTypeIndex>(args_2), args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_str_str_module_type_index(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Ptr<i8>,
        args_2: ModuleTypeIndex,
        args_3: u32,
        args_4: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, rt::word_of::<ModuleTypeIndex>(args_2), args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_arg(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>) {
        self.verrorf(offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_i32_u32(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: i32,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: u32,
        args_5: Ptr<i8>,
        args_6: u32,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5, args_6));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_i32_str(&self, offset: u32, format: Ptr<i8>, args: i32, args_2: u32) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_i32_i32(&self, offset: u32, format: Ptr<i8>, args: i32) {
        self.verrorf(offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_isize(&self, offset: u32, format: Ptr<i8>, args: isize) {
        self.verrorf(offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u8_str(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u8,
        args_2: Ptr<i8>,
        args_3: u32,
        args_4: u32,
    ) {
        self.verrorf(offset, format, rt::va!(args as i32, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u8_u32(&self, offset: u32, format: Ptr<i8>, args: u8, args_2: u32) {
        self.verrorf(offset, format, rt::va!(args as i32, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_str_u32(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
        args_4: u32,
        args_5: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_str_str(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: Ptr<i8>,
        args_3: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_str_u32_2(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: Ptr<i8>,
        args_3: u32,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_str(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: Ptr<i8>) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_i32(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: i32) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_u32(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: u32, args_3: Ptr<i8>) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_8_args(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: u32,
        args_3: u32,
        args_4: u32,
        args_5: u32,
        args_6: u32,
        args_7: u32,
        args_8: u32,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_4_args_2(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: u32,
        args_3: u32,
        args_4: u32,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3, args_4));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_2_args_2(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: u32) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_usize_str(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: u32,
        args_2: usize,
        args_3: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_u32_usize_u32(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: usize) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_with_arg_2(&self, offset: u32, format: Ptr<i8>, args: u32) {
        self.verrorf(offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_usize(&self, offset: u32, format: Ptr<i8>, args: usize, args_2: u32, args_3: usize) {
        self.verrorf(offset, format, rt::va!(args, args_2, args_3));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_u32(&self, offset: u32, format: Ptr<i8>, args: usize, args_2: u32) {
        self.verrorf(offset, format, rt::va!(args, args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_usize_str(&self, offset: u32, format: Ptr<i8>, args: usize) {
        self.verrorf(offset, format, rt::va!(args));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_module_type_index_str(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: ModuleTypeIndex,
        args_2: Ptr<i8>,
    ) {
        self.verrorf(offset, format, rt::va!(rt::word_of::<ModuleTypeIndex>(args), args_2));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_module_type_index_u32(&self, offset: u32, format: Ptr<i8>, args: ModuleTypeIndex) {
        self.verrorf(offset, format, rt::va!(rt::word_of::<ModuleTypeIndex>(args)));
    }

    #[inline(never)]
    pub unsafe fn errorf_u32_wasm_opcode(&self, offset: u32, format: Ptr<i8>, args: WasmOpcode) {
        self.verrorf(offset, format, rt::va!(args as i32));
    }

    #[inline(always)]
    pub unsafe fn dyn_on_first_error(&self) {
        ((*self.p().cast::<Ptr<DecoderVtable>>()).on_first_error)(self.p().raw())
    }

    /// Behavior triggered on first error, overridden in subclasses.
    #[inline]
    pub unsafe fn on_first_error(&self) {}

    /// Debugging helper to print a bytes range as hex bytes.
    #[inline]
    pub unsafe fn trace_byte_range(&self, start: Ptr<u8>, end: Ptr<u8>) {
        rt::dcheck!(start <= end);
        let mut p = start;
        while p < end {
            if FlagValues::TRACE_WASM_DECODER.to_value() {
                printf(c"%02x ".p(), rt::va!(*p as i32));
            }
            p = p.add(1);
        }
    }

    /// Debugging helper to print bytes up to the end.
    #[inline]
    pub unsafe fn trace_off_end(&self) {
        self.trace_byte_range(self.pc, self.end);
        if FlagValues::TRACE_WASM_DECODER.to_value() {
            printf(c"<end>\n".p(), rt::va!());
        }
    }

    #[inline]
    pub unsafe fn to_result_wasm_module(
        &self,
        ret: Ptr<Result<shared_ptr<WasmModule>>>,
        val: Ptr<shared_ptr<WasmModule>>,
    ) {
        if self.failed() {
            if FlagValues::TRACE_WASM_DECODER.to_value() {
                printf(c"Result error: %s\n".p(), rt::va!(self.error.message().c_str()));
            }
            *ret.m() = {
                Result::<shared_ptr<WasmModule>>::from_wasm_error(Ptr::to(
                    &mut rt::scoped(WasmError::new_copy(self.error.p())).0,
                ))
            };
            return;
        }
        *ret.m() = Result::new(*val);
    }

    /// Resets the boundaries of this decoder.
    #[inline]
    pub unsafe fn reset_str(&self, start: Ptr<u8>, end: Ptr<u8>, buffer_offset: u32) {
        rt::dcheck!(start <= end);
        rt::dcheck!(rt::ptr_diff(end, start) as u32 as isize == rt::ptr_diff(end, start));
        self.m().start = start;
        self.m().pc = start;
        self.m().end = end;
        self.m().buffer_offset = buffer_offset;
        self.error.assign_move(Ptr::to(&mut rt::scoped(WasmError::new()).0));
    }

    #[inline]
    pub unsafe fn reset(&self, bytes: Vector<u8>, buffer_offset: u32) {
        self.reset_str(bytes.begin(), bytes.end(), buffer_offset);
    }

    #[inline]
    pub unsafe fn ok(&self) -> bool { !self.failed() }

    #[inline]
    pub unsafe fn failed(&self) -> bool { self.error.has_error() }

    #[inline]
    pub unsafe fn more(&self) -> bool { self.pc < self.end }

    #[inline]
    pub unsafe fn error(&self) -> Ptr<WasmError> { self.error.p() }

    #[inline]
    pub unsafe fn start(&self) -> Ptr<u8> { self.start }

    #[inline]
    pub unsafe fn pc(&self) -> Ptr<u8> { self.pc }

    #[inline(always)]
    pub unsafe fn position(&self) -> u32 { rt::ptr_diff(self.pc, self.start) as u32 }

    /// This needs to be inlined for performance (see https://crbug.com/910432).
    #[inline(always)]
    // DCHECK_LE(start, pc);
    // DCHECK_GE(kMaxUInt32 - buffer_offset, pc - start);
    pub unsafe fn pc_offset_with_pc(&self, pc: Ptr<u8>) -> u32 {
        (rt::ptr_diff(pc, self.start) as u32).wrapping_add(self.buffer_offset)
    }

    #[inline]
    pub unsafe fn pc_offset(&self) -> u32 { self.pc_offset_with_pc(self.pc) }

    #[inline]
    pub unsafe fn buffer_offset(&self) -> u32 { self.buffer_offset }

    /// Takes an offset relative to the module start and returns an offset relative
    /// to the current buffer of the decoder.
    #[inline]
    // DCHECK_LE(buffer_offset, offset);
    pub unsafe fn get_buffer_relative_offset(&self, offset: u32) -> u32 { offset.wrapping_sub(self.buffer_offset) }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<u8> { self.end }

    #[inline]
    pub unsafe fn set_end(&self, end: Ptr<u8>) { self.m().end = end; }

    /// Check if the uint8_t at {offset} from the current pc equals {expected}.
    #[inline]
    // DCHECK_LE(pc, end);
    pub unsafe fn lookahead(&self, offset: i32, expected: u8) -> bool {
        rt::ptr_diff(self.end, self.pc) > offset as isize && *self.pc.offset(offset as isize) == expected
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(never)]
    pub unsafe fn verrorf(&self, offset: u32, format: Ptr<i8>, va_: rt::Varargs) {
        // Only report the first error.
        if !self.ok() {
            return;
        }
        rt::local!(buffer, array<i8, 256>);
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start(args.p().cast::<rt::VaList>(), va_);
        let len = vsnprintf(span::from_array_mut(buffer), format, args.p().cast());
        check_lt!(0, len, c"0 < len");
        self.error.assign_move(Ptr::to(
            &mut rt::scoped(WasmError::with_offset(
                offset,
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        buffer.data_mut(),
                        len as usize,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            ))
            .0,
        ));
        self.dyn_on_first_error();
    }

    #[inline]
    pub unsafe fn read_little_endian_u8_full_validation_tag(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> u8 {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if FullValidationTag::VALIDATE {
            if size_of::<u8>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg);
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u8_no_validation_tag(&self, pc: Ptr<u8>, msg: DecoderNoName) -> u8 {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if NoValidationTag::VALIDATE {
            if size_of::<u8>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg.to_str());
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u32_full_validation_tag(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> u32 {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if FullValidationTag::VALIDATE {
            if size_of::<u32>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg);
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_u32_no_validation_tag(&self, pc: Ptr<u8>, msg: DecoderNoName) -> u32 {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if NoValidationTag::VALIDATE {
            if size_of::<u32>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg.to_str());
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_usize_full_validation_tag(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> usize {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if FullValidationTag::VALIDATE {
            if size_of::<usize>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg);
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn read_little_endian_usize_no_validation_tag(&self, pc: Ptr<u8>, msg: DecoderNoName) -> usize {
        // DCHECK_LE(start, pc);
        // DCHECK_LE(pc, end);
        // DCHECK_LE(sizeof(IntType), end - pc);
        if NoValidationTag::VALIDATE {
            if size_of::<usize>() as isize > rt::ptr_diff(self.end, pc) {
                self.error_with_pc(pc, msg.to_str());
                return 0;
            }
        }
        read_little_endian_value(pc.raw() as usize)
    }

    #[inline]
    pub unsafe fn consume_little_endian_u32(&self, name: Ptr<i8>) -> u32 {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        if !self.check_available(size_of::<u32>() as u32) {
            self.trace_off_end();
            self.m().pc = self.end;
            return 0;
        }
        let val = self.read_little_endian_u32_no_validation_tag(self.pc, DecoderNoName::new(name));
        self.trace_byte_range(self.pc, self.pc.add(size_of::<u32>()));
        trace_if!(TraceFlag::from_raw(false as u8), c"= %d\n".p(), val);
        self.m().pc = self.pc.add(size_of::<u32>());
        val
    }

    #[inline(always)]
    pub unsafe fn read_leb_i32_no_validation_tag(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<i32, u32> {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name.to_str());
        // Fast path for single-byte integers.
        if (!NoValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let mut result = *pc as i32;
            // Perform sign extension.
            let sign_ext_shift = (8 * size_of::<i32>()) as i32 - 7;
            result = result.wrapping_shl(sign_ext_shift as u32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), result as isize);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<i32, u32>::new_i32();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_i32(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self.read_leb_swar_i32::<NoValidationTag, _, { NoValidationTag::VALIDATE }, false>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_u32(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<u32, u32> {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name.to_str());
        // Fast path for single-byte integers.
        if (!NoValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let result = *pc as u32;
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result as usize);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<u32, u32>::new_u32();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_u32_no_validation_tag(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self.read_leb_swar_u32_u16::<NoValidationTag, _, { NoValidationTag::VALIDATE }, false>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_usize_full_validation_tag(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<usize, u32> {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name);
        // Fast path for single-byte integers.
        if (!FullValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let result = *pc as usize;
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<usize, u32>::new_usize();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_usize_full_validation_tag(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self.read_leb_swar_usize_u32::<FullValidationTag, _, { FullValidationTag::VALIDATE }>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn read_leb_usize_no_validation_tag(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<usize, u32> {
        trace_if!(TraceFlag::from_raw(false as u8), c"  +%u  %-20s: ".p(), self.pc_offset(), name.to_str());
        // Fast path for single-byte integers.
        if (!NoValidationTag::VALIDATE || pc < self.end) && (*pc & 0x80) == 0 {
            trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), *pc as i32);
            let result = *pc as usize;
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result);
            return pair::with_u1_5(result, 1);
        }
        // Multi-byte unsigned 32-bit LEBs (indices, counts, prefixed opcodes) and
        // 33-bit signed LEBs (wasm_gc heap/block type indices) are almost always 2
        // bytes; unsigned 64-bit LEBs (memory offsets) are almost always <= 4
        // bytes. Try a narrow SWAR load first for those, while sending general
        // signed constants (i32.const, i64.const) straight to the 8-byte SWAR load.
        let decoded = pair::<usize, u32>::new_usize();
        if !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace) && FlagValues::TRACE_WASM_DECODER.to_value()
        {
            decoded.assign_move(Ptr::to(&mut self.read_leb_byte_by_byte_usize_no_validation_tag(pc, name)));
        } else {
            decoded.assign_move(Ptr::to(
                &mut self.read_leb_swar_usize_u32::<NoValidationTag, _, { NoValidationTag::VALIDATE }>(pc, name),
            ));
        }
        // Single-byte LEBs already returned above, so multi-byte lengths are >= 2
        // on success or 0 on validation failure.
        decoded
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_32(word: usize) -> usize {
        let low = word as u32;
        let pairs = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        // Place byte 4's payload (bits 32..38 of {word}) at bits 28..34 via
        // {word >> 4}. For 32-bit types (u32v/i32v), mask only the 4 used bits
        // (28..31) so the mask fits in a 32-bit immediate on x64.
        let byte4_mask: usize = 0x0f << 28;
        gathered | ((word >> 4) & byte4_mask)
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_33(word: usize) -> usize {
        let low = word as u32;
        let pairs = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        // Place byte 4's payload (bits 32..38 of {word}) at bits 28..34 via
        // {word >> 4}. For 32-bit types (u32v/i32v), mask only the 4 used bits
        // (28..31) so the mask fits in a 32-bit immediate on x64.
        let byte4_mask: usize = 0x7f << 28;
        gathered | ((word >> 4) & byte4_mask)
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_64_u32(word: u32) -> usize {
        let low = word;
        let pairs = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        gathered
    }

    #[inline(always)]
    pub unsafe fn gather_leb_bytes_64_usize(word: usize) -> usize {
        let low = word as u32;
        let pairs = (low & 0x007f007f) | ((low >> 1) & 0x3f803f80);
        let gathered = ((pairs & 0x00003fff) | ((pairs >> 2) & 0x0fffc000)) as usize;
        gathered | (Self::gather_leb_bytes_64_u32((word >> 32) as u32) << 28)
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_i32(&self, mut pc: Ptr<u8>, name: DecoderNoName) -> pair<i32, u32> {
        let max_length: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (32 + 6) / 7 - 1;
            let at_end = NoValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            // Clamps to 0 when the final byte already reaches the MSB of IntType
            // (e.g. 5th byte of int32_t or 10th byte of int64_t).
            let sign_ext_shift = ((8 * size_of::<i32>()) as i32).wrapping_sub(shift).wrapping_sub(7).max(0);
            let signed_result = (result.wrapping_shl(sign_ext_shift as u32) as i32).wrapping_shr(sign_ext_shift as u32);
            trace_if!(TraceFlag::from_raw(false as u8), c"= %li\n".p(), signed_result as isize);
            return pair::with_u1(signed_result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_u32_no_validation_tag(
        &self,
        mut pc: Ptr<u8>,
        name: DecoderNoName,
    ) -> pair<u32, u32> {
        let max_length: i32 = (32 + 6) / 7;
        let mut result: u32 = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (32 + 6) / 7 - 1;
            let at_end = NoValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as u32).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result as usize);
            return pair::with_u1(result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_usize_full_validation_tag(
        &self,
        mut pc: Ptr<u8>,
        name: Ptr<i8>,
    ) -> pair<usize, u32> {
        let max_length: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (64 + 6) / 7 - 1;
            let at_end = FullValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            if at_end || (b & 0x80) != 0 {
                if FlagValues::TRACE_WASM_DECODER.to_value()
                    && !matches!(TraceFlag::from_raw(false as u8), TraceFlag::NoTrace)
                {
                    printf(if at_end { c"<end> ".p() } else { c"<length overflow> ".p() }, rt::va!());
                }
                self.errorf_str_with_2_args::<Ptr<i8>, _>(
                    pc,
                    c"%s while decoding %s".p(),
                    if at_end { c"reached end".p() } else { c"length overflow".p() },
                    name,
                );
                return pair::<usize, u32>::with_u1_usize(0, 0);
            }
            if is_last_byte {
                let valid_extra_bits = Self::is_valid_leb_last_byte_no_is_signed::<64>(b);
                if !valid_extra_bits {
                    self.error_with_pc(pc, c"extra bits in varint".p());
                    return pair::<usize, u32>::with_u1_usize(0, 0);
                }
            }
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result);
            return pair::with_u1(result, (byte_index + 1) as u32);
        }
        unreachable!()
    }

    #[inline(never)]
    pub unsafe fn read_leb_byte_by_byte_usize_no_validation_tag(
        &self,
        mut pc: Ptr<u8>,
        name: DecoderNoName,
    ) -> pair<usize, u32> {
        let max_length: i32 = (64 + 6) / 7;
        let mut result: usize = 0;
        for byte_index in 0..max_length {
            let shift = byte_index.wrapping_mul(7);
            let is_last_byte = byte_index == (64 + 6) / 7 - 1;
            let at_end = NoValidationTag::VALIDATE && pc >= self.end;
            let mut b: u8 = 0;
            if !at_end {
                // DCHECK_LT(pc, end);
                b = *pc;
                trace_if!(TraceFlag::from_raw(false as u8), c"%02x ".p(), b as i32);
                result |= ((b & 0x7f) as usize).wrapping_shl(shift as u32);
            }
            if !is_last_byte && (b & 0x80) != 0 {
                pc = pc.add(1);
                continue;
            }
            trace_if!(TraceFlag::from_raw(false as u8), c"= %lu\n".p(), result);
            return pair::with_u1(result, (byte_index + 1) as u32);
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecoderVtable {
    pub destroy: unsafe fn(*mut Decoder),
    pub delete: unsafe fn(*mut Decoder),
    pub on_first_error: unsafe fn(*mut Decoder),
}

impl rt::Destroy for Decoder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Decoder) { Decoder::destroy(&*this) }
}

pub static DECODER_VTABLE: rt::Const<(rt::VTable<DecoderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DecoderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        on_first_error: |p0| unsafe { (*p0).on_first_error() },
    },
},));

pub trait ReadLittleEndian<T, ValidationTag>: Sized {
    unsafe fn read_little_endian(&self, pc: Ptr<u8>, msg: T) -> u8;
}

pub trait ReadLittleEndian_2<T, ValidationTag>: Sized {
    unsafe fn read_little_endian(&self, pc: Ptr<u8>, msg: T) -> u32;
}

pub trait ReadLittleEndian_3<T, ValidationTag>: Sized {
    unsafe fn read_little_endian(&self, pc: Ptr<u8>, msg: T) -> usize;
}

pub trait ReadLeb_2<T, ValidationTag, const TRACE: u8, const N: bool>: Sized {
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: T) -> pair<u32, u32>;
}

pub trait ReadLeb_3<T, ValidationTag, const TRACE: u8, const N: bool>: Sized {
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: T) -> pair<i32, u32>;
}

pub trait ReadLeb_4<T, ValidationTag>: Sized {
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: T) -> pair<usize, u32>;
}

pub trait ReadLeb<T, ValidationTag, const SIZE_IN_BITS: usize, const N: i32, U, const M: i32>: Sized {
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32>;
}

pub trait ErrorfStr<Args0, Args1, Args2>: Sized {
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: Args0, args_2: Args1, args_3: Args2);
}

pub trait ErrorfWithArgs<Args0, Args1>: Sized {
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: Args0, args_2: Args1);
}

pub trait ErrorfStrU32<Args1, Args2>: Sized {
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: Args1, args_3: Args2, args_4: Ptr<i8>);
}

pub trait Errorf<Args0>: Sized {
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: Args0);
}

pub trait ErrorfStrWithArgs<Args0, Args1, Args2, Args3>: Sized {
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3);
}

pub trait ErrorfStrI32<Args0, Args1, Args3>: Sized {
    unsafe fn errorf(
        &self,
        offset: u32,
        format: Ptr<i8>,
        args: Args0,
        args_2: Args1,
        args_3: Ptr<i8>,
        args_4: Args3,
        args_5: Ptr<i8>,
    );
}

rt::forward!(Decoder as ErrorfStrWithArgs<Ptr<i8>, Ptr<i8>, Ptr<i8>, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: Ptr<i8>, args_3: Ptr<i8>, args_4: Ptr<i8>) = Self::errorf_u32_with_4_args);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, Ptr<i8>, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: Ptr<i8>, args_3: Ptr<i8>) = Self::errorf_u32_with_3_args);
rt::forward!(Decoder as ErrorfWithArgs<Ptr<i8>, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: Ptr<i8>) = Self::errorf_u32_with_2_args);
rt::forward!(Decoder as ErrorfStrI32<Ptr<i8>, i32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: i32, args_3: Ptr<i8>, args_4: Ptr<i8>, args_5: Ptr<i8>) = Self::errorf_u32_str_str_i32);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, i32, i32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: i32, args_3: i32) = Self::errorf_u32_str_i32);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, u8, u8>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u8, args_3: u8) = Self::errorf_u32_str_u8_2);
rt::forward!(Decoder as ErrorfWithArgs<Ptr<i8>, u8>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u8) = Self::errorf_u32_str_u8);
rt::forward!(Decoder as ErrorfStrU32<u32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: Ptr<i8>, args_4: Ptr<i8>) = Self::errorf_u32_str_str_u32);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, u32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: Ptr<i8>) = Self::errorf_u32_str_u32_str);
rt::forward!(Decoder as ErrorfStrWithArgs<Ptr<i8>, u32, i32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: i32, args_4: Ptr<i8>) = Self::errorf_u32_str_str_u32_2);
rt::forward!(Decoder as ErrorfStrU32<u32, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: u32, args_4: Ptr<i8>) = Self::errorf_u32_str_str_u32_3);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, u32, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: u32) = Self::errorf_u32_str_u32_u32);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, u32, usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32, args_3: usize) = Self::errorf_u32_str_u32_usize);
rt::forward!(Decoder as ErrorfWithArgs<Ptr<i8>, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: u32) = Self::errorf_u32_str_u32);
rt::forward!(Decoder as ErrorfStrI32<Ptr<i8>, usize, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: usize, args_3: Ptr<i8>, args_4: u32, args_5: Ptr<i8>) = Self::errorf_u32_str_str_usize);
rt::forward!(Decoder as ErrorfStrI32<Ptr<i8>, usize, usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: usize, args_3: Ptr<i8>, args_4: usize, args_5: Ptr<i8>) = Self::errorf_u32_str_str_usize_2);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, usize, usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: usize, args_3: usize) = Self::errorf_u32_str_usize);
rt::forward!(Decoder as ErrorfStr<Ptr<i8>, ModuleTypeIndex, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: ModuleTypeIndex, args_3: Ptr<i8>) = Self::errorf_u32_str_module_type_index);
rt::forward!(Decoder as ErrorfStrU32<ModuleTypeIndex, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>, args_2: ModuleTypeIndex, args_3: u32, args_4: Ptr<i8>) = Self::errorf_u32_str_str_module_type_index);
rt::forward!(Decoder as Errorf<Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: Ptr<i8>) = Self::errorf_u32_with_arg);
rt::forward!(Decoder as Errorf<i32>: errorf(&self, offset: u32, format: Ptr<i8>, args: i32) = Self::errorf_u32_i32_i32);
rt::forward!(Decoder as Errorf<isize>: errorf(&self, offset: u32, format: Ptr<i8>, args: isize) = Self::errorf_u32_isize);
rt::forward!(Decoder as ErrorfStrWithArgs<u8, Ptr<i8>, u32, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u8, args_2: Ptr<i8>, args_3: u32, args_4: u32) = Self::errorf_u32_u8_str);

impl ErrorfWithArgs<u8, u8> for Decoder {
    #[inline(always)]
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: u8, args_2: u8) {
        Decoder::errorf_u32_u8(self, offset, format, args, args_2)
    }
}

impl Errorf<u8> for Decoder {
    #[inline(always)]
    unsafe fn errorf(&self, offset: u32, format: Ptr<i8>, args: u8) { Decoder::errorf_u32(self, offset, format, args) }
}

rt::forward!(Decoder as ErrorfStrI32<u32, Ptr<i8>, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: Ptr<i8>, args_3: Ptr<i8>, args_4: u32, args_5: Ptr<i8>) = Self::errorf_u32_u32_str_u32);
rt::forward!(Decoder as ErrorfStr<u32, Ptr<i8>, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: Ptr<i8>, args_3: Ptr<i8>) = Self::errorf_u32_u32_str_str);
rt::forward!(Decoder as ErrorfStr<u32, Ptr<i8>, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: Ptr<i8>, args_3: u32) = Self::errorf_u32_u32_str_u32_2);
rt::forward!(Decoder as ErrorfWithArgs<u32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: Ptr<i8>) = Self::errorf_u32_u32_str);
rt::forward!(Decoder as ErrorfWithArgs<u32, i32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: i32) = Self::errorf_u32_u32_i32);
rt::forward!(Decoder as ErrorfStr<u32, u32, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: u32, args_3: Ptr<i8>) = Self::errorf_u32_u32_u32);
rt::forward!(Decoder as ErrorfStrWithArgs<u32, u32, u32, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: u32, args_3: u32, args_4: u32) = Self::errorf_u32_with_4_args_2);
rt::forward!(Decoder as ErrorfWithArgs<u32, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: u32) = Self::errorf_u32_with_2_args_2);
rt::forward!(Decoder as ErrorfStr<u32, usize, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: usize, args_3: Ptr<i8>) = Self::errorf_u32_u32_usize_str);
rt::forward!(Decoder as ErrorfWithArgs<u32, usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32, args_2: usize) = Self::errorf_u32_u32_usize_u32);
rt::forward!(Decoder as Errorf<u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: u32) = Self::errorf_u32_with_arg_2);
rt::forward!(Decoder as ErrorfStr<usize, u32, usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: usize, args_2: u32, args_3: usize) = Self::errorf_u32_usize_usize);
rt::forward!(Decoder as ErrorfWithArgs<usize, u32>: errorf(&self, offset: u32, format: Ptr<i8>, args: usize, args_2: u32) = Self::errorf_u32_usize_u32);
rt::forward!(Decoder as Errorf<usize>: errorf(&self, offset: u32, format: Ptr<i8>, args: usize) = Self::errorf_u32_usize_str);
rt::forward!(Decoder as ErrorfWithArgs<ModuleTypeIndex, Ptr<i8>>: errorf(&self, offset: u32, format: Ptr<i8>, args: ModuleTypeIndex, args_2: Ptr<i8>) = Self::errorf_u32_module_type_index_str);
rt::forward!(Decoder as Errorf<ModuleTypeIndex>: errorf(&self, offset: u32, format: Ptr<i8>, args: ModuleTypeIndex) = Self::errorf_u32_module_type_index_u32);

pub trait NewWithValue<T>: Sized {
    unsafe fn new(value: T) -> Self;
}

pub trait New: Sized {
    unsafe fn new(error: Ptr<WasmError>) -> Self;
}

rt::forward!(Decoder as ReadLittleEndian<Ptr<i8>, FullValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> u8 = Self::read_little_endian_u8_full_validation_tag);
rt::forward!(Decoder as ReadLittleEndian<DecoderNoName, NoValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: DecoderNoName) -> u8 = Self::read_little_endian_u8_no_validation_tag);
rt::forward!(Decoder as ReadLittleEndian_2<Ptr<i8>, FullValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> u32 = Self::read_little_endian_u32_full_validation_tag);
rt::forward!(Decoder as ReadLittleEndian_2<DecoderNoName, NoValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: DecoderNoName) -> u32 = Self::read_little_endian_u32_no_validation_tag);
rt::forward!(Decoder as ReadLittleEndian_3<Ptr<i8>, FullValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: Ptr<i8>) -> usize = Self::read_little_endian_usize_full_validation_tag);
rt::forward!(Decoder as ReadLittleEndian_3<DecoderNoName, NoValidationTag>: read_little_endian(&self, pc: Ptr<u8>, msg: DecoderNoName) -> usize = Self::read_little_endian_usize_no_validation_tag);

pub trait ReadLebSwar<T, ValidationTag, const SIZE_IN_BITS: usize, SwarWord, const N: bool, const M: bool, const K: i32>:
    Sized
{
    unsafe fn read_leb_swar(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32>;
}

impl<const N: u8, const N_2: bool> ReadLeb_3<Ptr<i8>, FullValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<i32, u32> {
        Decoder::read_leb_i32_full_validation_tag::<N_2>(self, pc, name)
    }
}

rt::forward!(Decoder as ReadLeb_3<DecoderNoName, NoValidationTag, { TraceFlag::NoTrace as u8 }, false>: read_leb(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<i32, u32> = Self::read_leb_i32_no_validation_tag);

impl<const SIZE_IN_BITS: usize, const N: i32, T: Copy, const M: i32>
    ReadLeb<Ptr<i8>, FullValidationTag, SIZE_IN_BITS, N, T, M> for Decoder
where
    Self: ReadLebSwar<Ptr<i8>, FullValidationTag, SIZE_IN_BITS, T, { FullValidationTag::VALIDATE }, true, M>,
{
    #[inline(always)]
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<isize, u32> {
        Decoder::read_leb_isize_full_validation_tag::<SIZE_IN_BITS, N, T, M>(self, pc, name)
    }
}

impl<const SIZE_IN_BITS: usize, const N: i32, T: Copy, const M: i32>
    ReadLeb<DecoderNoName, NoValidationTag, SIZE_IN_BITS, N, T, M> for Decoder
where
    Self: ReadLebSwar<DecoderNoName, NoValidationTag, SIZE_IN_BITS, T, { NoValidationTag::VALIDATE }, false, M>,
{
    #[inline(always)]
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<isize, u32> {
        Decoder::read_leb_isize_no_validation_tag::<SIZE_IN_BITS, N, T, M>(self, pc, name)
    }
}

impl<const N: u8, const N_2: bool> ReadLeb_2<Ptr<i8>, FullValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<u32, u32> { Decoder::read_leb::<N_2>(self, pc, name) }
}

rt::forward!(Decoder as ReadLeb_2<DecoderNoName, NoValidationTag, { TraceFlag::NoTrace as u8 }, false>: read_leb(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<u32, u32> = Self::read_leb_u32);
rt::forward!(Decoder as ReadLeb_4<Ptr<i8>, FullValidationTag>: read_leb(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<usize, u32> = Self::read_leb_usize_full_validation_tag);
rt::forward!(Decoder as ReadLeb_4<DecoderNoName, NoValidationTag>: read_leb(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<usize, u32> = Self::read_leb_usize_no_validation_tag);

impl<const N: usize, const N_2: i32> IsValidLebLastByte<N, false, N_2> for Decoder {
    #[inline(always)]
    unsafe fn is_valid_leb_last_byte(byte: u8) -> bool { Decoder::is_valid_leb_last_byte_no_is_signed::<N_2>(byte) }
}

impl<const N: usize, const N_2: i32> IsValidLebLastByte<N, true, N_2> for Decoder {
    #[inline(always)]
    unsafe fn is_valid_leb_last_byte(byte: u8) -> bool { Decoder::is_valid_leb_last_byte::<N_2>(byte) }
}

pub trait IsValidLebLastByte<const SIZE_IN_BITS: usize, const IS_SIGNED: bool, const N: i32>: Sized {
    unsafe fn is_valid_leb_last_byte(byte: u8) -> bool;
}

impl<const N: bool> CanDecodeLebSwar<32, N, false> for Decoder {
    #[inline(always)]
    unsafe fn can_decode_leb_swar(word: usize, terminators: usize) -> bool {
        Decoder::can_decode_leb_swar_usize_no_validate(word, terminators)
    }
}

rt::forward!(Decoder as CanDecodeLebSwar<33, true, false>: can_decode_leb_swar(word: usize, terminators: usize) -> bool = Self::can_decode_leb_swar_usize_no_validate);

impl<const N: bool> CanDecodeLebSwar<32, N, true> for Decoder
where
    Self: IsValidLebLastByte<32, N, 32>,
{
    #[inline(always)]
    unsafe fn can_decode_leb_swar(word: usize, terminators: usize) -> bool {
        Decoder::can_decode_leb_swar_usize_validate::<32, N, 32>(word, terminators)
    }
}

rt::forward!(Decoder as CanDecodeLebSwar<33, true, true>: can_decode_leb_swar(word: usize, terminators: usize) -> bool = Self::can_decode_leb_swar_usize_validate::<33, true, 33>);

impl<const N: bool, const M: bool> CanDecodeLebSwar<64, N, M> for Decoder {
    #[inline(always)]
    unsafe fn can_decode_leb_swar(word: usize, terminators: usize) -> bool {
        Decoder::can_decode_leb_swar_usize_64(word, terminators)
    }
}

rt::forward!(Decoder as GatherLebBytes<33>: gather_leb_bytes(word: usize) -> usize = Self::gather_leb_bytes_33);
rt::forward!(Decoder as GatherLebBytes<64>: gather_leb_bytes(word: usize) -> usize = Self::gather_leb_bytes_64_usize);

pub trait CanDecodeLebSwar<const SIZE_IN_BITS: usize, const IS_SIGNED: bool, const VALIDATE: bool>: Sized {
    unsafe fn can_decode_leb_swar(word: usize, terminators: usize) -> bool;
}

pub trait GatherLebBytes<const SIZE_IN_BITS: usize>: Sized {
    unsafe fn gather_leb_bytes(word: usize) -> usize;
}

pub trait ReadLebByteByByte_4<T, ValidationTag, const TRACE: u8, const N: bool>: Sized {
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: T) -> pair<i32, u32>;
}

pub trait ReadLebByteByByte<T, ValidationTag, const SIZE_IN_BITS: usize, const N: i32>: Sized {
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32>;
}

pub trait ReadLebByteByByte_2<T, ValidationTag, const TRACE: u8, const N: bool>: Sized {
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: T) -> pair<u32, u32>;
}

pub trait ReadLebByteByByte_3<T, ValidationTag>: Sized {
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: T) -> pair<usize, u32>;
}

impl<T: Copy, ValidationTag: Copy, const SIZE_IN_BITS: usize, const N: bool, const M: bool, const K: i32>
    ReadLebSwar<T, ValidationTag, SIZE_IN_BITS, usize, N, M, K> for Decoder
where
    Self: CanDecodeLebSwar<SIZE_IN_BITS, true, M>
        + GatherLebBytes<SIZE_IN_BITS>
        + ReadLebByteByByte<T, ValidationTag, SIZE_IN_BITS, K>,
{
    #[inline(always)]
    unsafe fn read_leb_swar(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32> {
        Decoder::read_leb_swar::<ValidationTag, SIZE_IN_BITS, T, N, M, K>(self, pc, name)
    }
}

impl<T: Copy, ValidationTag: Copy, const N: bool, const M: bool> ReadLebSwar<T, ValidationTag, 33, u16, N, M, 0>
    for Decoder
where
    Self: CanDecodeLebSwar<33, true, M> + ReadLebByteByByte<T, ValidationTag, 33, 33>,
{
    #[inline(always)]
    unsafe fn read_leb_swar(&self, pc: Ptr<u8>, name: T) -> pair<isize, u32> {
        Decoder::read_leb_swar_isize::<ValidationTag, T, N, M>(self, pc, name)
    }
}

impl<const N: u8, const N_2: bool> ReadLebByteByByte_4<Ptr<i8>, FullValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<i32, u32> {
        Decoder::read_leb_byte_by_byte::<N_2>(self, pc, name)
    }
}

rt::forward!(Decoder as ReadLebByteByByte_4<DecoderNoName, NoValidationTag, { TraceFlag::NoTrace as u8 }, false>: read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<i32, u32> = Self::read_leb_byte_by_byte_i32);

impl<const N: usize, const N_2: i32> ReadLebByteByByte<Ptr<i8>, FullValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<isize, u32> {
        Decoder::read_leb_byte_by_byte_isize_full_validation_tag::<N_2>(self, pc, name)
    }
}

impl<const N: usize, const N_2: i32> ReadLebByteByByte<DecoderNoName, NoValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<isize, u32> {
        Decoder::read_leb_byte_by_byte_isize_no_validation_tag::<N_2>(self, pc, name)
    }
}

impl<const N: u8, const N_2: bool> ReadLebByteByByte_2<Ptr<i8>, FullValidationTag, N, N_2> for Decoder {
    #[inline(always)]
    unsafe fn read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<u32, u32> {
        Decoder::read_leb_byte_by_byte_u32_full_validation_tag::<N_2>(self, pc, name)
    }
}

rt::forward!(Decoder as ReadLebByteByByte_2<DecoderNoName, NoValidationTag, { TraceFlag::NoTrace as u8 }, false>: read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<u32, u32> = Self::read_leb_byte_by_byte_u32_no_validation_tag);
rt::forward!(Decoder as ReadLebByteByByte_3<Ptr<i8>, FullValidationTag>: read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: Ptr<i8>) -> pair<usize, u32> = Self::read_leb_byte_by_byte_usize_full_validation_tag);
rt::forward!(Decoder as ReadLebByteByByte_3<DecoderNoName, NoValidationTag>: read_leb_byte_by_byte(&self, pc: Ptr<u8>, name: DecoderNoName) -> pair<usize, u32> = Self::read_leb_byte_by_byte_usize_no_validation_tag);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/wasm/decoder.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
