// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-code-generator.cc, src/torque/torque-code-generator.h

use crate::lib::map::{MapStringBasicStringDefinitionLocation, __map_iterator, eq};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_str_move, basic_string};
use crate::lib::tree::{TreeIteratorStringBasicStringDefinitionLocation, __tree_node};
use crate::lib::utility::PairDefinitionLocationConst;
use crate::opaque::ValueTypeStringBasicStringDefinitionLocation;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::utility::{make_pair_string, make_pair_string_basic_string};
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, DeleteRangeInstruction, GotoExternalInstruction, GotoInstruction,
    Instruction, InstructionKind, LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction,
    NamespaceConstantInstruction, PeekInstruction, PokeInstruction, PrintErrorInstruction,
    PrintMakeLazyNodeInstruction, PrintNamespaceConstantInstruction, PushBuiltinPointerInstruction,
    PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction, StoreReferenceInstruction,
    UnsafeCastInstruction,
};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::utils::Stack;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGenerator {
    pub vptr: *const rt::Table,
    pub cfg: *const ControlFlowGraph,
    pub out: *mut basic_ostream,
    pub out_decls: *mut basic_ostream,
    pub fresh_id: usize,
    pub previous_position: SourcePosition,
    pub location_map: MapStringBasicStringDefinitionLocation,
}

impl TorqueCodeGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = &raw const TORQUE_CODE_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        MapStringBasicStringDefinitionLocation::destroy_2(&raw mut (*this).location_map);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut basic_ostream) {
        (*this).vptr = &raw const TORQUE_CODE_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).cfg = cfg;
        (*this).out = out;
        (*this).out_decls = out;
        (*this).fresh_id = 0;
        (*this).previous_position = SourcePosition::invalid();
        MapStringBasicStringDefinitionLocation::construct(&raw mut (*this).location_map);
    }

    #[inline]
    pub unsafe fn definition_to_variable(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        location: *const DefinitionLocation,
    ) {
        if DefinitionLocation::is_phi(location) {
            rt::local!(stream, basic_stringstream);
            basic_stringstream::construct(stream);
            let _stream = rt::guard(stream);
            basic_ostream::shl_usize(
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"phi_bb".as_ptr(),
                        ),
                        Block::id(DefinitionLocation::get_phi_block(location)),
                    ),
                    c"_".as_ptr(),
                ),
                DefinitionLocation::get_phi_index(location),
            );
            basic_stringstream::str(ret, stream);
        } else if DefinitionLocation::is_parameter(location) {
            let mut it: __map_iterator<TreeIteratorStringBasicStringDefinitionLocation> =
                MapStringBasicStringDefinitionLocation::find(&raw mut (*this).location_map, location);
            <basic_string<i8>>::construct_copy(
                ret,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringDefinitionLocation>::arrow(&raw const it))
                    .second,
            );
            return;
        } else {
            let mut it: __map_iterator<TreeIteratorStringBasicStringDefinitionLocation> =
                MapStringBasicStringDefinitionLocation::find(&raw mut (*this).location_map, location);
            if eq::<
                DefinitionLocation,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringDefinitionLocation, PairDefinitionLocationConst>,
            >(it, MapStringBasicStringDefinitionLocation::end(&raw mut (*this).location_map))
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, PairDefinitionLocationConst);
                    it = MapStringBasicStringDefinitionLocation::insert_definition_location(
                        &raw mut (*this).location_map,
                        {
                            make_pair_string_basic_string(t_2.p(), location, {
                                Self::fresh_node_name(t.p(), this);
                                t.live()
                            });
                            t_2.live()
                        },
                    )
                    .first;
                }
            }
            <basic_string<i8>>::construct_copy(
                ret,
                &raw const (*__map_iterator::<TreeIteratorStringBasicStringDefinitionLocation>::arrow(&raw const it))
                    .second,
            );
            return;
        }
    }

    #[inline]
    pub unsafe fn set_definition_variable(
        this: *mut Self,
        definition: *const DefinitionLocation,
        str_: *const basic_string<i8>,
    ) {
        {
            rt::temp!(t, PairDefinitionLocationConst);
            MapStringBasicStringDefinitionLocation::insert_definition_location(&raw mut (*this).location_map, {
                make_pair_string(t.p(), definition, str_);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn out(this: *mut Self) -> *mut basic_ostream { (*this).out }

    #[inline]
    pub unsafe fn decls(this: *mut Self) -> *mut basic_ostream { (*this).out_decls }

    #[inline]
    pub unsafe fn fresh_node_name(ret: *mut basic_string<i8>, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, c"tmp".as_ptr(), {
                to_string_usize(t.p(), {
                    let v = (*this).fresh_id;
                    (*this).fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fresh_catch_name(ret: *mut basic_string<i8>, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, c"catch".as_ptr(), {
                to_string_usize(t.p(), {
                    let v = (*this).fresh_id;
                    (*this).fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fresh_label_name(ret: *mut basic_string<i8>, this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, c"label".as_ptr(), {
                to_string_usize(t.p(), {
                    let v = (*this).fresh_id;
                    (*this).fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn block_name(ret: *mut basic_string<i8>, this: *mut Self, block: *const Block) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, c"block".as_ptr(), {
                to_string_usize(t.p(), Block::id(block));
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn emit_ir_annotation<T: Copy>(
        this: *mut Self,
        instruction: *const T,
        stack: *mut Stack<basic_string<i8>>,
    ) where
        *mut basic_ostream: PrintNamespaceConstantInstruction<T>,
    {
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    <*mut basic_ostream as PrintNamespaceConstantInstruction<T>>::print_namespace_constant_instruction(
                        print_str(Self::out(this), c"    // ".as_ptr()),
                        instruction,
                    ),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack::<basic_string<i8>>::size(stack),
            ),
            c"\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn emit_ir_annotation_2<T: Copy>(
        this: *mut Self,
        instruction: *const T,
        stack: *mut Stack<basic_string<i8>>,
    ) where
        *mut basic_ostream: PrintMakeLazyNodeInstruction<T>,
    {
        print_str(
            basic_ostream::shl_usize(
                print_str(
                    rt::ok!(<*mut basic_ostream as PrintMakeLazyNodeInstruction<T>>::print_make_lazy_node_instruction(
                        print_str(Self::out(this), c"    // ".as_ptr()),
                        instruction
                    )),
                    c", starting stack size: ".as_ptr(),
                ),
                Stack::<basic_string<i8>>::size(stack),
            ),
            c"\n".as_ptr(),
        );
    }
}

pub static TORQUE_CODE_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque19TorqueCodeGeneratorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut TorqueCodeGenerator, SourcePosition, bool),
    pub emit_instruction:
        unsafe fn(*mut TorqueCodeGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_2:
        unsafe fn(*mut TorqueCodeGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_3:
        unsafe fn(*mut TorqueCodeGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_4:
        unsafe fn(*mut TorqueCodeGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_5:
        unsafe fn(*mut TorqueCodeGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_6:
        unsafe fn(*mut TorqueCodeGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_7:
        unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_8:
        unsafe fn(*mut TorqueCodeGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_9:
        unsafe fn(*mut TorqueCodeGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_10:
        unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_11:
        unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_12:
        unsafe fn(*mut TorqueCodeGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_13:
        unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_14:
        unsafe fn(*mut TorqueCodeGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_15:
        unsafe fn(*mut TorqueCodeGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_16: unsafe fn(*mut TorqueCodeGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_17:
        unsafe fn(*mut TorqueCodeGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_18:
        unsafe fn(*mut TorqueCodeGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_19:
        unsafe fn(*mut TorqueCodeGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_20:
        unsafe fn(*mut TorqueCodeGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_21: unsafe fn(*mut TorqueCodeGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_22:
        unsafe fn(*mut TorqueCodeGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
}

impl rt::Destroy for TorqueCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCodeGenerator) { TorqueCodeGenerator::destroy(this) }
}

pub static TORQUE_CODE_GENERATOR_VTABLE: rt::Const<(rt::VTable<TorqueCodeGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TORQUE_CODE_GENERATOR_TYPE_INFO.p(),
        slots: TorqueCodeGeneratorVtable {
            emit_source_position: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_2: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_3: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_4: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_5: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_6: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_7: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_8: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_9: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_10: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_11: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_12: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_13: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_14: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_15: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_16: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_17: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_18: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_19: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_20: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_21: |p0, p1, p2| rt::pure_virtual(),
            emit_instruction_22: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl TorqueCodeGenerator {
    pub unsafe fn is_empty_instruction(instruction: *const Instruction) -> bool {
        match Instruction::kind(instruction) {
            InstructionKind::PeekInstruction
            | InstructionKind::PokeInstruction
            | InstructionKind::DeleteRangeInstruction
            | InstructionKind::PushUninitializedInstruction
            | InstructionKind::PushBuiltinPointerInstruction
            | InstructionKind::UnsafeCastInstruction => true,
            _ => false,
        }
    }

    pub unsafe fn emit_instruction(
        this: *mut Self,
        instruction: *const Instruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        if GlobalContext::torque_dwarf() && !Self::is_empty_instruction(instruction) {
            ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_source_position)(
                this,
                (*Instruction::arrow(instruction)).pos,
                false,
            );
        }
        match Instruction::kind(instruction) {
            InstructionKind::PeekInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<PeekInstruction>(
                        this,
                        Instruction::cast::<PeekInstruction>(instruction),
                        stack
                    ));
                }
                Self::emit_instruction_peek_instruction(this, Instruction::cast::<PeekInstruction>(instruction), stack);
            }
            InstructionKind::PokeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<PokeInstruction>(
                        this,
                        Instruction::cast::<PokeInstruction>(instruction),
                        stack
                    ));
                }
                Self::emit_instruction_poke_instruction(this, Instruction::cast::<PokeInstruction>(instruction), stack);
            }
            InstructionKind::DeleteRangeInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<DeleteRangeInstruction>(
                        this,
                        Instruction::cast::<DeleteRangeInstruction>(instruction),
                        stack,
                    );
                }
                Self::emit_instruction_delete_range_instruction(
                    this,
                    Instruction::cast::<DeleteRangeInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::PushUninitializedInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<PushUninitializedInstruction>(
                        this,
                        Instruction::cast::<PushUninitializedInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction)(
                    this,
                    Instruction::cast::<PushUninitializedInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::PushBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<PushBuiltinPointerInstruction>(
                        this,
                        Instruction::cast::<PushBuiltinPointerInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_2)(
                    this,
                    Instruction::cast::<PushBuiltinPointerInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::LoadReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<LoadReferenceInstruction>(
                        this,
                        Instruction::cast::<LoadReferenceInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_3)(
                    this,
                    Instruction::cast::<LoadReferenceInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::StoreReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<StoreReferenceInstruction>(
                        this,
                        Instruction::cast::<StoreReferenceInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_4)(
                    this,
                    Instruction::cast::<StoreReferenceInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::LoadBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<LoadBitFieldInstruction>(
                        this,
                        Instruction::cast::<LoadBitFieldInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_5)(
                    this,
                    Instruction::cast::<LoadBitFieldInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::StoreBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<StoreBitFieldInstruction>(
                        this,
                        Instruction::cast::<StoreBitFieldInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_6)(
                    this,
                    Instruction::cast::<StoreBitFieldInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallCsaMacroInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<CallCsaMacroInstruction>(
                        this,
                        Instruction::cast::<CallCsaMacroInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_7)(
                    this,
                    Instruction::cast::<CallCsaMacroInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallIntrinsicInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<CallIntrinsicInstruction>(
                        this,
                        Instruction::cast::<CallIntrinsicInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_8)(
                    this,
                    Instruction::cast::<CallIntrinsicInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::NamespaceConstantInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<NamespaceConstantInstruction>(
                        this,
                        Instruction::cast::<NamespaceConstantInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_9)(
                    this,
                    Instruction::cast::<NamespaceConstantInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallCsaMacroAndBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<CallCsaMacroAndBranchInstruction>(
                        this,
                        Instruction::cast::<CallCsaMacroAndBranchInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_10)(
                    this,
                    Instruction::cast::<CallCsaMacroAndBranchInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallBuiltinInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<CallBuiltinInstruction>(
                        this,
                        Instruction::cast::<CallBuiltinInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_11)(
                    this,
                    Instruction::cast::<CallBuiltinInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallRuntimeInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<CallRuntimeInstruction>(
                        this,
                        Instruction::cast::<CallRuntimeInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_12)(
                    this,
                    Instruction::cast::<CallRuntimeInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::CallBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<CallBuiltinPointerInstruction>(
                        this,
                        Instruction::cast::<CallBuiltinPointerInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_13)(
                    this,
                    Instruction::cast::<CallBuiltinPointerInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::BranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<BranchInstruction>(
                        this,
                        Instruction::cast::<BranchInstruction>(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_14)(
                    this,
                    Instruction::cast::<BranchInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::ConstexprBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<ConstexprBranchInstruction>(
                        this,
                        Instruction::cast::<ConstexprBranchInstruction>(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_15)(
                    this,
                    Instruction::cast::<ConstexprBranchInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::GotoInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<GotoInstruction>(
                        this,
                        Instruction::cast::<GotoInstruction>(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_16)(
                    this,
                    Instruction::cast::<GotoInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::GotoExternalInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<GotoExternalInstruction>(
                        this,
                        Instruction::cast::<GotoExternalInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_17)(
                    this,
                    Instruction::cast::<GotoExternalInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::MakeLazyNodeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<MakeLazyNodeInstruction>(
                        this,
                        Instruction::cast::<MakeLazyNodeInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_18)(
                    this,
                    Instruction::cast::<MakeLazyNodeInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::ReturnInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<ReturnInstruction>(
                        this,
                        Instruction::cast::<ReturnInstruction>(instruction),
                        stack,
                    );
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_19)(
                    this,
                    Instruction::cast::<ReturnInstruction>(instruction),
                    stack
                ));
            }
            InstructionKind::PrintErrorInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<PrintErrorInstruction>(
                        this,
                        Instruction::cast::<PrintErrorInstruction>(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_20)(
                    this,
                    Instruction::cast::<PrintErrorInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::AbortInstruction => {
                if GlobalContext::annotate_ir() {
                    Self::emit_ir_annotation::<AbortInstruction>(
                        this,
                        Instruction::cast::<AbortInstruction>(instruction),
                        stack,
                    );
                }
                ((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_21)(
                    this,
                    Instruction::cast::<AbortInstruction>(instruction),
                    stack,
                );
            }
            InstructionKind::UnsafeCastInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(Self::emit_ir_annotation_2::<UnsafeCastInstruction>(
                        this,
                        Instruction::cast::<UnsafeCastInstruction>(instruction),
                        stack
                    ));
                }
                rt::ok!(((**(this as *const *const TorqueCodeGeneratorVtable)).emit_instruction_22)(
                    this,
                    Instruction::cast::<UnsafeCastInstruction>(instruction),
                    stack
                ));
            }
        }
    }

    pub unsafe fn emit_instruction_peek_instruction(
        this: *mut Self,
        instruction: *const PeekInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), Stack::<basic_string<i8>>::peek(stack, (*instruction).slot));
                t.live()
            });
        }
    }

    pub unsafe fn emit_instruction_poke_instruction(
        this: *mut Self,
        instruction: *const PokeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::poke_string(stack, (*instruction).slot, {
                <basic_string<i8>>::construct_copy(t.p(), Stack::<basic_string<i8>>::top(stack));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::pop_string(t.p(), stack);
            t.live();
        }
    }

    pub unsafe fn emit_instruction_delete_range_instruction(
        this: *mut Self,
        instruction: *const DeleteRangeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        Stack::<basic_string<i8>>::delete_range_string(stack, (*instruction).range);
    }
}
