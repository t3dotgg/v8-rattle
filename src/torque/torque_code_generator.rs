// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-code-generator.cc, src/torque/torque-code-generator.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__utility::pair::{
    make_pair_7d56, make_pair_DefinitionLocation_ref_string, pair_DefinitionLocation_string,
};
use crate::src::torque::copies::lib::map::{
    __map_iterator_3929, map_DefinitionLocation_string, op_eq___map_iterator_3929_ref,
};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, DeleteRangeInstruction, GotoExternalInstruction, GotoInstruction,
    Instruction, LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction,
    NamespaceConstantInstruction, PeekInstruction, PokeInstruction, PrintErrorInstruction,
    PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction,
    StoreReferenceInstruction, UnsafeCastInstruction, instruction_kind, op_shl, op_shl_AbortInstruction_ref,
    op_shl_BranchInstruction_ref, op_shl_CallBuiltinInstruction_ref, op_shl_CallBuiltinPointerInstruction_ref,
    op_shl_CallCsaMacroAndBranchInstruction_ref, op_shl_CallCsaMacroInstruction_ref,
    op_shl_CallIntrinsicInstruction_ref, op_shl_CallRuntimeInstruction_ref, op_shl_ConstexprBranchInstruction_ref,
    op_shl_DeleteRangeInstruction_ref, op_shl_GotoExternalInstruction_ref, op_shl_LoadBitFieldInstruction_ref,
    op_shl_LoadReferenceInstruction_ref, op_shl_MakeLazyNodeInstruction_ref, op_shl_NamespaceConstantInstruction_ref,
    op_shl_PeekInstruction_ref, op_shl_PokeInstruction_ref, op_shl_PrintErrorInstruction_ref,
    op_shl_PushBuiltinPointerInstruction_ref, op_shl_PushUninitializedInstruction_ref, op_shl_ReturnInstruction_ref,
    op_shl_StoreBitFieldInstruction_ref, op_shl_StoreReferenceInstruction_ref, op_shl_UnsafeCastInstruction_ref,
};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::utils::Stack_string;
use crate::third_party::libc__::src::src::string::to_string_usize;

impl TorqueCodeGenerator {
    pub unsafe fn IsEmptyInstruction(instruction: *const Instruction) -> bool {
        match Instruction::kind(instruction) {
            instruction_kind::kPeekInstruction
            | instruction_kind::kPokeInstruction
            | instruction_kind::kDeleteRangeInstruction
            | instruction_kind::kPushUninitializedInstruction
            | instruction_kind::kPushBuiltinPointerInstruction
            | instruction_kind::kUnsafeCastInstruction => true,
            _ => false,
        }
    }

    pub unsafe fn EmitInstruction(this: *mut Self, instruction: *const Instruction, stack: *mut Stack_string) {
        if GlobalContext::torque_dwarf() && !Self::IsEmptyInstruction(instruction) {
            ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitSourcePosition)(
                this,
                (*Instruction::op_arrow(instruction)).pos,
                false,
            );
        }
        match Instruction::kind(instruction) {
            instruction_kind::kPeekInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_PeekInstruction(
                        this,
                        Instruction::Cast_PeekInstruction(instruction),
                        stack
                    ));
                }
                Self::EmitInstruction_PeekInstruction_ref(this, Instruction::Cast_PeekInstruction(instruction), stack);
            }
            instruction_kind::kPokeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_PokeInstruction(
                        this,
                        Instruction::Cast_PokeInstruction(instruction),
                        stack
                    ));
                }
                Self::EmitInstruction_PokeInstruction_ref(this, Instruction::Cast_PokeInstruction(instruction), stack);
            }
            instruction_kind::kDeleteRangeInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_DeleteRangeInstruction(
                        this,
                        Instruction::Cast_DeleteRangeInstruction(instruction),
                        stack,
                    );
                }
                Self::EmitInstruction_DeleteRangeInstruction_ref(
                    this,
                    Instruction::Cast_DeleteRangeInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kPushUninitializedInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_PushUninitializedInstruction(
                        this,
                        Instruction::Cast_PushUninitializedInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction)(
                    this,
                    Instruction::Cast_PushUninitializedInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kPushBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_PushBuiltinPointerInstruction(
                        this,
                        Instruction::Cast_PushBuiltinPointerInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_2)(
                    this,
                    Instruction::Cast_PushBuiltinPointerInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kLoadReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_LoadReferenceInstruction(
                        this,
                        Instruction::Cast_LoadReferenceInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_3)(
                    this,
                    Instruction::Cast_LoadReferenceInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kStoreReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_StoreReferenceInstruction(
                        this,
                        Instruction::Cast_StoreReferenceInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_4)(
                    this,
                    Instruction::Cast_StoreReferenceInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kLoadBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_LoadBitFieldInstruction(
                        this,
                        Instruction::Cast_LoadBitFieldInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_5)(
                    this,
                    Instruction::Cast_LoadBitFieldInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kStoreBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_StoreBitFieldInstruction(
                        this,
                        Instruction::Cast_StoreBitFieldInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_6)(
                    this,
                    Instruction::Cast_StoreBitFieldInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallCsaMacroInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_CallCsaMacroInstruction(
                        this,
                        Instruction::Cast_CallCsaMacroInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_7)(
                    this,
                    Instruction::Cast_CallCsaMacroInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallIntrinsicInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_CallIntrinsicInstruction(
                        this,
                        Instruction::Cast_CallIntrinsicInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_8)(
                    this,
                    Instruction::Cast_CallIntrinsicInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kNamespaceConstantInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_NamespaceConstantInstruction(
                        this,
                        Instruction::Cast_NamespaceConstantInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_9)(
                    this,
                    Instruction::Cast_NamespaceConstantInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallCsaMacroAndBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_CallCsaMacroAndBranchInstruction(
                        this,
                        Instruction::Cast_CallCsaMacroAndBranchInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_10)(
                    this,
                    Instruction::Cast_CallCsaMacroAndBranchInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallBuiltinInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_CallBuiltinInstruction(
                        this,
                        Instruction::Cast_CallBuiltinInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_11)(
                    this,
                    Instruction::Cast_CallBuiltinInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallRuntimeInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_CallRuntimeInstruction(
                        this,
                        Instruction::Cast_CallRuntimeInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_12)(
                    this,
                    Instruction::Cast_CallRuntimeInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kCallBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_CallBuiltinPointerInstruction(
                        this,
                        Instruction::Cast_CallBuiltinPointerInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_13)(
                    this,
                    Instruction::Cast_CallBuiltinPointerInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_BranchInstruction(
                        this,
                        Instruction::Cast_BranchInstruction(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_14)(
                    this,
                    Instruction::Cast_BranchInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kConstexprBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_ConstexprBranchInstruction(
                        this,
                        Instruction::Cast_ConstexprBranchInstruction(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_15)(
                    this,
                    Instruction::Cast_ConstexprBranchInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kGotoInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_GotoInstruction(this, Instruction::Cast_GotoInstruction(instruction), stack);
                }
                ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_16)(
                    this,
                    Instruction::Cast_GotoInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kGotoExternalInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_GotoExternalInstruction(
                        this,
                        Instruction::Cast_GotoExternalInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_17)(
                    this,
                    Instruction::Cast_GotoExternalInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kMakeLazyNodeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_MakeLazyNodeInstruction(
                        this,
                        Instruction::Cast_MakeLazyNodeInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_18)(
                    this,
                    Instruction::Cast_MakeLazyNodeInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kReturnInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_ReturnInstruction(
                        this,
                        Instruction::Cast_ReturnInstruction(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_19)(
                    this,
                    Instruction::Cast_ReturnInstruction(instruction),
                    stack
                ));
            }
            instruction_kind::kPrintErrorInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_PrintErrorInstruction(
                        this,
                        Instruction::Cast_PrintErrorInstruction(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_20)(
                    this,
                    Instruction::Cast_PrintErrorInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kAbortInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::EmitIRAnnotation_AbortInstruction(
                        this,
                        Instruction::Cast_AbortInstruction(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_21)(
                    this,
                    Instruction::Cast_AbortInstruction(instruction),
                    stack,
                );
            }
            instruction_kind::kUnsafeCastInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::EmitIRAnnotation_UnsafeCastInstruction(
                        this,
                        Instruction::Cast_UnsafeCastInstruction(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGenerator_vtable)).EmitInstruction_22)(
                    this,
                    Instruction::Cast_UnsafeCastInstruction(instruction),
                    stack
                ));
            }
            _ => {}
        }
    }

    pub unsafe fn EmitInstruction_PeekInstruction_ref(
        this: *mut Self,
        instruction: *const PeekInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), Stack_string::Peek(stack, (*instruction).slot));
                t_1.live()
            });
        }
    }

    pub unsafe fn EmitInstruction_PokeInstruction_ref(
        this: *mut Self,
        instruction: *const PokeInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            Stack_string::Poke(stack, (*instruction).slot, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), Stack_string::Top(stack));
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, string);
            Stack_string::Pop(t_2.p(), stack);
            t_2.live()
        };
    }

    pub unsafe fn EmitInstruction_DeleteRangeInstruction_ref(
        this: *mut Self,
        instruction: *const DeleteRangeInstruction,
        stack: *mut Stack_string,
    ) {
        Stack_string::DeleteRange(stack, (*instruction).range);
    }
}

pub static TorqueCodeGenerator_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque19TorqueCodeGeneratorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGenerator_vtable {
    pub EmitSourcePosition: unsafe fn(*mut TorqueCodeGenerator, SourcePosition, bool),
    pub EmitInstruction: unsafe fn(*mut TorqueCodeGenerator, *const PushUninitializedInstruction, *mut Stack_string),
    pub EmitInstruction_2: unsafe fn(*mut TorqueCodeGenerator, *const PushBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_3: unsafe fn(*mut TorqueCodeGenerator, *const LoadReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_4: unsafe fn(*mut TorqueCodeGenerator, *const StoreReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_5: unsafe fn(*mut TorqueCodeGenerator, *const LoadBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_6: unsafe fn(*mut TorqueCodeGenerator, *const StoreBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_7: unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroInstruction, *mut Stack_string),
    pub EmitInstruction_8: unsafe fn(*mut TorqueCodeGenerator, *const CallIntrinsicInstruction, *mut Stack_string),
    pub EmitInstruction_9: unsafe fn(*mut TorqueCodeGenerator, *const NamespaceConstantInstruction, *mut Stack_string),
    pub EmitInstruction_10:
        unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack_string),
    pub EmitInstruction_11: unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinInstruction, *mut Stack_string),
    pub EmitInstruction_12: unsafe fn(*mut TorqueCodeGenerator, *const CallRuntimeInstruction, *mut Stack_string),
    pub EmitInstruction_13:
        unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_14: unsafe fn(*mut TorqueCodeGenerator, *const BranchInstruction, *mut Stack_string),
    pub EmitInstruction_15: unsafe fn(*mut TorqueCodeGenerator, *const ConstexprBranchInstruction, *mut Stack_string),
    pub EmitInstruction_16: unsafe fn(*mut TorqueCodeGenerator, *const GotoInstruction, *mut Stack_string),
    pub EmitInstruction_17: unsafe fn(*mut TorqueCodeGenerator, *const GotoExternalInstruction, *mut Stack_string),
    pub EmitInstruction_18: unsafe fn(*mut TorqueCodeGenerator, *const MakeLazyNodeInstruction, *mut Stack_string),
    pub EmitInstruction_19: unsafe fn(*mut TorqueCodeGenerator, *const ReturnInstruction, *mut Stack_string),
    pub EmitInstruction_20: unsafe fn(*mut TorqueCodeGenerator, *const PrintErrorInstruction, *mut Stack_string),
    pub EmitInstruction_21: unsafe fn(*mut TorqueCodeGenerator, *const AbortInstruction, *mut Stack_string),
    pub EmitInstruction_22: unsafe fn(*mut TorqueCodeGenerator, *const UnsafeCastInstruction, *mut Stack_string),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGenerator {
    pub vptr: *const rt::Table,
    pub cfg_: *const ControlFlowGraph,
    pub out_: *mut ostream,
    pub out_decls_: *mut ostream,
    pub fresh_id_: usize,
    pub previous_position_: SourcePosition,
    pub location_map_: map_DefinitionLocation_string,
}

impl rt::Destroy for TorqueCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCodeGenerator) { TorqueCodeGenerator::dtor(this) }
}

pub static TorqueCodeGenerator_VTABLE: rt::Const<(rt::VTable<TorqueCodeGenerator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TorqueCodeGenerator_TYPE_INFO.p(),
        slots: TorqueCodeGenerator_vtable {
            EmitSourcePosition: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_2: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_3: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_4: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_5: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_6: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_7: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_8: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_9: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_10: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_11: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_12: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_13: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_14: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_15: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_16: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_17: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_18: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_19: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_20: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_21: |p0, p1, p2| rt::pure_virtual(),
            EmitInstruction_22: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl TorqueCodeGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const TorqueCodeGenerator_VTABLE.0.0.slots as *const rt::Table;
        map_DefinitionLocation_string::dtor(&raw mut (*this).location_map_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut ostream) {
        (*this).vptr = &raw const TorqueCodeGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).cfg_ = cfg;
        (*this).out_ = out;
        (*this).out_decls_ = out;
        (*this).fresh_id_ = 0;
        (*this).previous_position_ = SourcePosition::Invalid();
        map_DefinitionLocation_string::ctor(&raw mut (*this).location_map_);
    }

    #[inline]
    pub unsafe fn DefinitionToVariable(ret: *mut string, this: *mut Self, location: *const DefinitionLocation) {
        if DefinitionLocation::IsPhi(location) {
            rt::local!(stream, stringstream);
            stringstream::ctor(stream);
            let _stream = rt::guard(stream);
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(
                        op_shl_char_traits_i8_i8_ptr((stream as *mut u8).add(16) as *mut ostream, c"phi_bb".as_ptr()),
                        Block::id(DefinitionLocation::GetPhiBlock(location)),
                    ),
                    c"_".as_ptr(),
                ),
                DefinitionLocation::GetPhiIndex(location),
            );
            stringstream::str__const(ret, stream);
        } else if DefinitionLocation::IsParameter(location) {
            let mut it = map_DefinitionLocation_string::find(&raw mut (*this).location_map_, location);
            string::__Cr_ctor_string_ref_366d5(ret, &raw const (*__map_iterator_3929::op_arrow(&raw const it)).second);
            return;
        } else {
            let mut it = map_DefinitionLocation_string::find(&raw mut (*this).location_map_, location);
            if op_eq___map_iterator_3929_ref(it, map_DefinitionLocation_string::end(&raw mut (*this).location_map_)) {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, pair_DefinitionLocation_string);
                    it = map_DefinitionLocation_string::insert_pair_DefinitionLocation_string_0(
                        &raw mut (*this).location_map_,
                        {
                            make_pair_DefinitionLocation_ref_string(t_1.p(), location, {
                                Self::FreshNodeName(t_2.p(), this);
                                t_2.live()
                            });
                            t_1.live()
                        },
                    )
                    .first;
                }
            }
            string::__Cr_ctor_string_ref_366d5(ret, &raw const (*__map_iterator_3929::op_arrow(&raw const it)).second);
            return;
        }
    }

    #[inline]
    pub unsafe fn SetDefinitionVariable(this: *mut Self, definition: *const DefinitionLocation, str_: *const string) {
        {
            rt::temp!(t_1, pair_DefinitionLocation_string);
            map_DefinitionLocation_string::insert_pair_DefinitionLocation_string_0(&raw mut (*this).location_map_, {
                make_pair_7d56(t_1.p(), definition, str_);
                t_1.live()
            })
        };
    }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> *mut ostream { (*this).out_ }

    #[inline]
    pub unsafe fn decls(this: *mut Self) -> *mut ostream { (*this).out_decls_ }

    #[inline]
    pub unsafe fn FreshNodeName(ret: *mut string, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"tmp".as_ptr(), {
                to_string_usize(t_1.p(), {
                    let v_2 = (*this).fresh_id_;
                    (*this).fresh_id_ = v_2.wrapping_add(1);
                    v_2
                });
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn FreshCatchName(ret: *mut string, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"catch".as_ptr(), {
                to_string_usize(t_1.p(), {
                    let v_2 = (*this).fresh_id_;
                    (*this).fresh_id_ = v_2.wrapping_add(1);
                    v_2
                });
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn FreshLabelName(ret: *mut string, this: *mut Self) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"label".as_ptr(), {
                to_string_usize(t_1.p(), {
                    let v_2 = (*this).fresh_id_;
                    (*this).fresh_id_ = v_2.wrapping_add(1);
                    v_2
                });
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn BlockName(ret: *mut string, this: *mut Self, block: *const Block) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"block".as_ptr(), {
                to_string_usize(t_1.p(), Block::id(block));
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_AbortInstruction(
        this: *mut Self,
        instruction: *const AbortInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_AbortInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_BranchInstruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_BranchInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallBuiltinInstruction(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_CallBuiltinInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallBuiltinPointerInstruction(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_CallBuiltinPointerInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallCsaMacroAndBranchInstruction(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_CallCsaMacroAndBranchInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallCsaMacroInstruction(
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_CallCsaMacroInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallIntrinsicInstruction(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_CallIntrinsicInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_CallRuntimeInstruction(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_CallRuntimeInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_ConstexprBranchInstruction(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_ConstexprBranchInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_DeleteRangeInstruction(
        this: *mut Self,
        instruction: *const DeleteRangeInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_DeleteRangeInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_GotoExternalInstruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_GotoExternalInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_GotoInstruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl(op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()), instruction),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_LoadBitFieldInstruction(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_LoadBitFieldInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_LoadReferenceInstruction(
        this: *mut Self,
        instruction: *const LoadReferenceInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_LoadReferenceInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_MakeLazyNodeInstruction(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_MakeLazyNodeInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_NamespaceConstantInstruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_NamespaceConstantInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_PeekInstruction(
        this: *mut Self,
        instruction: *const PeekInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_PeekInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_PokeInstruction(
        this: *mut Self,
        instruction: *const PokeInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_PokeInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_PrintErrorInstruction(
        this: *mut Self,
        instruction: *const PrintErrorInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_PrintErrorInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_PushBuiltinPointerInstruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_PushBuiltinPointerInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_PushUninitializedInstruction(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_PushUninitializedInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_ReturnInstruction(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_ReturnInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_StoreBitFieldInstruction(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_StoreBitFieldInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_StoreReferenceInstruction(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_StoreReferenceInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn EmitIRAnnotation_UnsafeCastInstruction(
        this: *mut Self,
        instruction: *const UnsafeCastInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(
                    rt::ok!(op_shl_UnsafeCastInstruction_ref(
                        op_shl_char_traits_i8_i8_ptr(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack_string::Size(stack),
            ),
            c"\n".as_ptr(),
        );
    }
}
