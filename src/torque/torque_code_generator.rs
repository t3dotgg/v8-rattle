// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-code-generator.cc, src/torque/torque-code-generator.h

use crate::lib::map::{MapIteratorStringBasicStringDefinitionLocation, MapStringBasicStringDefinitionLocation, eq};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, string};
use crate::lib::utility::{make_pair_2, pair};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::utility::make_pair;
use crate::src::torque::global_context::GlobalContext;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, DeleteRangeInstruction, GotoExternalInstruction, GotoInstruction,
    Instruction, InstructionKind, LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction,
    NamespaceConstantInstruction, PeekInstruction, PokeInstruction, PrintErrorInstruction,
    PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction,
    StoreReferenceInstruction, UnsafeCastInstruction,
};
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::utils::Stack;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGenerator {
    pub vptr: Ptr<rt::Table>,
    pub cfg: Ptr<ControlFlowGraph>,
    pub out: Ptr<ostream>,
    pub out_decls: Ptr<ostream>,
    pub fresh_id: usize,
    pub previous_position: SourcePosition,
    pub location_map: MapStringBasicStringDefinitionLocation,
}

impl TorqueCodeGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CODE_GENERATOR_VTABLE));
        self.location_map.destroy_2();
    }

    #[inline]
    pub unsafe fn construct(&self, cfg: Ptr<ControlFlowGraph>, out: Ptr<ostream>) {
        self.m().vptr = Ptr::new(rt::table!(TORQUE_CODE_GENERATOR_VTABLE));
        self.m().cfg = cfg;
        self.m().out = out;
        self.m().out_decls = out;
        self.m().fresh_id = 0;
        self.m().previous_position = SourcePosition::invalid();
        self.location_map.construct();
    }

    #[inline]
    pub unsafe fn definition_to_variable(&self, ret: Ptr<string>, location: Ptr<DefinitionLocation>) {
        if location.is_phi() {
            rt::local!(stream, stringstream);
            stream.construct();
            let _stream = rt::guard(stream);
            print_str(
                print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"phi_bb".p())
                    .shl_usize(location.get_phi_block().id()),
                c"_".p(),
            )
            .shl_usize(location.get_phi_index());
            stream.str(ret);
        } else if location.is_parameter() {
            let mut it: MapIteratorStringBasicStringDefinitionLocation = self.location_map.find_mut(location);
            // DCHECK_NE(it, location_map.end());
            *ret.m() = string::new_copy(it.arrow().second.p());
            return;
        } else {
            // DCHECK(location.IsInstruction());
            let mut it: MapIteratorStringBasicStringDefinitionLocation = self.location_map.find_mut(location);
            if eq(it, self.location_map.end_mut()) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, pair<DefinitionLocation, string>);
                    it = self
                        .location_map
                        .insert_pair_pair_2({
                            make_pair_2::<Ptr<DefinitionLocation>, string, DefinitionLocation, string, _>(
                                t_2.p(),
                                location,
                                {
                                    self.fresh_node_name(t.p());
                                    t.live()
                                },
                            );
                            t_2.live()
                        })
                        .first;
                }
            }
            *ret.m() = string::new_copy(it.arrow().second.p());
            return;
        }
    }

    #[inline]
    pub unsafe fn set_definition_variable(&self, definition: Ptr<DefinitionLocation>, str_: Ptr<string>) {
        // DCHECK_EQ(location_map.find(definition), location_map.end());
        {
            rt::temp!(t, pair<DefinitionLocation, string>);
            self.location_map.insert_pair_pair_2({
                make_pair(t.p(), definition, str_);
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn out(&self) -> Ptr<ostream> { self.out }

    #[inline]
    pub unsafe fn decls(&self) -> Ptr<ostream> { self.out_decls }

    #[inline(always)]
    pub unsafe fn emit_source_position(&self, pos: SourcePosition, always_emit: bool) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_source_position)(self.p().raw(), pos, always_emit)
    }

    #[inline]
    pub unsafe fn fresh_node_name(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            add_str(ret, c"tmp".p(), {
                to_string_usize(t.p().raw(), {
                    let v = self.fresh_id;
                    self.m().fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fresh_catch_name(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            add_str(ret, c"catch".p(), {
                to_string_usize(t.p().raw(), {
                    let v = self.fresh_id;
                    self.m().fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn fresh_label_name(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            add_str(ret, c"label".p(), {
                to_string_usize(t.p().raw(), {
                    let v = self.fresh_id;
                    self.m().fresh_id = v.wrapping_add(1);
                    v
                });
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn block_name(&self, ret: Ptr<string>, block: Ptr<Block>) {
        {
            rt::temp!(t, string);
            add_str(ret, c"block".p(), {
                to_string_usize(t.p().raw(), block.id());
                t.live()
            });
        }
    }

    #[inline]
    pub unsafe fn emit_ir_annotation<T: Copy>(&self, instruction: Ptr<T>, stack: Ptr<Stack<string>>)
    where
        Ptr<ostream>: OpShl<T>,
    {
        print_str(
            print_str(
                <Ptr<ostream> as OpShl<T>>::op_shl(print_str(self.out(), c"    // ".p()), instruction),
                c", starting stack size: ".p(),
            )
            .shl_usize(stack.size()),
            c"\n".p(),
        );
    }

    #[inline]
    pub unsafe fn emit_ir_annotation_2<T: Copy>(&self, instruction: Ptr<T>, stack: Ptr<Stack<string>>)
    where
        Ptr<ostream>: OpShlMakeLazyNodeInstruction<T>,
    {
        print_str(
            print_str(
                rt::ok!(<Ptr<ostream> as OpShlMakeLazyNodeInstruction<T>>::op_shl(
                    print_str(self.out(), c"    // ".p()),
                    instruction
                )),
                c", starting stack size: ".p(),
            )
            .shl_usize(stack.size()),
            c"\n".p(),
        );
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_csa_macro_instruction(
        &self,
        instruction: Ptr<CallCsaMacroInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_7)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_load_reference_instruction(
        &self,
        instruction: Ptr<LoadReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_3)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        &self,
        instruction: Ptr<CallIntrinsicInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_8)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_branch_instruction(
        &self,
        instruction: Ptr<BranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_14)(
            self.p().raw(),
            instruction.raw(),
            stack.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        &self,
        instruction: Ptr<LoadBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_5)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        &self,
        instruction: Ptr<PushBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_2)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_return_instruction(
        &self,
        instruction: Ptr<ReturnInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_19)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_print_error_instruction(
        &self,
        instruction: Ptr<PrintErrorInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_20)(
            self.p().raw(),
            instruction.raw(),
            stack.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_goto_instruction(
        &self,
        instruction: Ptr<GotoInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_16)(
            self.p().raw(),
            instruction.raw(),
            stack.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_unsafe_cast_instruction(
        &self,
        instruction: Ptr<UnsafeCastInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_22)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        &self,
        instruction: Ptr<CallCsaMacroAndBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_10)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_builtin_instruction(
        &self,
        instruction: Ptr<CallBuiltinInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_11)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_push_uninitialized_instruction(
        &self,
        instruction: Ptr<PushUninitializedInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        &self,
        instruction: Ptr<MakeLazyNodeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_18)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        &self,
        instruction: Ptr<CallBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_13)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_store_bit_field_instruction(
        &self,
        instruction: Ptr<StoreBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_6)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_call_runtime_instruction(
        &self,
        instruction: Ptr<CallRuntimeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_12)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_goto_external_instruction(
        &self,
        instruction: Ptr<GotoExternalInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_17)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_namespace_constant_instruction(
        &self,
        instruction: Ptr<NamespaceConstantInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_9)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        &self,
        instruction: Ptr<ConstexprBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_15)(
            self.p().raw(),
            instruction.raw(),
            stack.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_instruction(&self, instruction: Ptr<AbortInstruction>, stack: Ptr<Stack<string>>) {
        ((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_21)(
            self.p().raw(),
            instruction.raw(),
            stack.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn emit_instruction_store_reference_instruction(
        &self,
        instruction: Ptr<StoreReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::ok!(((*self.p().cast::<Ptr<TorqueCodeGeneratorVtable>>()).emit_instruction_4)(
            self.p().raw(),
            instruction.raw(),
            stack.raw()
        ))
    }
}

pub static TORQUE_CODE_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque19TorqueCodeGeneratorE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueCodeGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut TorqueCodeGenerator, SourcePosition, bool),
    pub emit_instruction: unsafe fn(*mut TorqueCodeGenerator, *const PushUninitializedInstruction, *mut Stack<string>),
    pub emit_instruction_2:
        unsafe fn(*mut TorqueCodeGenerator, *const PushBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_3: unsafe fn(*mut TorqueCodeGenerator, *const LoadReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_4: unsafe fn(*mut TorqueCodeGenerator, *const StoreReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_5: unsafe fn(*mut TorqueCodeGenerator, *const LoadBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_6: unsafe fn(*mut TorqueCodeGenerator, *const StoreBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_7: unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroInstruction, *mut Stack<string>),
    pub emit_instruction_8: unsafe fn(*mut TorqueCodeGenerator, *const CallIntrinsicInstruction, *mut Stack<string>),
    pub emit_instruction_9:
        unsafe fn(*mut TorqueCodeGenerator, *const NamespaceConstantInstruction, *mut Stack<string>),
    pub emit_instruction_10:
        unsafe fn(*mut TorqueCodeGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<string>),
    pub emit_instruction_11: unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinInstruction, *mut Stack<string>),
    pub emit_instruction_12: unsafe fn(*mut TorqueCodeGenerator, *const CallRuntimeInstruction, *mut Stack<string>),
    pub emit_instruction_13:
        unsafe fn(*mut TorqueCodeGenerator, *const CallBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_14: unsafe fn(*mut TorqueCodeGenerator, *const BranchInstruction, *mut Stack<string>),
    pub emit_instruction_15: unsafe fn(*mut TorqueCodeGenerator, *const ConstexprBranchInstruction, *mut Stack<string>),
    pub emit_instruction_16: unsafe fn(*mut TorqueCodeGenerator, *const GotoInstruction, *mut Stack<string>),
    pub emit_instruction_17: unsafe fn(*mut TorqueCodeGenerator, *const GotoExternalInstruction, *mut Stack<string>),
    pub emit_instruction_18: unsafe fn(*mut TorqueCodeGenerator, *const MakeLazyNodeInstruction, *mut Stack<string>),
    pub emit_instruction_19: unsafe fn(*mut TorqueCodeGenerator, *const ReturnInstruction, *mut Stack<string>),
    pub emit_instruction_20: unsafe fn(*mut TorqueCodeGenerator, *const PrintErrorInstruction, *mut Stack<string>),
    pub emit_instruction_21: unsafe fn(*mut TorqueCodeGenerator, *const AbortInstruction, *mut Stack<string>),
    pub emit_instruction_22: unsafe fn(*mut TorqueCodeGenerator, *const UnsafeCastInstruction, *mut Stack<string>),
}

impl rt::Destroy for TorqueCodeGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueCodeGenerator) { TorqueCodeGenerator::destroy(&*this) }
}

pub static TORQUE_CODE_GENERATOR_VTABLE: rt::Const<(rt::VTable<TorqueCodeGeneratorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: TORQUE_CODE_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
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

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, instruction: Ptr<T>) -> Ptr<ostream>;
}

pub trait OpShlMakeLazyNodeInstruction<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, instruction: Ptr<T>) -> Ptr<ostream>;
}

impl TorqueCodeGenerator {
    pub unsafe fn is_empty_instruction(instruction: Ptr<Instruction>) -> bool {
        match instruction.kind() {
            InstructionKind::PeekInstruction
            | InstructionKind::PokeInstruction
            | InstructionKind::DeleteRangeInstruction
            | InstructionKind::PushUninitializedInstruction
            | InstructionKind::PushBuiltinPointerInstruction
            | InstructionKind::UnsafeCastInstruction => true,
            _ => false,
        }
    }

    pub unsafe fn emit_instruction_instruction(&self, instruction: Ptr<Instruction>, stack: Ptr<Stack<string>>) {
        if GlobalContext::torque_dwarf() && !Self::is_empty_instruction(instruction) {
            self.emit_source_position(instruction.arrow().pos, false);
        }
        match instruction.kind() {
            InstructionKind::PeekInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(
                        self.emit_ir_annotation_2::<PeekInstruction>((*instruction).cast::<PeekInstruction>(), stack)
                    );
                }
                self.emit_instruction_peek_instruction((*instruction).cast::<PeekInstruction>(), stack);
            }
            InstructionKind::PokeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(
                        self.emit_ir_annotation_2::<PokeInstruction>((*instruction).cast::<PokeInstruction>(), stack)
                    );
                }
                self.emit_instruction_poke_instruction((*instruction).cast::<PokeInstruction>(), stack);
            }
            InstructionKind::DeleteRangeInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<DeleteRangeInstruction>(
                        (*instruction).cast::<DeleteRangeInstruction>(),
                        stack,
                    );
                }
                self.emit_instruction_delete_range_instruction((*instruction).cast::<DeleteRangeInstruction>(), stack);
            }
            InstructionKind::PushUninitializedInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<PushUninitializedInstruction>(
                        (*instruction).cast::<PushUninitializedInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_push_uninitialized_instruction(
                    (*instruction).cast::<PushUninitializedInstruction>(),
                    stack
                ));
            }
            InstructionKind::PushBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<PushBuiltinPointerInstruction>(
                        (*instruction).cast::<PushBuiltinPointerInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_push_builtin_pointer_instruction(
                    (*instruction).cast::<PushBuiltinPointerInstruction>(),
                    stack
                ));
            }
            InstructionKind::LoadReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<LoadReferenceInstruction>(
                        (*instruction).cast::<LoadReferenceInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_load_reference_instruction(
                    (*instruction).cast::<LoadReferenceInstruction>(),
                    stack
                ));
            }
            InstructionKind::StoreReferenceInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<StoreReferenceInstruction>(
                        (*instruction).cast::<StoreReferenceInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_store_reference_instruction(
                    (*instruction).cast::<StoreReferenceInstruction>(),
                    stack
                ));
            }
            InstructionKind::LoadBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<LoadBitFieldInstruction>(
                        (*instruction).cast::<LoadBitFieldInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_load_bit_field_instruction(
                    (*instruction).cast::<LoadBitFieldInstruction>(),
                    stack
                ));
            }
            InstructionKind::StoreBitFieldInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<StoreBitFieldInstruction>(
                        (*instruction).cast::<StoreBitFieldInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_store_bit_field_instruction(
                    (*instruction).cast::<StoreBitFieldInstruction>(),
                    stack
                ));
            }
            InstructionKind::CallCsaMacroInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<CallCsaMacroInstruction>(
                        (*instruction).cast::<CallCsaMacroInstruction>(),
                        stack,
                    );
                }
                rt::ok!(self.emit_instruction_call_csa_macro_instruction(
                    (*instruction).cast::<CallCsaMacroInstruction>(),
                    stack
                ));
            }
            InstructionKind::CallIntrinsicInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<CallIntrinsicInstruction>(
                        (*instruction).cast::<CallIntrinsicInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_call_intrinsic_instruction(
                    (*instruction).cast::<CallIntrinsicInstruction>(),
                    stack
                ));
            }
            InstructionKind::NamespaceConstantInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<NamespaceConstantInstruction>(
                        (*instruction).cast::<NamespaceConstantInstruction>(),
                        stack,
                    );
                }
                rt::ok!(self.emit_instruction_namespace_constant_instruction(
                    (*instruction).cast::<NamespaceConstantInstruction>(),
                    stack
                ));
            }
            InstructionKind::CallCsaMacroAndBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<CallCsaMacroAndBranchInstruction>(
                        (*instruction).cast::<CallCsaMacroAndBranchInstruction>(),
                        stack,
                    );
                }
                rt::ok!(self.emit_instruction_call_csa_macro_and_branch_instruction(
                    (*instruction).cast::<CallCsaMacroAndBranchInstruction>(),
                    stack
                ));
            }
            InstructionKind::CallBuiltinInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<CallBuiltinInstruction>(
                        (*instruction).cast::<CallBuiltinInstruction>(),
                        stack,
                    );
                }
                rt::ok!(
                    self.emit_instruction_call_builtin_instruction(
                        (*instruction).cast::<CallBuiltinInstruction>(),
                        stack
                    )
                );
            }
            InstructionKind::CallRuntimeInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<CallRuntimeInstruction>(
                        (*instruction).cast::<CallRuntimeInstruction>(),
                        stack,
                    );
                }
                rt::ok!(
                    self.emit_instruction_call_runtime_instruction(
                        (*instruction).cast::<CallRuntimeInstruction>(),
                        stack
                    )
                );
            }
            InstructionKind::CallBuiltinPointerInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<CallBuiltinPointerInstruction>(
                        (*instruction).cast::<CallBuiltinPointerInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_call_builtin_pointer_instruction(
                    (*instruction).cast::<CallBuiltinPointerInstruction>(),
                    stack
                ));
            }
            InstructionKind::BranchInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<BranchInstruction>((*instruction).cast::<BranchInstruction>(), stack);
                }
                self.emit_instruction_branch_instruction((*instruction).cast::<BranchInstruction>(), stack);
            }
            InstructionKind::ConstexprBranchInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<ConstexprBranchInstruction>(
                        (*instruction).cast::<ConstexprBranchInstruction>(),
                        stack,
                    );
                }
                self.emit_instruction_constexpr_branch_instruction(
                    (*instruction).cast::<ConstexprBranchInstruction>(),
                    stack,
                );
            }
            InstructionKind::GotoInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<GotoInstruction>((*instruction).cast::<GotoInstruction>(), stack);
                }
                self.emit_instruction_goto_instruction((*instruction).cast::<GotoInstruction>(), stack);
            }
            InstructionKind::GotoExternalInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<GotoExternalInstruction>(
                        (*instruction).cast::<GotoExternalInstruction>(),
                        stack,
                    );
                }
                rt::ok!(self.emit_instruction_goto_external_instruction(
                    (*instruction).cast::<GotoExternalInstruction>(),
                    stack
                ));
            }
            InstructionKind::MakeLazyNodeInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<MakeLazyNodeInstruction>(
                        (*instruction).cast::<MakeLazyNodeInstruction>(),
                        stack
                    ));
                }
                rt::ok!(self.emit_instruction_make_lazy_node_instruction(
                    (*instruction).cast::<MakeLazyNodeInstruction>(),
                    stack
                ));
            }
            InstructionKind::ReturnInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<ReturnInstruction>((*instruction).cast::<ReturnInstruction>(), stack);
                }
                rt::ok!(self.emit_instruction_return_instruction((*instruction).cast::<ReturnInstruction>(), stack));
            }
            InstructionKind::PrintErrorInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<PrintErrorInstruction>(
                        (*instruction).cast::<PrintErrorInstruction>(),
                        stack,
                    );
                }
                self.emit_instruction_print_error_instruction((*instruction).cast::<PrintErrorInstruction>(), stack);
            }
            InstructionKind::AbortInstruction => {
                if GlobalContext::annotate_ir() {
                    self.emit_ir_annotation::<AbortInstruction>((*instruction).cast::<AbortInstruction>(), stack);
                }
                self.emit_instruction((*instruction).cast::<AbortInstruction>(), stack);
            }
            InstructionKind::UnsafeCastInstruction => {
                if GlobalContext::annotate_ir() {
                    rt::ok!(self.emit_ir_annotation_2::<UnsafeCastInstruction>(
                        (*instruction).cast::<UnsafeCastInstruction>(),
                        stack
                    ));
                }
                rt::ok!(
                    self.emit_instruction_unsafe_cast_instruction(
                        (*instruction).cast::<UnsafeCastInstruction>(),
                        stack
                    )
                );
            }
        }
    }

    pub unsafe fn emit_instruction_peek_instruction(
        &self,
        instruction: Ptr<PeekInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(stack.peek(instruction.slot))).0));
    }

    pub unsafe fn emit_instruction_poke_instruction(
        &self,
        instruction: Ptr<PokeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        stack.poke_string(instruction.slot, Ptr::to(&mut rt::scoped(string::new_copy(stack.top())).0));
        {
            rt::temp!(t, string);
            stack.pop_string(t.p());
            t.live();
        }
    }

    pub unsafe fn emit_instruction_delete_range_instruction(
        &self,
        instruction: Ptr<DeleteRangeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        stack.delete_range_string(instruction.range);
    }
}
