// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/reloc-info-inl.h, src/codegen/reloc-info.cc, src/codegen/reloc-info.h

use crate::include::v8_internal::kNullAddress;
use crate::opaque::JSDispatchHandleAliasTag;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_32219;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::base::vlq::{VLQDecodeUnsigned, base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_86be7};
use crate::src::codegen::code_reference::CodeReference;
use crate::src::codegen::x64::assembler_x64::{Assembler, RelocInfo_kApplyMask};
use crate::src::common::code_memory_access::WritableJitAllocation;
use crate::src::common::globals::{kBitsPerByte, kIntSize, kJSDispatchHandleSize, kNullJSDispatchHandle};
use crate::src::flags::flags::FlagValues;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::visitors::{ObjectVisitor, ObjectVisitor_vtable};
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::utils::utils::is_uintn;

impl RelocInfo {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn Visit_ObjectVisitor(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        visitor: *mut ObjectVisitor,
    ) {
        let mode = Self::rmode(this);
        if Self::IsEmbeddedObjectMode(mode) {
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitEmbeddedPointer)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::IsCodeTargetMode(mode) {
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitCodeTarget)(visitor, rt::same_bytes(host), this);
        } else if Self::IsExternalReference(mode) {
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitExternalReference)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::IsInternalReference(mode) || Self::IsInternalReferenceEncoded(mode) {
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitInternalReference)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::IsBuiltinEntryMode(mode) {
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitOffHeapTarget)(
                visitor,
                rt::same_bytes(host),
                this,
            );
        } else if Self::IsJSDispatchHandle(mode) {
            // This would need to pass the RelocInfo if dispatch entries were allowed
            // to move and we needed to update this slot.
            ((**(visitor as *const *const ObjectVisitor_vtable)).VisitJSDispatchTableEntry_2)(
                visitor,
                rt::same_bytes(host),
                rt::same_bytes(Self::js_dispatch_handle(this)),
            );
        }
    }
}

impl WritableRelocInfo {
    #[inline(always)]
    pub unsafe fn set_target_object_Tagged_InstructionStream(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        target: Tagged_HeapObject,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Self::set_target_object(this, target, icache_flush_mode);
        if !FlagValues::disable_write_barriers.to_bool() {
            WriteBarrier::ForRelocInfo(host, this as *mut RelocInfo, target, write_barrier_mode);
        }
    }
}

impl RelocIteratorBase<RelocInfo> {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, reloc_info: RelocInfo, pos: *const u8, end: *const u8, mode_mask: i32) {
        (*this).pos_ = pos;
        (*this).end_ = end;
        (*this).rinfo_ = reloc_info;
        (*this).done_ = false;
        (*this).mode_mask_ = mode_mask;
        // Relocation info is read backwards.
        if (*this).mode_mask_ == 0 {
            (*this).pos_ = (*this).end_;
        }
        Self::internal_next_e2fc6(this);
    }

    pub unsafe fn internal_AdvanceReadInt_1fd99(this: *mut Self) {
        let mut x: i32 = 0;
        for i in 0..kIntSize {
            (*this).pos_ = (*this).pos_.sub(1);
            x |= (*(*this).pos_ as i32).wrapping_shl(i.wrapping_mul(kBitsPerByte) as u32);
        }
        (*this).rinfo_.data_ = x as isize;
    }

    pub unsafe fn internal_AdvanceReadLongPCJump_29b1c(this: *mut Self) {
        // Read the 32-kSmallPCDeltaBits most significant bits of the
        // pc jump as a VLQ encoded integer.
        let pc_jump =
            VLQDecodeUnsigned::<RelocInfo>(&mut RelocIteratorBase_AdvanceReadLongPCJump_Lambda::<RelocInfo> {
                this_: this,
            });
        // The least significant kSmallPCDeltaBits bits will be added
        // later.
        (*this).rinfo_.pc_ = (*this).rinfo_.pc_.wrapping_add(pc_jump.wrapping_shl(kSmallPCDeltaBits as u32) as usize);
    }

    #[inline]
    pub unsafe fn internal_ReadShortData_45bbb(this: *mut Self) {
        let unsigned_b = *(*this).pos_;
        (*this).rinfo_.data_ = unsigned_b as isize;
    }

    pub unsafe fn internal_next_e2fc6(this: *mut Self) {
        // Basically, do the opposite of RelocInfoWriter::Write.
        // Reading of data is as far as possible avoided for unwanted modes,
        // but we must always update the pc.
        //
        // We exit this loop by returning when we find a mode we want.
        while (*this).pos_ > (*this).end_ {
            let tag = Self::AdvanceGetTag(this);
            if tag == kEmbeddedObjectTag {
                Self::internal_ReadShortTaggedPC_8b035(this);
                if Self::internal_SetMode_Mode_51add(this, RelocInfo::FULL_EMBEDDED_OBJECT) {
                    return;
                }
            } else if tag == kCodeTargetTag {
                Self::internal_ReadShortTaggedPC_8b035(this);
                if Self::internal_SetMode_Mode_51add(this, RelocInfo::CODE_TARGET) {
                    return;
                }
            } else if tag == kWasmStubCallTag {
                Self::internal_ReadShortTaggedPC_8b035(this);
                if Self::internal_SetMode_Mode_51add(this, RelocInfo::WASM_STUB_CALL) {
                    return;
                }
            } else {
                let rmode = Self::GetMode(this);
                if rmode == RelocInfo::PC_JUMP {
                    Self::internal_AdvanceReadLongPCJump_29b1c(this);
                } else {
                    Self::internal_AdvanceReadPC_98279(this);
                    if RelocInfo::IsDeoptReason(rmode) {
                        Self::Advance(this, 1);
                        if Self::internal_SetMode_Mode_51add(this, rmode) {
                            Self::internal_ReadShortData_45bbb(this);
                            return;
                        }
                    } else if RelocInfo::IsConstPool(rmode)
                        || RelocInfo::IsVeneerPool(rmode)
                        || RelocInfo::IsDeoptId(rmode)
                        || RelocInfo::IsDeoptPosition(rmode)
                        || RelocInfo::IsDeoptNodeId(rmode)
                    {
                        if Self::internal_SetMode_Mode_51add(this, rmode) {
                            Self::internal_AdvanceReadInt_1fd99(this);
                            return;
                        }
                        Self::Advance(this, kIntSize);
                    } else if Self::internal_SetMode_Mode_51add(this, rmode) {
                        return;
                    }
                }
            }
        }
        (*this).done_ = true;
    }

    /// Used for efficiently skipping unwanted modes.
    #[inline]
    pub unsafe fn internal_SetMode_Mode_51add(this: *mut Self, mode: RelocInfo_Mode) -> bool {
        if ((*this).mode_mask_ & 1i32.wrapping_shl(mode as u32)) == 0 {
            return false;
        }
        (*this).rinfo_.rmode_ = mode;
        true
    }

    #[inline]
    pub unsafe fn internal_AdvanceReadPC_98279(this: *mut Self) {
        (*this).pos_ = (*this).pos_.sub(1);
        let v_1 = *(*this).pos_ as usize;
        (*this).rinfo_.pc_ = (*this).rinfo_.pc_.wrapping_add(v_1);
    }

    #[inline]
    pub unsafe fn internal_ReadShortTaggedPC_8b035(this: *mut Self) {
        (*this).rinfo_.pc_ =
            (*this).rinfo_.pc_.wrapping_add((*(*this).pos_ as i32).wrapping_shr(kTagBits as u32) as usize);
    }
}

impl RelocIteratorBase<WritableRelocInfo> {
    #[inline(always)]
    pub unsafe fn ctor_WritableRelocInfo(
        this: *mut Self,
        reloc_info: WritableRelocInfo,
        pos: *const u8,
        end: *const u8,
        mode_mask: i32,
    ) {
        (*this).pos_ = pos;
        (*this).end_ = end;
        (*this).rinfo_ = reloc_info;
        (*this).done_ = false;
        (*this).mode_mask_ = mode_mask;
        // Relocation info is read backwards.
        if (*this).mode_mask_ == 0 {
            (*this).pos_ = (*this).end_;
        }
        Self::internal_next_5a58e(this);
    }

    pub unsafe fn internal_AdvanceReadInt_6d2f8(this: *mut Self) {
        let mut x: i32 = 0;
        for i in 0..kIntSize {
            (*this).pos_ = (*this).pos_.sub(1);
            x |= (*(*this).pos_ as i32).wrapping_shl(i.wrapping_mul(kBitsPerByte) as u32);
        }
        (*this).rinfo_.base.data_ = x as isize;
    }

    pub unsafe fn internal_AdvanceReadLongPCJump_7c576(this: *mut Self) {
        // Read the 32-kSmallPCDeltaBits most significant bits of the
        // pc jump as a VLQ encoded integer.
        let pc_jump = VLQDecodeUnsigned::<WritableRelocInfo>(&mut RelocIteratorBase_AdvanceReadLongPCJump_Lambda::<
            WritableRelocInfo,
        > {
            this_: this,
        });
        // The least significant kSmallPCDeltaBits bits will be added
        // later.
        (*this).rinfo_.base.pc_ =
            (*this).rinfo_.base.pc_.wrapping_add(pc_jump.wrapping_shl(kSmallPCDeltaBits as u32) as usize);
    }

    #[inline]
    pub unsafe fn internal_ReadShortData_2f462(this: *mut Self) {
        let unsigned_b = *(*this).pos_;
        (*this).rinfo_.base.data_ = unsigned_b as isize;
    }

    pub unsafe fn internal_next_5a58e(this: *mut Self) {
        // Basically, do the opposite of RelocInfoWriter::Write.
        // Reading of data is as far as possible avoided for unwanted modes,
        // but we must always update the pc.
        //
        // We exit this loop by returning when we find a mode we want.
        while (*this).pos_ > (*this).end_ {
            let tag = Self::AdvanceGetTag(this);
            if tag == kEmbeddedObjectTag {
                Self::internal_ReadShortTaggedPC_d189d(this);
                if Self::internal_SetMode_Mode_1fcf7(this, RelocInfo::FULL_EMBEDDED_OBJECT) {
                    return;
                }
            } else if tag == kCodeTargetTag {
                Self::internal_ReadShortTaggedPC_d189d(this);
                if Self::internal_SetMode_Mode_1fcf7(this, RelocInfo::CODE_TARGET) {
                    return;
                }
            } else if tag == kWasmStubCallTag {
                Self::internal_ReadShortTaggedPC_d189d(this);
                if Self::internal_SetMode_Mode_1fcf7(this, RelocInfo::WASM_STUB_CALL) {
                    return;
                }
            } else {
                let rmode = Self::GetMode(this);
                if rmode == RelocInfo::PC_JUMP {
                    Self::internal_AdvanceReadLongPCJump_7c576(this);
                } else {
                    Self::internal_AdvanceReadPC_1d4cd(this);
                    if RelocInfo::IsDeoptReason(rmode) {
                        Self::Advance(this, 1);
                        if Self::internal_SetMode_Mode_1fcf7(this, rmode) {
                            Self::internal_ReadShortData_2f462(this);
                            return;
                        }
                    } else if RelocInfo::IsConstPool(rmode)
                        || RelocInfo::IsVeneerPool(rmode)
                        || RelocInfo::IsDeoptId(rmode)
                        || RelocInfo::IsDeoptPosition(rmode)
                        || RelocInfo::IsDeoptNodeId(rmode)
                    {
                        if Self::internal_SetMode_Mode_1fcf7(this, rmode) {
                            Self::internal_AdvanceReadInt_6d2f8(this);
                            return;
                        }
                        Self::Advance(this, kIntSize);
                    } else if Self::internal_SetMode_Mode_1fcf7(this, rmode) {
                        return;
                    }
                }
            }
        }
        (*this).done_ = true;
    }

    #[inline]
    pub unsafe fn internal_SetMode_Mode_1fcf7(this: *mut Self, mode: RelocInfo_Mode) -> bool {
        if ((*this).mode_mask_ & 1i32.wrapping_shl(mode as u32)) == 0 {
            return false;
        }
        (*this).rinfo_.base.rmode_ = mode;
        true
    }

    #[inline]
    pub unsafe fn internal_AdvanceReadPC_1d4cd(this: *mut Self) {
        (*this).pos_ = (*this).pos_.sub(1);
        let v_1 = *(*this).pos_ as usize;
        (*this).rinfo_.base.pc_ = (*this).rinfo_.base.pc_.wrapping_add(v_1);
    }

    #[inline]
    pub unsafe fn internal_ReadShortTaggedPC_d189d(this: *mut Self) {
        (*this).rinfo_.base.pc_ =
            (*this).rinfo_.base.pc_.wrapping_add((*(*this).pos_ as i32).wrapping_shr(kTagBits as u32) as usize);
    }
}

impl RelocInfo {
    /// Returns address and size of a slot for garbage collection reasons. Only
    /// usable if `IsGCRelocMode()` is true.
    #[inline(always)]
    pub unsafe fn target_address_address_for_gc(this: *mut Self) -> usize {
        if (*this).rmode_ == Self::JS_DISPATCH_HANDLE {
            return (*this).pc_;
        }
        Self::target_address_address(this)
    }

    #[inline(always)]
    pub unsafe fn target_address_size_for_gc(this: *mut Self) -> u32 {
        if (*this).rmode_ == Self::JS_DISPATCH_HANDLE {
            return kJSDispatchHandleSize as u32;
        }
        Self::target_address_size(this) as u32
    }
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn WriteLongPCJump(this: *mut Self, pc_delta: u32) -> u32 {
        // Return if the pc_delta can fit in kSmallPCDeltaBits bits.
        // Otherwise write a variable length PC jump for the bits that do
        // not fit in the kSmallPCDeltaBits bits.
        if is_uintn(pc_delta as isize, kSmallPCDeltaBits as u32) {
            return pc_delta;
        }
        Self::WriteMode(this, RelocInfo::PC_JUMP);
        let pc_jump = pc_delta.wrapping_shr(kSmallPCDeltaBits as u32);
        base_VLQEncodeUnsigned_Lambda_Lambda_ref_u32_23_86be7(
            &mut RelocInfoWriter_WriteLongPCJump_Lambda { this_: this },
            pc_jump,
        );
        // Return the remaining kSmallPCDeltaBits of the pc_delta.
        pc_delta & kSmallPCDeltaMask as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInfoWriter_WriteLongPCJump_Lambda {
    pub this_: *mut RelocInfoWriter,
}

impl RelocInfoWriter_WriteLongPCJump_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, byte: u8) {
        let p_1 = &raw mut (*(*this).this_).pos_;
        *p_1 = (*p_1).sub(1);
        **p_1 = byte;
    }
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn WriteShortTaggedPC(this: *mut Self, mut pc_delta: u32, tag: i32) {
        // Write a byte of tagged pc-delta, possibly preceded by an explicit pc-jump.
        pc_delta = Self::WriteLongPCJump(this, pc_delta);
        (*this).pos_ = (*this).pos_.sub(1);
        *(*this).pos_ = (pc_delta.wrapping_shl(kTagBits as u32) | tag as u32) as u8;
    }

    #[inline]
    pub unsafe fn WriteShortData(this: *mut Self, data_delta: u8) {
        (*this).pos_ = (*this).pos_.sub(1);
        *(*this).pos_ = data_delta;
    }

    #[inline]
    pub unsafe fn WriteMode(this: *mut Self, rmode: RelocInfo_Mode) {
        (*this).pos_ = (*this).pos_.sub(1);
        *(*this).pos_ = ((rmode as i32).wrapping_shl(kTagBits as u32) | kDefaultTag) as u8;
    }

    #[inline]
    pub unsafe fn WriteModeAndPC(this: *mut Self, mut pc_delta: u32, rmode: RelocInfo_Mode) {
        // Write two-byte tagged pc-delta, possibly preceded by var. length pc-jump.
        pc_delta = Self::WriteLongPCJump(this, pc_delta);
        Self::WriteMode(this, rmode);
        (*this).pos_ = (*this).pos_.sub(1);
        *(*this).pos_ = pc_delta as u8;
    }

    #[inline]
    pub unsafe fn WriteIntData(this: *mut Self, mut number: i32) {
        for _ in 0..kIntSize {
            (*this).pos_ = (*this).pos_.sub(1);
            *(*this).pos_ = number as u8;
            // Signed right shift is arithmetic shift.  Tested in test-utils.cc.
            number = number.wrapping_shr(kBitsPerByte as u32);
        }
    }

    pub unsafe fn Write(this: *mut Self, rinfo: *const RelocInfo) {
        let rmode = RelocInfo::rmode(rinfo);
        // Use unsigned delta-encoding for pc.
        let pc_delta = RelocInfo::pc(rinfo).wrapping_sub((*this).last_pc_ as usize) as u32;
        // The two most common modes are given small tags, and usually fit in a byte.
        if rmode == RelocInfo::FULL_EMBEDDED_OBJECT {
            Self::WriteShortTaggedPC(this, pc_delta, kEmbeddedObjectTag);
        } else if rmode == RelocInfo::CODE_TARGET {
            Self::WriteShortTaggedPC(this, pc_delta, kCodeTargetTag);
        } else if rmode == RelocInfo::WASM_STUB_CALL {
            Self::WriteShortTaggedPC(this, pc_delta, kWasmStubCallTag);
        } else {
            Self::WriteModeAndPC(this, pc_delta, rmode);
            if RelocInfo::IsDeoptReason(rmode) {
                Self::WriteShortData(this, RelocInfo::data(rinfo) as u8);
            } else if RelocInfo::IsConstPool(rmode)
                || RelocInfo::IsVeneerPool(rmode)
                || RelocInfo::IsDeoptId(rmode)
                || RelocInfo::IsDeoptPosition(rmode)
                || RelocInfo::IsDeoptNodeId(rmode)
            {
                Self::WriteIntData(this, RelocInfo::data(rinfo) as i32);
            }
        }
        (*this).last_pc_ = RelocInfo::pc(rinfo) as *mut u8;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocIteratorBase_AdvanceReadLongPCJump_Lambda<RelocInfoT> {
    pub this_: *mut RelocIteratorBase<RelocInfoT>,
}

impl<RelocInfoT: Copy> RelocIteratorBase_AdvanceReadLongPCJump_Lambda<RelocInfoT> {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u8 {
        let p_1 = &raw mut (*(*this).this_).pos_;
        *p_1 = (*p_1).sub(1);
        **p_1
    }
}

impl RelocIterator {
    /// Convenience wrapper.
    pub unsafe fn ctor_Tagged_Code(
        this: *mut Self,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        mode_mask: i32,
    ) {
        Self::ctor_Tagged_InstructionStream(this, Code::instruction_stream(code.op_arrow()), mode_mask);
    }

    /// Prefer using this ctor when possible:
    pub unsafe fn ctor_Tagged_InstructionStream(
        this: *mut Self,
        istream: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        mode_mask: i32,
    ) {
        Self::ctor_usize(
            this,
            InstructionStream::instruction_start(istream.op_arrow()),
            InstructionStream::constant_pool(istream.op_arrow()),
            PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
                InstructionStream::unchecked_relocation_info(istream.op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ),
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                InstructionStream::unchecked_relocation_info(istream.op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ),
            mode_mask,
        );
    }

    /// For the disassembler.
    pub unsafe fn ctor(this: *mut Self, code_reference: CodeReference) {
        Self::ctor_usize(
            this,
            CodeReference::instruction_start(&raw const code_reference),
            CodeReference::constant_pool(&raw const code_reference),
            CodeReference::relocation_end(&raw const code_reference),
            CodeReference::relocation_start(&raw const code_reference),
            kAllModesMask,
        );
    }

    /// For FinalizeEmbeddedCodeTargets when creating embedded builtins.
    pub unsafe fn ctor_EmbeddedData_ptr(
        this: *mut Self,
        embedded_data: *mut EmbeddedData,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
        mode_mask: i32,
    ) {
        Self::ctor_usize(
            this,
            EmbeddedData::InstructionStartOf(embedded_data, Code::builtin_id(code.op_arrow())),
            Code::constant_pool(code.op_arrow()),
            Code::relocation_end(code.op_arrow()),
            Code::relocation_start(code.op_arrow()),
            mode_mask,
        );
    }

    /// For Wasm.
    pub unsafe fn ctor_Vector_u8(
        this: *mut Self,
        instructions: base_Vector_02473<u8>,
        reloc_info: base_Vector_d161b<u8>,
        const_pool: usize,
        mode_mask: i32,
    ) {
        Self::ctor_usize(
            this,
            instructions.begin() as usize,
            const_pool,
            reloc_info.begin().add(reloc_info.size()),
            reloc_info.begin(),
            mode_mask,
        );
    }

    pub unsafe fn ctor_usize(
        this: *mut Self,
        pc: usize,
        constant_pool: usize,
        pos: *const u8,
        end: *const u8,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<RelocInfo>::ctor(
            this as *mut RelocIteratorBase<RelocInfo>,
            RelocInfo::new_isize(pc, RelocInfo::NO_INFO, 0, constant_pool),
            pos,
            end,
            mode_mask,
        );
    }
}

impl WritableRelocIterator {
    /// Constructor for iterating InstructionStreams.
    pub unsafe fn ctor(
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        istream: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        constant_pool: usize,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<WritableRelocInfo>::ctor_WritableRelocInfo(
            this as *mut RelocIteratorBase<WritableRelocInfo>,
            WritableRelocInfo::new_isize(
                jit_allocation,
                InstructionStream::instruction_start(istream.op_arrow()),
                RelocInfo::NO_INFO,
                0,
                constant_pool,
            ),
            PrimitiveArrayBase_TrustedByteArray_4388::internal_end_d0304(
                InstructionStream::unchecked_relocation_info(istream.op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ),
            PrimitiveArrayBase_TrustedByteArray_4388::internal_begin_61dbb(
                InstructionStream::unchecked_relocation_info(istream.op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase_TrustedByteArray_4388,
            ),
            mode_mask,
        );
    }

    /// Constructor for iterating Wasm code.
    pub unsafe fn ctor_Vector_u8(
        this: *mut Self,
        jit_allocation: *mut WritableJitAllocation,
        instructions: base_Vector_02473<u8>,
        reloc_info: base_Vector_d161b<u8>,
        constant_pool: usize,
        mode_mask: i32,
    ) {
        RelocIteratorBase::<WritableRelocInfo>::ctor_WritableRelocInfo(
            this as *mut RelocIteratorBase<WritableRelocInfo>,
            WritableRelocInfo::new_isize(
                jit_allocation,
                instructions.begin() as usize,
                RelocInfo::NO_INFO,
                0,
                constant_pool,
            ),
            reloc_info.begin().add(reloc_info.size()),
            reloc_info.begin(),
            mode_mask,
        );
    }
}

impl RelocInfo {
    // -----------------------------------------------------------------------------
    // Implementation of RelocInfo

    /// The static pendant to IsCodedSpecially, just for off-heap targets. Used
    /// during deserialization, when we don't actually have a RelocInfo handy.
    pub unsafe fn OffHeapTargetIsCodedSpecially() -> bool { false }

    pub unsafe fn wasm_call_address(this: *const Self) -> usize {
        Assembler::target_address_at((*this).pc_, (*this).constant_pool_)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_call_address(this: *mut Self, address: usize) {
        Assembler::set_target_address_at(
            (*this).base.pc_,
            (*this).base.constant_pool_,
            address,
            (*this).jit_allocation_,
            SKIP_ICACHE_FLUSH,
        );
    }
}

impl RelocInfo {
    pub unsafe fn wasm_stub_call_address(this: *const Self) -> usize {
        Assembler::target_address_at((*this).pc_, (*this).constant_pool_)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_stub_call_address(this: *mut Self, address: usize) {
        Assembler::set_target_address_at(
            (*this).base.pc_,
            (*this).base.constant_pool_,
            address,
            (*this).jit_allocation_,
            SKIP_ICACHE_FLUSH,
        );
    }
}

impl RelocInfo {
    pub unsafe fn wasm_canonical_sig_id(this: *const Self) -> u32 {
        Assembler::uint32_constant_at((*this).pc_, (*this).constant_pool_)
    }
}

impl WritableRelocInfo {
    pub unsafe fn set_wasm_canonical_sig_id(this: *mut Self, canonical_sig_id: u32) {
        Assembler::set_uint32_constant_at(
            (*this).base.pc_,
            (*this).base.constant_pool_,
            canonical_sig_id,
            (*this).jit_allocation_,
            SKIP_ICACHE_FLUSH,
        );
    }

    /// Use this overload only when an InstructionStream host is not available.
    pub unsafe fn set_target_address(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        Assembler::set_target_address_at(
            (*this).base.pc_,
            (*this).base.constant_pool_,
            target,
            (*this).jit_allocation_,
            icache_flush_mode,
        );
    }

    pub unsafe fn set_target_address_Tagged_InstructionStream(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        target: usize,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Self::set_target_address(this, target, icache_flush_mode);
        if RelocInfo::IsCodeTargetMode((*this).base.rmode_) && !FlagValues::disable_write_barriers.to_bool() {
            let target_code = InstructionStream::FromTargetAddress(target);
            WriteBarrier::ForRelocInfo(host, this as *mut RelocInfo, target_code.base, write_barrier_mode);
        }
    }

    pub unsafe fn set_js_dispatch_handle(
        this: *mut Self,
        host: internal_Tagged_c3d49<InstructionStream, Tagged_HeapObject>,
        mut handle: StrongAlias<JSDispatchHandleAliasTag, u32>,
        write_barrier_mode: WriteBarrierMode,
        icache_flush_mode: ICacheFlushMode,
    ) {
        Assembler::set_uint32_constant_at(
            (*this).base.pc_,
            (*this).base.constant_pool_,
            *StrongAlias::<JSDispatchHandleAliasTag, u32>::op_deref(&raw mut handle),
            (*this).jit_allocation_,
            icache_flush_mode,
        );
        if !FlagValues::disable_write_barriers.to_bool()
            && !base_op_eq_T_T_53011::<JSDispatchHandleAliasTag>(handle, kNullJSDispatchHandle)
        {
            WriteBarrier::ForJSDispatchHandle_Tagged_HeapObject(host.base, handle, write_barrier_mode);
        }
    }
}

impl RelocInfo {
    pub unsafe fn set_off_heap_target_address(this: *mut Self, target: usize, icache_flush_mode: ICacheFlushMode) {
        Assembler::set_target_address_at(
            (*this).pc_,
            (*this).constant_pool_,
            target,
            std::ptr::null_mut::<WritableJitAllocation>(),
            icache_flush_mode,
        );
    }

    pub unsafe fn HasTargetAddressAddress(this: *const Self) -> bool {
        // TODO(jgruber): Investigate whether WASM_CALL is still appropriate on
        // non-intel platforms now that wasm code is no longer on the heap.

        (Self::ModeMask((*this).rmode_) & RelocInfo_HasTargetAddressAddress_kTargetAddressAddressModeMask) != 0
    }
}

// TODO(jgruber): Investigate whether WASM_CALL is still appropriate on
// non-intel platforms now that wasm code is no longer on the heap.

pub const RelocInfo_HasTargetAddressAddress_kTargetAddressAddressModeMask: i32 = 18650;

/// Specifies whether to perform icache flush operations on RelocInfo updates.
/// If FLUSH_ICACHE_IF_NEEDED, the icache will always be flushed if an
/// instruction was modified. If SKIP_ICACHE_FLUSH the flush will always be
/// skipped (only use this if you will flush the icache manually before it is
/// executed).
pub type ICacheFlushMode = u32;
pub const FLUSH_ICACHE_IF_NEEDED: ICacheFlushMode = 0;
pub const SKIP_ICACHE_FLUSH: ICacheFlushMode = 1;

// -----------------------------------------------------------------------------
// Implementation of RelocInfoWriter and RelocIterator
//
// Relocation information is written backwards in memory, from high addresses
// towards low addresses, byte by byte.  Therefore, in the encodings listed
// below, the first byte listed it at the highest address, and successive
// bytes in the record are at progressively lower addresses.
//
// Encoding
//
// The most common modes are given single-byte encodings.  Also, it is
// easy to identify the type of reloc info and skip unwanted modes in
// an iteration.
//
// The encoding relies on the fact that there are fewer than 14
// different relocation modes using standard non-compact encoding.
//
// The first byte of a relocation record has a tag in its low 2 bits:
// Here are the record schemes, depending on the low tag and optional higher
// tags.
//
// Low tag:
//   00: embedded_object:      [6-bit pc delta] 00
//
//   01: code_target:          [6-bit pc delta] 01
//
//   10: wasm_stub_call:       [6-bit pc delta] 10
//
//   11: long_record           [6 bit reloc mode] 11
//                             followed by pc delta
//                             followed by optional data depending on type.
//
//  If a pc delta exceeds 6 bits, it is split into a remainder that fits into
//  6 bits and a part that does not. The latter is encoded as a long record
//  with PC_JUMP as pseudo reloc info mode. The former is encoded as part of
//  the following record in the usual way. The long pc jump record has variable
//  length:
//               pc-jump:        [PC_JUMP] 11
//                               1 [7 bits data]
//                                  ...
//                               0 [7 bits data]
//               (Bits 6..31 of pc delta, encoded with VLQ.)

pub const kTagBits: i32 = 2;

pub const kTagMask: i32 = (1 << kTagBits) - 1;

pub const kLongTagBits: i32 = 6;

pub const kEmbeddedObjectTag: i32 = 0;

pub const kCodeTargetTag: i32 = 1;

pub const kWasmStubCallTag: i32 = 2;

pub const kDefaultTag: i32 = 3;

pub const kSmallPCDeltaBits: i32 = kBitsPerByte - kTagBits;

pub const kSmallPCDeltaMask: i32 = (1 << kSmallPCDeltaBits) - 1;

// -----------------------------------------------------------------------------
// Relocation information

// Relocation information consists of the address (pc) of the datum
// to which the relocation information applies, the relocation mode
// (rmode), and an optional data field. The relocation mode may be
// "descriptive" and not indicate a need for relocation, but simply
// describe a property of the datum. Such rmodes are useful for GC
// and nice disassembly output.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInfo {
    /// On ARM/ARM64, note that pc_ is the address of the instruction referencing
    /// the constant pool and not the address of the constant pool entry.
    pub pc_: usize,
    pub rmode_: RelocInfo_Mode,
    pub data_: isize,
    pub constant_pool_: usize,
}

pub type RelocInfo_Mode = i8;
impl RelocInfo {
    // Please note the order is important (see IsRealRelocMode, IsGCRelocMode,
    // and IsShareableRelocMode predicates below).

    /// Never recorded value. Most common one, hence value 0.
    pub const NO_INFO: RelocInfo_Mode = 0;
    pub const CODE_TARGET: RelocInfo_Mode = 1;
    /// TODO(ishell): rename to NEAR_CODE_TARGET.
    /// LAST_CODE_TARGET_MODE
    pub const RELATIVE_CODE_TARGET: RelocInfo_Mode = 2;
    pub const COMPRESSED_EMBEDDED_OBJECT: RelocInfo_Mode = 3;
    pub const FULL_EMBEDDED_OBJECT: RelocInfo_Mode = 4;
    /// An integer JSDispatchHandle, referring to an entry in the
    /// JSDispatchTable.
    /// LAST_GCED_ENUM
    pub const JS_DISPATCH_HANDLE: RelocInfo_Mode = 5;
    /// FIRST_SHAREABLE_RELOC_MODE
    pub const WASM_CALL: RelocInfo_Mode = 6;
    pub const WASM_STUB_CALL: RelocInfo_Mode = 7;
    pub const WASM_CODE_POINTER_TABLE_ENTRY: RelocInfo_Mode = 8;
    pub const WASM_CANONICAL_SIG_ID: RelocInfo_Mode = 9;
    pub const WASM_CODE_POINTER: RelocInfo_Mode = 10;
    /// The address of an external C++ function.
    pub const EXTERNAL_REFERENCE: RelocInfo_Mode = 11;
    /// An address inside the same function.
    pub const INTERNAL_REFERENCE: RelocInfo_Mode = 12;
    /// Encoded internal reference, used only on RISCV64, RISCV32, MIPS64
    /// and PPC.
    pub const INTERNAL_REFERENCE_ENCODED: RelocInfo_Mode = 13;
    /// An off-heap instruction stream target. See:
    /// https://docs.google.com/document/d/1XmiXT54FQ0qqroWzRc8nzrpSSo_xoyFRkVgmonONEJk
    /// TODO(ishell): rename to BUILTIN_ENTRY.
    /// FIRST_BUILTIN_ENTRY_MODE
    pub const OFF_HEAP_TARGET: RelocInfo_Mode = 14;
    /// An un-embedded off-heap instruction stream target.
    /// See http://crbug.com/v8/11527 for details.
    /// LAST_BUILTIN_ENTRY_MODE
    pub const NEAR_BUILTIN_ENTRY: RelocInfo_Mode = 15;
    /// Marks constant and veneer pools. Only used on ARM and ARM64.
    /// They use a custom noncompact encoding.
    pub const CONST_POOL: RelocInfo_Mode = 16;
    pub const VENEER_POOL: RelocInfo_Mode = 17;
    pub const DEOPT_SCRIPT_OFFSET: RelocInfo_Mode = 18;
    /// Deoptimization source position.
    pub const DEOPT_INLINING_ID: RelocInfo_Mode = 19;
    /// Deoptimization reason index.
    pub const DEOPT_REASON: RelocInfo_Mode = 20;
    /// Deoptimization inlining id.
    pub const DEOPT_ID: RelocInfo_Mode = 21;
    /// Id of the node that caused deoptimization. This
    /// information is only recorded in debug builds.
    pub const DEOPT_NODE_ID: RelocInfo_Mode = 22;
    /// This is not an actual reloc mode, but used to encode a long pc jump that
    /// cannot be encoded as part of another record.
    pub const PC_JUMP: RelocInfo_Mode = 23;
    /// Pseudo-types
    pub const NUMBER_OF_MODES: RelocInfo_Mode = 24;
    pub const LAST_CODE_TARGET_MODE: RelocInfo_Mode = RelocInfo::RELATIVE_CODE_TARGET;
    pub const FIRST_REAL_RELOC_MODE: RelocInfo_Mode = RelocInfo::CODE_TARGET;
    pub const LAST_REAL_RELOC_MODE: RelocInfo_Mode = RelocInfo::VENEER_POOL;
    pub const FIRST_EMBEDDED_OBJECT_RELOC_MODE: RelocInfo_Mode = RelocInfo::COMPRESSED_EMBEDDED_OBJECT;
    pub const LAST_EMBEDDED_OBJECT_RELOC_MODE: RelocInfo_Mode = RelocInfo::FULL_EMBEDDED_OBJECT;
    pub const LAST_GCED_ENUM: RelocInfo_Mode = RelocInfo::JS_DISPATCH_HANDLE;
    pub const FIRST_BUILTIN_ENTRY_MODE: RelocInfo_Mode = RelocInfo::OFF_HEAP_TARGET;
    pub const LAST_BUILTIN_ENTRY_MODE: RelocInfo_Mode = RelocInfo::NEAR_BUILTIN_ENTRY;
    pub const FIRST_SHAREABLE_RELOC_MODE: RelocInfo_Mode = RelocInfo::WASM_CALL;
    pub const FIRST_DEOPT_MODE: RelocInfo_Mode = RelocInfo::DEOPT_SCRIPT_OFFSET;
    pub const LAST_DEOPT_MODE: RelocInfo_Mode = RelocInfo::DEOPT_NODE_ID;

    #[inline]
    pub unsafe fn new_isize(pc: usize, rmode: RelocInfo_Mode, data: isize, constant_pool: usize) -> Self {
        Self { pc_: pc, rmode_: rmode, data_: data, constant_pool_: constant_pool }
    }

    /// Convenience ctor.
    #[inline]
    pub unsafe fn new(pc: usize, rmode: RelocInfo_Mode) -> Self { Self::new_isize(pc, rmode, 0, kNullAddress) }

    /// Is the relocation mode affected by GC?
    #[inline]
    pub unsafe fn IsGCRelocMode(mode: RelocInfo_Mode) -> bool { mode <= Self::LAST_GCED_ENUM }

    #[inline]
    pub unsafe fn IsShareableRelocMode(mode: RelocInfo_Mode) -> bool {
        mode == Self::NO_INFO || mode >= Self::FIRST_SHAREABLE_RELOC_MODE
    }

    #[inline]
    pub unsafe fn IsCodeTarget(mode: RelocInfo_Mode) -> bool { mode == Self::CODE_TARGET }

    #[inline]
    pub unsafe fn IsCodeTargetMode(mode: RelocInfo_Mode) -> bool { mode <= Self::LAST_CODE_TARGET_MODE }

    #[inline]
    pub unsafe fn IsFullEmbeddedObject(mode: RelocInfo_Mode) -> bool { mode == Self::FULL_EMBEDDED_OBJECT }

    #[inline]
    pub unsafe fn IsCompressedEmbeddedObject(mode: RelocInfo_Mode) -> bool { mode == Self::COMPRESSED_EMBEDDED_OBJECT }

    #[inline]
    pub unsafe fn IsEmbeddedObjectMode(mode: RelocInfo_Mode) -> bool {
        base_IsInRange_T_T_T_20_32219(
            mode,
            Self::FIRST_EMBEDDED_OBJECT_RELOC_MODE,
            Self::LAST_EMBEDDED_OBJECT_RELOC_MODE,
        )
    }

    #[inline]
    pub unsafe fn IsWasmCall(mode: RelocInfo_Mode) -> bool { mode == Self::WASM_CALL }

    #[inline]
    pub unsafe fn IsWasmStubCall(mode: RelocInfo_Mode) -> bool { mode == Self::WASM_STUB_CALL }

    #[inline]
    pub unsafe fn IsWasmCodePointer(mode: RelocInfo_Mode) -> bool { mode == Self::WASM_CODE_POINTER }

    #[inline]
    pub unsafe fn IsWasmCodePointerTableEntry(mode: RelocInfo_Mode) -> bool {
        mode == Self::WASM_CODE_POINTER_TABLE_ENTRY
    }

    #[inline]
    pub unsafe fn IsConstPool(mode: RelocInfo_Mode) -> bool { mode == Self::CONST_POOL }

    #[inline]
    pub unsafe fn IsVeneerPool(mode: RelocInfo_Mode) -> bool { mode == Self::VENEER_POOL }

    #[inline]
    pub unsafe fn IsDeoptPosition(mode: RelocInfo_Mode) -> bool {
        mode == Self::DEOPT_SCRIPT_OFFSET || mode == Self::DEOPT_INLINING_ID
    }

    #[inline]
    pub unsafe fn IsDeoptReason(mode: RelocInfo_Mode) -> bool { mode == Self::DEOPT_REASON }

    #[inline]
    pub unsafe fn IsDeoptId(mode: RelocInfo_Mode) -> bool { mode == Self::DEOPT_ID }

    #[inline]
    pub unsafe fn IsDeoptNodeId(mode: RelocInfo_Mode) -> bool { mode == Self::DEOPT_NODE_ID }

    #[inline]
    pub unsafe fn IsExternalReference(mode: RelocInfo_Mode) -> bool { mode == Self::EXTERNAL_REFERENCE }

    #[inline]
    pub unsafe fn IsInternalReference(mode: RelocInfo_Mode) -> bool { mode == Self::INTERNAL_REFERENCE }

    #[inline]
    pub unsafe fn IsInternalReferenceEncoded(mode: RelocInfo_Mode) -> bool { mode == Self::INTERNAL_REFERENCE_ENCODED }

    #[inline]
    pub unsafe fn IsNearBuiltinEntry(mode: RelocInfo_Mode) -> bool { mode == Self::NEAR_BUILTIN_ENTRY }

    #[inline]
    pub unsafe fn IsBuiltinEntryMode(mode: RelocInfo_Mode) -> bool {
        base_IsInRange_T_T_T_20_32219(mode, Self::FIRST_BUILTIN_ENTRY_MODE, Self::LAST_BUILTIN_ENTRY_MODE)
    }

    #[inline]
    pub unsafe fn IsJSDispatchHandle(mode: RelocInfo_Mode) -> bool { mode == Self::JS_DISPATCH_HANDLE }

    #[inline]
    pub unsafe fn IsNoInfo(mode: RelocInfo_Mode) -> bool { mode == Self::NO_INFO }

    #[inline]
    pub unsafe fn IsOnlyForSerializer(mode: RelocInfo_Mode) -> bool {
        mode == Self::EXTERNAL_REFERENCE || mode == Self::OFF_HEAP_TARGET
    }

    #[inline]
    pub unsafe fn ModeMask(mode: RelocInfo_Mode) -> i32 { 1i32.wrapping_shl(mode as u32) }

    /// Accessors
    #[inline]
    pub unsafe fn pc(this: *const Self) -> usize { (*this).pc_ }

    #[inline]
    pub unsafe fn rmode(this: *const Self) -> RelocInfo_Mode { (*this).rmode_ }

    #[inline]
    pub unsafe fn data(this: *const Self) -> isize { (*this).data_ }

    #[inline]
    pub unsafe fn EmbeddedObjectModeMask() -> i32 {
        Self::ModeMask(Self::FULL_EMBEDDED_OBJECT) | Self::ModeMask(Self::COMPRESSED_EMBEDDED_OBJECT)
    }

    #[inline]
    pub unsafe fn JSDispatchHandleModeMask() -> i32 { Self::ModeMask(Self::JS_DISPATCH_HANDLE) }

    /// In addition to modes covered by the apply mask (which is applied at GC
    /// time, among others), this covers all modes that are relocated by
    /// InstructionStream::CopyFromNoFlush after code generation.
    #[inline]
    pub unsafe fn PostCodegenRelocationMask() -> i32 {
        Self::ModeMask(Self::CODE_TARGET)
            | Self::ModeMask(Self::COMPRESSED_EMBEDDED_OBJECT)
            | Self::ModeMask(Self::FULL_EMBEDDED_OBJECT)
            | Self::ModeMask(Self::NEAR_BUILTIN_ENTRY)
            | Self::ModeMask(Self::WASM_STUB_CALL)
            | Self::ModeMask(Self::RELATIVE_CODE_TARGET)
            | Self::JSDispatchHandleModeMask()
            | *RelocInfo_kApplyMask.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRelocInfo {
    pub base: RelocInfo,
    pub jit_allocation_: *mut WritableJitAllocation,
}

impl WritableRelocInfo {
    #[inline]
    pub unsafe fn new(jit_allocation: *mut WritableJitAllocation, pc: usize, rmode: RelocInfo_Mode) -> Self {
        Self { base: RelocInfo::new(pc, rmode), jit_allocation_: jit_allocation }
    }

    #[inline]
    pub unsafe fn new_isize(
        jit_allocation: *mut WritableJitAllocation,
        pc: usize,
        rmode: RelocInfo_Mode,
        data: isize,
        constant_pool: usize,
    ) -> Self {
        Self { base: RelocInfo::new_isize(pc, rmode, data, constant_pool), jit_allocation_: jit_allocation }
    }
}

/// RelocInfoWriter serializes a stream of relocation info. It writes towards
/// lower addresses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocInfoWriter {
    pub pos_: *mut u8,
    pub last_pc_: *mut u8,
}

impl RelocInfoWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { pos_: std::ptr::null_mut::<u8>(), last_pc_: std::ptr::null_mut::<u8>() } }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> *mut u8 { (*this).pos_ }

    #[inline]
    pub unsafe fn last_pc(this: *const Self) -> *mut u8 { (*this).last_pc_ }

    /// Update the state of the stream after reloc info buffer
    /// and/or code is moved while the stream is active.
    #[inline]
    pub unsafe fn Reposition(this: *mut Self, pos: *mut u8, pc: *mut u8) {
        (*this).pos_ = pos;
        (*this).last_pc_ = pc;
    }
}

/// A RelocIterator iterates over relocation information.
/// Typical use:
///
///   for (RelocIterator it(code); !it.done(); it.next()) {
///     // do something with it.rinfo() here
///   }
///
/// A mask can be specified to skip unwanted modes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocIteratorBase<RelocInfoT> {
    pub pos_: *const u8,
    pub end_: *const u8,
    pub rinfo_: RelocInfoT,
    pub done_: bool,
    pub mode_mask_: i32,
}

pub const kAllModesMask: i32 = -1;

impl<RelocInfoT: Copy> RelocIteratorBase<RelocInfoT> {
    #[inline]
    pub unsafe fn done(this: *const Self) -> bool { (*this).done_ }

    /// The returned pointer is valid until the next call to next().
    #[inline]
    pub unsafe fn rinfo(this: *mut Self) -> *mut RelocInfoT { &raw mut (*this).rinfo_ }

    #[inline]
    pub unsafe fn GetMode(this: *const Self) -> RelocInfo_Mode {
        ((*(*this).pos_ as i32).wrapping_shr(kTagBits as u32) & ((1 << kLongTagBits) - 1)) as RelocInfo_Mode
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self, bytes: i32) {
        (*this).pos_ = (*this).pos_.offset((bytes as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn AdvanceGetTag(this: *mut Self) -> i32 {
        (*this).pos_ = (*this).pos_.sub(1);
        *(*this).pos_ as i32 & kTagMask
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelocIterator {
    pub base: RelocIteratorBase<RelocInfo>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WritableRelocIterator {
    pub base: RelocIteratorBase<WritableRelocInfo>,
}
