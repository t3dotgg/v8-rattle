// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder.cc, src/wasm/function-body-decoder.h

use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::signature::{FixedSizeSignature0, FunctionSig};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::decoder::{Decoder, DecoderNoName, FullValidationTag, NoValidationTag};
use crate::src::wasm::function_body_decoder_impl::{DecodingMode, EmptyInterface, WasmDecoder, WasmFullDecoder};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_result::VoidResult;
use crate::src::zone::zone::Zone;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::iterator::iterator_range;

/// A wrapper around the signature and bytes of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBody {
    /// function signature
    pub sig: Ptr<FunctionSig>,
    /// offset in the module bytes, for error reporting
    pub offset: u32,
    /// start of the function body
    pub start: Ptr<u8>,
    /// end of the function body
    pub end: Ptr<u8>,
}

impl FunctionBody {
    #[inline]
    pub unsafe fn new(sig: Ptr<FunctionSig>, offset: u32, start: Ptr<u8>, end: Ptr<u8>) -> Self {
        Self { sig, offset, start, end }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LoadTransformationKind {
    Splat,
    Extend,
    ZeroExtend,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BodyLocalDecls {
    /// The size of the encoded declarations.
    /// size of encoded declarations
    pub encoded_size: u32,
    pub num_locals: u32,
    pub local_types: Ptr<ValueType>,
}

impl BodyLocalDecls {
    #[inline]
    pub unsafe fn new() -> Self { Self { encoded_size: 0, num_locals: 0, local_types: Ptr::null() } }
}

/// A simple forward iterator for bytecodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub base: Decoder,
}

rt::derives!(BytecodeIterator, base: Decoder);

impl BytecodeIterator {
    #[inline]
    pub unsafe fn destroy(&self) { Decoder::destroy(self); }
}

/// Base class for both iterators defined below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_base {
    pub ptr: Ptr<u8>,
    pub end: Ptr<u8>,
}

impl iterator_base {
    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(self.ptr < self.end);
        let v = opcode_length(self.ptr, self.end);
        self.m().ptr = self.ptr.offset(v as isize);
        self.p()
    }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.ptr == that.ptr }

    #[inline]
    pub unsafe fn new(ptr: Ptr<u8>, end: Ptr<u8>) -> Self { Self { ptr, end } }
}

/// If one wants to iterate over the bytecode without looking at {pc_offset()}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct opcode_iterator {
    pub base: iterator_base,
}

rt::derives!(opcode_iterator, base: iterator_base);

impl opcode_iterator {
    #[inline]
    // DCHECK_LT(ptr, end);
    pub unsafe fn deref(&self) -> WasmOpcode { *self.ptr as WasmOpcode }

    #[inline]
    pub unsafe fn new(ptr: Ptr<u8>, end: Ptr<u8>) -> Self { Self { base: iterator_base::new(ptr, end) } }
}

/// If one wants to iterate over the instruction offsets without looking at
/// opcodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct offset_iterator {
    pub base: iterator_base,
    pub start: Ptr<u8>,
}

rt::derives!(offset_iterator, base: iterator_base);

impl offset_iterator {
    #[inline]
    pub unsafe fn new(start: Ptr<u8>, ptr: Ptr<u8>, end: Ptr<u8>) -> Self {
        Self { base: iterator_base::new(ptr, end), start }
    }
}

impl BytecodeIterator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn opcodes(&self) -> iterator_range<opcode_iterator> {
        iterator_range::with_begin(opcode_iterator::new(self.pc, self.end), opcode_iterator::new(self.end, self.end))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn offsets(&self) -> iterator_range<offset_iterator> {
        iterator_range::with_begin(
            offset_iterator::new(self.start, self.pc, self.end),
            offset_iterator::new(self.start, self.end, self.end),
        )
    }

    #[inline]
    pub unsafe fn current(&self) -> WasmOpcode {
        self.read_u8::<NoValidationTag, DecoderNoName>(self.pc, DecoderNoName::new(c"expected bytecode".p()))
            as WasmOpcode
    }

    #[inline]
    pub unsafe fn next(&self) {
        if self.pc < self.end {
            let v = opcode_length(self.pc, self.end);
            self.m().pc = self.pc.offset(v as isize);
            if self.pc >= self.end {
                self.m().pc = self.end;
            }
        }
    }

    #[inline]
    pub unsafe fn has_next(&self) -> bool { self.pc < self.end }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIteratorVtable {
    pub destroy: unsafe fn(*mut BytecodeIterator),
    pub delete: unsafe fn(*mut BytecodeIterator),
    pub on_first_error: unsafe fn(*mut BytecodeIterator),
}

impl rt::Destroy for BytecodeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeIterator) { BytecodeIterator::destroy(&*this) }
}

pub static BYTECODE_ITERATOR_VTABLE: rt::Const<(rt::VTable<BytecodeIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeIteratorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
    },
},));

// DCHECK_NOT_NULL(module);
// DCHECK_EQ(0, decls->encoded_size);
pub trait Construct: Sized {
    unsafe fn construct(
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        enabled: WasmEnabledFeatures,
        detected: Ptr<WasmDetectedFeatures>,
        sig: Ptr<FunctionSig>,
        start: Ptr<u8>,
        end: Ptr<u8>,
        buffer_offset: u32,
    );
}
// DCHECK(decoder.ok());
// DCHECK_NULL(decls->local_types);

pub trait DecodeLocals: Sized {
    unsafe fn decode_locals(&self, pc: Ptr<u8>) -> u32;
}

pub unsafe fn decode_local_decls_wasm_module<ValidationTag: Copy, const N: bool>(
    enabled: WasmEnabledFeatures,
    decls: Ptr<BodyLocalDecls>,
    module: Ptr<WasmModule>,
    start: Ptr<u8>,
    end: Ptr<u8>,
    zone: Ptr<Zone>,
) -> bool
where
    WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }>: Construct + DecodeLocals,
    ValidationTag: NoSig,
{
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }>, decoder = <WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }> as Construct>::construct(zone, module, enabled, unused_detected_features.p(), <ValidationTag as NoSig>::value().p().cast(), start, end, 0));
    decls.m().encoded_size =
        <WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }> as DecodeLocals>::decode_locals(
            &decoder,
            decoder.pc(),
        );
    if N && decoder.failed() {
        // DCHECK_EQ(0, decls->encoded_size);
        return false;
    }
    // DCHECK(decoder.ok());
    // Copy the decoded locals types into {decls->local_types}.
    // DCHECK_NULL(decls->local_types);
    decls.m().num_locals = decoder.num_locals;
    decls.m().local_types = decoder.local_types;
    true
}

pub trait NoSig: Sized {
    unsafe fn value() -> &'static rt::Const<FixedSizeSignature0<ValueType>>;
}

pub static NO_SIG: rt::Const<FixedSizeSignature0<ValueType>> = rt::Const::new(rt::zeroed());

rt::forward!(FullValidationTag as NoSig: value() -> &'static rt::Const<FixedSizeSignature0<ValueType>> = &NO_SIG);
rt::forward!(NoValidationTag as NoSig: value() -> &'static rt::Const<FixedSizeSignature0<ValueType>> = &NO_SIG);

pub unsafe fn decode_local_decls(
    enabled: WasmEnabledFeatures,
    decls: Ptr<BodyLocalDecls>,
    start: Ptr<u8>,
    end: Ptr<u8>,
    zone: Ptr<Zone>,
) {
    let no_module: Ptr<WasmModule> = Ptr::null();
    decode_local_decls_wasm_module::<NoValidationTag, { NoValidationTag::VALIDATE }>(
        enabled, decls, no_module, start, end, zone,
    );
}

pub unsafe fn validate_and_decode_local_decls_for_testing(
    enabled: WasmEnabledFeatures,
    decls: Ptr<BodyLocalDecls>,
    module: Ptr<WasmModule>,
    start: Ptr<u8>,
    end: Ptr<u8>,
    zone: Ptr<Zone>,
) -> bool {
    decode_local_decls_wasm_module::<FullValidationTag, { FullValidationTag::VALIDATE }>(
        enabled, decls, module, start, end, zone,
    )
}

impl BytecodeIterator {
    /// Create a new {BytecodeIterator}, starting after the locals declarations.
    pub unsafe fn construct(&self, start: Ptr<u8>, end: Ptr<u8>) {
        *self.p().cast::<Decoder>().m() = Decoder::with_start(start, end, 0);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_ITERATOR_VTABLE));
    }

    /// Create a new {BytecodeIterator}, starting with locals declarations.
    pub unsafe fn construct_with_decls(
        &self,
        start: Ptr<u8>,
        end: Ptr<u8>,
        decls: Ptr<BodyLocalDecls>,
        zone: Ptr<Zone>,
    ) {
        *self.p().cast::<Decoder>().m() = Decoder::with_start(start, end, 0);
        self.m().vptr = Ptr::new(rt::table!(BYTECODE_ITERATOR_VTABLE));
        rt::dcheck!(!decls.is_null());
        rt::dcheck!(!zone.is_null());
        decode_local_decls(WasmEnabledFeatures::all(), decls, start, end, zone);
        self.m().pc = self.pc.offset(decls.encoded_size as isize);
        if self.pc > self.end {
            self.m().pc = self.end;
        }
    }
}

pub unsafe fn validate_function_body(
    ret: Ptr<VoidResult>,
    zone: Ptr<Zone>,
    enabled: WasmEnabledFeatures,
    module: Ptr<WasmModule>,
    detected: Ptr<WasmDetectedFeatures>,
    body: Ptr<FunctionBody>,
) {
    rt::object!(WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>, decoder = <WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>>::construct(zone, module, enabled, detected, body));
    decoder.decode();
    decoder.to_result::<Ptr<rt::c_void>>(ret, Ptr::to(&mut Ptr::null()));
}

pub unsafe fn opcode_length(pc: Ptr<u8>, end: Ptr<u8>) -> u32 {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    let no_zone: Ptr<Zone> = Ptr::null();
    let no_module: Ptr<WasmModule> = Ptr::null();
    let no_sig: Ptr<FunctionSig> = Ptr::null();
    rt::object!(
        decoder = WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_no_validation_tag(
            no_zone,
            no_module,
            WasmEnabledFeatures::all(),
            unused_detected_features.p(),
            no_sig,
            pc,
            end,
            0
        )
    );
    WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_no_validation_tag(decoder, pc)
}

pub unsafe fn check_hardware_supports_simd() -> bool { CpuFeatures::supports_simd128() }

pub unsafe fn analyze_loop_assignment_for_testing(
    zone: Ptr<Zone>,
    num_locals: u32,
    start: Ptr<u8>,
    end: Ptr<u8>,
    loop_is_innermost: Ptr<bool>,
) -> Ptr<BitVector> {
    let no_features = WasmEnabledFeatures::none();
    let mut unused_detected_features = WasmDetectedFeatures::new();
    // TODO(14616): Extend this to shared functions.
    rt::object!(decoder = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(zone, Ptr::null(), no_features, unused_detected_features.p(), Ptr::null(), start, end, 0));
    WasmDecoder::analyze_loop_assignment::<{ FullValidationTag::VALIDATE }>(
        decoder,
        start,
        num_locals,
        zone,
        loop_is_innermost,
    )
}
