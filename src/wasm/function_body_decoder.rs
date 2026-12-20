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
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::iterator::iterator_range;

/// A wrapper around the signature and bytes of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBody {
    /// function signature
    pub sig: *const FunctionSig,
    /// offset in the module bytes, for error reporting
    pub offset: u32,
    /// start of the function body
    pub start: *const u8,
    /// end of the function body
    pub end: *const u8,
}

impl FunctionBody {
    #[inline]
    pub unsafe fn new(sig: *const FunctionSig, offset: u32, start: *const u8, end: *const u8) -> Self {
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
    pub local_types: *mut ValueType,
}

impl BodyLocalDecls {
    #[inline]
    pub unsafe fn new() -> Self { Self { encoded_size: 0, num_locals: 0, local_types: ptr::null_mut() } }
}

/// A simple forward iterator for bytecodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub base: Decoder,
}

impl BytecodeIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Decoder::destroy(this as *mut Decoder); }
}

/// Base class for both iterators defined below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_base {
    pub ptr: *const u8,
    pub end: *const u8,
}

impl iterator_base {
    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        rt::dcheck!((*this).ptr < (*this).end);
        let v = opcode_length((*this).ptr, (*this).end);
        (*this).ptr = (*this).ptr.offset(v as isize);
        this
    }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.ptr == that.ptr }

    #[inline]
    pub unsafe fn new(ptr: *const u8, end: *const u8) -> Self { Self { ptr, end } }
}

/// If one wants to iterate over the bytecode without looking at {pc_offset()}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct opcode_iterator {
    pub base: iterator_base,
}

impl opcode_iterator {
    #[inline]
    // DCHECK_LT(ptr, end);
    pub unsafe fn deref(this: *mut Self) -> WasmOpcode { *(*this).base.ptr as WasmOpcode }

    #[inline]
    pub unsafe fn new(ptr: *const u8, end: *const u8) -> Self { Self { base: iterator_base::new(ptr, end) } }
}

/// If one wants to iterate over the instruction offsets without looking at
/// opcodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct offset_iterator {
    pub base: iterator_base,
    pub start: *const u8,
}

impl offset_iterator {
    #[inline]
    pub unsafe fn new(start: *const u8, ptr: *const u8, end: *const u8) -> Self {
        Self { base: iterator_base::new(ptr, end), start }
    }
}

impl BytecodeIterator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn opcodes(this: *const Self) -> iterator_range<opcode_iterator> {
        iterator_range::with_begin(
            opcode_iterator::new((*this).base.pc, (*this).base.end),
            opcode_iterator::new((*this).base.end, (*this).base.end),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn offsets(this: *const Self) -> iterator_range<offset_iterator> {
        iterator_range::with_begin(
            offset_iterator::new((*this).base.start, (*this).base.pc, (*this).base.end),
            offset_iterator::new((*this).base.start, (*this).base.end, (*this).base.end),
        )
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> WasmOpcode {
        Decoder::read_u8::<NoValidationTag, _>(
            this as *mut Decoder,
            (*this).base.pc,
            DecoderNoName::new(c"expected bytecode".as_ptr()),
        ) as WasmOpcode
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        if (*this).base.pc < (*this).base.end {
            let v = opcode_length((*this).base.pc, (*this).base.end);
            (*this).base.pc = (*this).base.pc.offset(v as isize);
            if (*this).base.pc >= (*this).base.end {
                (*this).base.pc = (*this).base.end;
            }
        }
    }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).base.pc < (*this).base.end }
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
    unsafe fn destroy(this: *mut BytecodeIterator) { BytecodeIterator::destroy(this) }
}

pub static BYTECODE_ITERATOR_VTABLE: rt::Const<(rt::VTable<BytecodeIteratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeIteratorVtable {
        destroy: BytecodeIterator::destroy,
        delete: |p0| unsafe {
            BytecodeIterator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
    },
},));

// DCHECK_NOT_NULL(module);
// DCHECK_EQ(0, decls->encoded_size);
pub trait Construct: Sized {
    unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        enabled: WasmEnabledFeatures,
        detected: *mut WasmDetectedFeatures,
        sig: *const FunctionSig,
        start: *const u8,
        end: *const u8,
        buffer_offset: u32,
    );
}
// DCHECK(decoder.ok());
// DCHECK_NULL(decls->local_types);

pub trait DecodeLocals: Sized {
    unsafe fn decode_locals(this: *mut Self, pc: *const u8) -> u32;
}

pub unsafe fn decode_local_decls_wasm_module<ValidationTag: Copy, const N: bool>(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    module: *const WasmModule,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) -> bool
where
    WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }>: rt::Destroy + Construct + DecodeLocals,
    ValidationTag: NoSig,
{
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::object!(WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }>, decoder = <WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }> as Construct>::construct(zone, module, enabled, &raw mut unused_detected_features, <ValidationTag as NoSig>::value().p() as *const FunctionSig, start, end, 0));
    (*decls).encoded_size =
        <WasmDecoder<ValidationTag, { DecodingMode::FunctionBody as u32 }> as DecodeLocals>::decode_locals(
            decoder,
            Decoder::pc(decoder as *const Decoder),
        );
    if N && Decoder::failed(decoder as *const Decoder) {
        // DCHECK_EQ(0, decls->encoded_size);
        return false;
    }
    // DCHECK(decoder.ok());
    // Copy the decoded locals types into {decls->local_types}.
    // DCHECK_NULL(decls->local_types);
    (*decls).num_locals = (*decoder).num_locals;
    (*decls).local_types = (*decoder).local_types;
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
    decls: *mut BodyLocalDecls,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) {
    let no_module: *mut WasmModule = ptr::null_mut();
    decode_local_decls_wasm_module::<NoValidationTag, { NoValidationTag::VALIDATE }>(
        enabled, decls, no_module, start, end, zone,
    );
}

pub unsafe fn validate_and_decode_local_decls_for_testing(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    module: *const WasmModule,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) -> bool {
    decode_local_decls_wasm_module::<FullValidationTag, { FullValidationTag::VALIDATE }>(
        enabled, decls, module, start, end, zone,
    )
}

impl BytecodeIterator {
    /// Create a new {BytecodeIterator}, starting after the locals declarations.
    pub unsafe fn construct(this: *mut Self, start: *const u8, end: *const u8) {
        *(this as *mut Decoder) = Decoder::with_start(start, end, 0);
        (*this).base.vptr = rt::table!(BYTECODE_ITERATOR_VTABLE);
    }

    /// Create a new {BytecodeIterator}, starting with locals declarations.
    pub unsafe fn construct_with_decls(
        this: *mut Self,
        start: *const u8,
        end: *const u8,
        decls: *mut BodyLocalDecls,
        zone: *mut Zone,
    ) {
        *(this as *mut Decoder) = Decoder::with_start(start, end, 0);
        (*this).base.vptr = rt::table!(BYTECODE_ITERATOR_VTABLE);
        rt::dcheck!(!decls.is_null());
        rt::dcheck!(!zone.is_null());
        decode_local_decls(WasmEnabledFeatures::all(), decls, start, end, zone);
        (*this).base.pc = (*this).base.pc.offset((*decls).encoded_size as isize);
        if (*this).base.pc > (*this).base.end {
            (*this).base.pc = (*this).base.end;
        }
    }
}

pub unsafe fn validate_function_body(
    ret: *mut VoidResult,
    zone: *mut Zone,
    enabled: WasmEnabledFeatures,
    module: *const WasmModule,
    detected: *mut WasmDetectedFeatures,
    body: *const FunctionBody,
) {
    rt::object!(WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>, decoder = <WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>>::construct(zone, module, enabled, detected, body));
    <WasmFullDecoder<FullValidationTag, EmptyInterface, { DecodingMode::FunctionBody as u32 }>>::decode(decoder);
    Decoder::to_result(ret, decoder as *mut Decoder, &mut ptr::null_mut::<rt::c_void>());
}

pub unsafe fn opcode_length(pc: *const u8, end: *const u8) -> u32 {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    let no_zone: *mut Zone = ptr::null_mut();
    let no_module: *mut WasmModule = ptr::null_mut();
    let no_sig: *mut FunctionSig = ptr::null_mut();
    rt::object!(
        decoder = WasmDecoder::<NoValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_no_validation_tag(
            no_zone,
            no_module,
            WasmEnabledFeatures::all(),
            &raw mut unused_detected_features,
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
    zone: *mut Zone,
    num_locals: u32,
    start: *const u8,
    end: *const u8,
    loop_is_innermost: *mut bool,
) -> *mut BitVector {
    let no_features = WasmEnabledFeatures::none();
    let mut unused_detected_features = WasmDetectedFeatures::new();
    // TODO(14616): Extend this to shared functions.
    rt::object!(decoder = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(zone, ptr::null(), no_features, &raw mut unused_detected_features, ptr::null(), start, end, 0));
    WasmDecoder::analyze_loop_assignment::<{ FullValidationTag::VALIDATE }>(
        decoder,
        start,
        num_locals,
        zone,
        loop_is_innermost,
    )
}
