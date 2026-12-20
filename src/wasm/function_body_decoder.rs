// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder.cc, src/wasm/function-body-decoder.h

use crate::src::base::iterator::iterator_range;
use crate::src::codegen::cpu_features::CpuFeatures;
use crate::src::codegen::signature::{Signature, internal_FixedSizeSignature_bf14f};
use crate::src::utils::bit_vector::BitVector;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, Decoder_NoName, Decoder_NoValidationTag};
use crate::src::wasm::function_body_decoder_impl::{WasmDecoder, WasmFullDecoder_FullValidationTag_EmptyInterface};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_result::Result_;
use crate::src::zone::zone::Zone;

pub unsafe fn DecodeLocalDecls_FullValidationTag(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    module: *const WasmModule,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) -> bool {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(decoder, WasmDecoder<Decoder_FullValidationTag, 0>);
    WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_75e10(
        decoder,
        zone,
        module,
        enabled,
        &raw mut unused_detected_features,
        DecodeLocalDecls_kNoSig.p() as *const Signature<ValueType>,
        start,
        end,
        0,
    );
    let _decoder = rt::guard(decoder);
    (*decls).encoded_size = WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_DecodeLocals_u8_ptr_7ae77(
        decoder,
        Decoder::pc(decoder as *const Decoder),
    );
    if Decoder_FullValidationTag::validate && Decoder::failed(decoder as *const Decoder) {
        return false;
    }
    // Copy the decoded locals types into {decls->local_types}.
    (*decls).num_locals = (*decoder).num_locals_;
    (*decls).local_types = (*decoder).local_types_;
    true
}

pub unsafe fn DecodeLocalDecls_NoValidationTag(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    module: *const WasmModule,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) -> bool {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    rt::local!(decoder, WasmDecoder<Decoder_NoValidationTag, 0>);
    WasmDecoder::<Decoder_NoValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_23853(
        decoder,
        zone,
        module,
        enabled,
        &raw mut unused_detected_features,
        DecodeLocalDecls_kNoSig.p() as *const Signature<ValueType>,
        start,
        end,
        0,
    );
    let _decoder = rt::guard(decoder);
    (*decls).encoded_size = WasmDecoder::<Decoder_NoValidationTag, 0>::wasm_DecodeLocals_u8_ptr_74164(
        decoder,
        Decoder::pc(decoder as *const Decoder),
    );
    if Decoder_NoValidationTag::validate && Decoder::failed(decoder as *const Decoder) {
        return false;
    }
    // Copy the decoded locals types into {decls->local_types}.
    (*decls).num_locals = (*decoder).num_locals_;
    (*decls).local_types = (*decoder).local_types_;
    true
}

pub static DecodeLocalDecls_kNoSig: rt::Const<internal_FixedSizeSignature_bf14f<ValueType>> =
    rt::Const::new(rt::zeroed());

pub unsafe fn DecodeLocalDecls(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) {
    let kNoModule: *mut WasmModule = std::ptr::null_mut::<WasmModule>();
    DecodeLocalDecls_NoValidationTag(enabled, decls, kNoModule, start, end, zone);
}

pub unsafe fn ValidateAndDecodeLocalDeclsForTesting(
    enabled: WasmEnabledFeatures,
    decls: *mut BodyLocalDecls,
    module: *const WasmModule,
    start: *const u8,
    end: *const u8,
    zone: *mut Zone,
) -> bool {
    DecodeLocalDecls_FullValidationTag(enabled, decls, module, start, end, zone)
}

impl BytecodeIterator {
    /// Create a new {BytecodeIterator}, starting after the locals declarations.
    pub unsafe fn ctor(this: *mut Self, start: *const u8, end: *const u8) {
        Decoder::ctor_u8_ptr_u8_ptr_u32(this as *mut Decoder, start, end, 0);
        (*this).base.vptr = &raw const BytecodeIterator_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Create a new {BytecodeIterator}, starting with locals declarations.
    pub unsafe fn ctor_BodyLocalDecls_ptr(
        this: *mut Self,
        start: *const u8,
        end: *const u8,
        decls: *mut BodyLocalDecls,
        zone: *mut Zone,
    ) {
        Decoder::ctor_u8_ptr_u8_ptr_u32(this as *mut Decoder, start, end, 0);
        (*this).base.vptr = &raw const BytecodeIterator_VTABLE.0.0.slots as *const rt::Table;
        DecodeLocalDecls(WasmEnabledFeatures::All(), decls, start, end, zone);
        (*this).base.pc_ = (*this).base.pc_.offset((*decls).encoded_size as isize);
        if (*this).base.pc_ > (*this).base.end_ {
            (*this).base.pc_ = (*this).base.end_;
        }
    }
}

pub unsafe fn ValidateFunctionBody(
    ret: *mut Result_<*mut rt::c_void>,
    zone: *mut Zone,
    enabled: WasmEnabledFeatures,
    module: *const WasmModule,
    detected: *mut WasmDetectedFeatures,
    body: *const FunctionBody,
) {
    rt::local!(decoder, WasmFullDecoder_FullValidationTag_EmptyInterface);
    WasmFullDecoder_FullValidationTag_EmptyInterface::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_a89af(
        decoder, zone, module, enabled, detected, body,
    );
    let _decoder = rt::guard(decoder);
    WasmFullDecoder_FullValidationTag_EmptyInterface::wasm_Decode_37d62(decoder);
    Decoder::toResult_mutrtcvoid_mutrtcvoid(ret, decoder as *mut Decoder, &mut std::ptr::null_mut::<rt::c_void>());
}

pub unsafe fn OpcodeLength(pc: *const u8, end: *const u8) -> u32 {
    let mut unused_detected_features = WasmDetectedFeatures::new();
    let no_zone: *mut Zone = std::ptr::null_mut::<Zone>();
    let no_module: *mut WasmModule = std::ptr::null_mut::<WasmModule>();
    let no_sig: *mut Signature<ValueType> = std::ptr::null_mut::<Signature<ValueType>>();
    rt::local!(decoder, WasmDecoder<Decoder_NoValidationTag, 0>);
    WasmDecoder::<Decoder_NoValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_23853(
        decoder,
        no_zone,
        no_module,
        WasmEnabledFeatures::All(),
        &raw mut unused_detected_features,
        no_sig,
        pc,
        end,
        0,
    );
    let _decoder = rt::guard(decoder);
    WasmDecoder::<Decoder_NoValidationTag, 0>::OpcodeLength(decoder, pc)
}

pub unsafe fn CheckHardwareSupportsSimd() -> bool { CpuFeatures::SupportsSimd128() }

pub unsafe fn AnalyzeLoopAssignmentForTesting(
    zone: *mut Zone,
    num_locals: u32,
    start: *const u8,
    end: *const u8,
    loop_is_innermost: *mut bool,
) -> *mut BitVector {
    let no_features = WasmEnabledFeatures::None_();
    let mut unused_detected_features = WasmDetectedFeatures::new();
    // TODO(14616): Extend this to shared functions.
    rt::local!(decoder, WasmDecoder<Decoder_FullValidationTag, 0>);
    WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_75e10(
        decoder,
        zone,
        std::ptr::null::<WasmModule>(),
        no_features,
        &raw mut unused_detected_features,
        std::ptr::null::<Signature<ValueType>>(),
        start,
        end,
        0,
    );
    let _decoder = rt::guard(decoder);
    WasmDecoder::<Decoder_FullValidationTag, 0>::AnalyzeLoopAssignment_WasmDecoder_FullValidationTag_ptr(
        decoder,
        start,
        num_locals,
        zone,
        loop_is_innermost,
    )
}

/// A wrapper around the signature and bytes of a function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBody {
    /// function signature
    pub sig: *const Signature<ValueType>,
    /// offset in the module bytes, for error reporting
    pub offset: u32,
    /// start of the function body
    pub start: *const u8,
    /// end of the function body
    pub end: *const u8,
}

impl FunctionBody {
    #[inline]
    pub unsafe fn new(sig: *const Signature<ValueType>, offset: u32, start: *const u8, end: *const u8) -> Self {
        Self { sig, offset, start, end }
    }
}

pub type LoadTransformationKind = u8;
pub mod load_transformation_kind {
    pub const kSplat: u8 = 0;
    pub const kExtend: u8 = 1;
    pub const kZeroExtend: u8 = 2;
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
    pub unsafe fn new() -> Self {
        Self { encoded_size: 0, num_locals: 0, local_types: std::ptr::null_mut::<ValueType>() }
    }
}

/// A simple forward iterator for bytecodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator {
    pub base: Decoder,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator_vtable {
    pub destroy: unsafe fn(*mut BytecodeIterator),
    pub delete: unsafe fn(*mut BytecodeIterator),
    pub onFirstError: unsafe fn(*mut BytecodeIterator),
}

impl rt::Destroy for BytecodeIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut BytecodeIterator) { BytecodeIterator::dtor(this) }
}

pub static BytecodeIterator_VTABLE: rt::Const<(rt::VTable<BytecodeIterator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeIterator_vtable {
        destroy: BytecodeIterator::dtor,
        delete: |p0| unsafe {
            BytecodeIterator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
    },
},));

impl BytecodeIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Decoder::dtor(this as *mut Decoder); }
}

/// Base class for both iterators defined below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator_iterator_base {
    pub ptr_: *const u8,
    pub end_: *const u8,
}

impl BytecodeIterator_iterator_base {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        let v_1 = OpcodeLength((*this).ptr_, (*this).end_);
        (*this).ptr_ = (*this).ptr_.offset(v_1 as isize);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, that: Self) -> bool { self.ptr_ == that.ptr_ }

    #[inline]
    pub unsafe fn new(ptr: *const u8, end: *const u8) -> Self { Self { ptr_: ptr, end_: end } }
}

/// If one wants to iterate over the bytecode without looking at {pc_offset()}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator_opcode_iterator {
    pub base: BytecodeIterator_iterator_base,
}

impl BytecodeIterator_opcode_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> WasmOpcode { *(*this).base.ptr_ as WasmOpcode }

    #[inline]
    pub unsafe fn new(ptr: *const u8, end: *const u8) -> Self {
        Self { base: BytecodeIterator_iterator_base::new(ptr, end) }
    }
}

/// If one wants to iterate over the instruction offsets without looking at
/// opcodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeIterator_offset_iterator {
    pub base: BytecodeIterator_iterator_base,
    pub start_: *const u8,
}

impl BytecodeIterator_offset_iterator {
    #[inline]
    pub unsafe fn new(start: *const u8, ptr: *const u8, end: *const u8) -> Self {
        Self { base: BytecodeIterator_iterator_base::new(ptr, end), start_: start }
    }
}

impl BytecodeIterator {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn opcodes(this: *const Self) -> iterator_range<BytecodeIterator_opcode_iterator> {
        iterator_range::<BytecodeIterator_opcode_iterator>::new_T(
            BytecodeIterator_opcode_iterator::new((*this).base.pc_, (*this).base.end_),
            BytecodeIterator_opcode_iterator::new((*this).base.end_, (*this).base.end_),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn offsets(this: *const Self) -> iterator_range<BytecodeIterator_offset_iterator> {
        iterator_range::<BytecodeIterator_offset_iterator>::new_T(
            BytecodeIterator_offset_iterator::new((*this).base.start_, (*this).base.pc_, (*this).base.end_),
            BytecodeIterator_offset_iterator::new((*this).base.start_, (*this).base.end_, (*this).base.end_),
        )
    }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> WasmOpcode {
        Decoder::read_u8_NoValidationTag(
            this as *mut Decoder,
            (*this).base.pc_,
            Decoder_NoName::new(c"expected bytecode".as_ptr()),
        ) as WasmOpcode
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) {
        if (*this).base.pc_ < (*this).base.end_ {
            let v_1 = OpcodeLength((*this).base.pc_, (*this).base.end_);
            (*this).base.pc_ = (*this).base.pc_.offset(v_1 as isize);
            if (*this).base.pc_ >= (*this).base.end_ {
                (*this).base.pc_ = (*this).base.end_;
            }
        }
    }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool { (*this).base.pc_ < (*this).base.end_ }
}
