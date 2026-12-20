// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/csa-generator.cc, src/torque/csa-generator.h

use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::iterator::{ReverseIteratorString, __wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalStringStack, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{
    add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq, eq_str,
};
use crate::lib::vector::{
    VectorBlockPtrAllocator_2, VectorField, VectorInstruction, VectorLabelDeclaration, VectorStringAllocator,
    VectorStringVectorAllocator, VectorTypePtrAllocator,
};
use crate::src::base::iterator::{IteratorRangeType, reversed};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::declarable::{Builtin, BuiltinKind, Callable, Declarable, ExternMacro, NamespaceConstant, Value};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GotoExternalInstruction, GotoInstruction, LoadBitFieldInstruction,
    LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction, PrintErrorInstruction,
    PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction,
    StoreReferenceInstruction, UnsafeCastInstruction,
};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::torque_code_generator::{TORQUE_CODE_GENERATOR_TYPE_INFO, TorqueCodeGenerator};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Signature, StructType, Type, TypeBase, TypeVtable,
    VisitResult, is_pointer_size_integral_type, lower_type, lowered_slot_count, print_type, project_struct_field,
};
use crate::src::torque::utils::{
    BottomOffset, Stack, print_comma_separated_list_string, report_error, report_error_i8_4, report_error_type,
    string_literal_quote,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage: optional<BuiltinKind>,
}

impl CSAGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TorqueCodeGenerator::destroy(this as *mut TorqueCodeGenerator); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cfg: *const ControlFlowGraph,
        out: *mut basic_ostream,
        linkage: optional<BuiltinKind>,
    ) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const CSA_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).linkage = linkage;
    }
}

pub static ARGUMENTS_VARIABLE_STRING: rt::Const<*const i8> = rt::Const::new(c"arguments".as_ptr());

pub static CSA_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque12CSAGeneratorE", TORQUE_CODE_GENERATOR_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut CSAGenerator, SourcePosition, bool),
    pub emit_instruction:
        unsafe fn(*mut CSAGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_2:
        unsafe fn(*mut CSAGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_3: unsafe fn(*mut CSAGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_4:
        unsafe fn(*mut CSAGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_5: unsafe fn(*mut CSAGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_6: unsafe fn(*mut CSAGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_7: unsafe fn(*mut CSAGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_8: unsafe fn(*mut CSAGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_9:
        unsafe fn(*mut CSAGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_10:
        unsafe fn(*mut CSAGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_11: unsafe fn(*mut CSAGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_12: unsafe fn(*mut CSAGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_13:
        unsafe fn(*mut CSAGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_14: unsafe fn(*mut CSAGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_15:
        unsafe fn(*mut CSAGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_16: unsafe fn(*mut CSAGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_17: unsafe fn(*mut CSAGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_18: unsafe fn(*mut CSAGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_19: unsafe fn(*mut CSAGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_20: unsafe fn(*mut CSAGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_21: unsafe fn(*mut CSAGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_22: unsafe fn(*mut CSAGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
}

impl rt::Destroy for CSAGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CSAGenerator) { CSAGenerator::destroy(this) }
}

pub static CSA_GENERATOR_VTABLE: rt::Const<(rt::VTable<CSAGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CSA_GENERATOR_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CSAGeneratorVtable {
        emit_source_position: CSAGenerator::emit_source_position,
        emit_instruction: CSAGenerator::emit_instruction,
        emit_instruction_2: CSAGenerator::emit_instruction_push_builtin_pointer_instruction,
        emit_instruction_3: CSAGenerator::emit_instruction_load_reference_instruction,
        emit_instruction_4: CSAGenerator::emit_instruction_store_reference_instruction,
        emit_instruction_5: CSAGenerator::emit_instruction_load_bit_field_instruction,
        emit_instruction_6: CSAGenerator::emit_instruction_store_bit_field_instruction,
        emit_instruction_7: CSAGenerator::emit_instruction_call_csa_macro_instruction,
        emit_instruction_8: CSAGenerator::emit_instruction_call_intrinsic_instruction,
        emit_instruction_9: CSAGenerator::emit_instruction_namespace_constant_instruction,
        emit_instruction_10: CSAGenerator::emit_instruction_call_csa_macro_and_branch_instruction,
        emit_instruction_11: CSAGenerator::emit_instruction_call_builtin_instruction,
        emit_instruction_12: CSAGenerator::emit_instruction_call_runtime_instruction,
        emit_instruction_13: CSAGenerator::emit_instruction_call_builtin_pointer_instruction,
        emit_instruction_14: CSAGenerator::emit_instruction_branch_instruction,
        emit_instruction_15: CSAGenerator::emit_instruction_constexpr_branch_instruction,
        emit_instruction_16: CSAGenerator::emit_instruction_goto_instruction,
        emit_instruction_17: CSAGenerator::emit_instruction_goto_external_instruction,
        emit_instruction_18: CSAGenerator::emit_instruction_make_lazy_node_instruction,
        emit_instruction_19: CSAGenerator::emit_instruction_return_instruction,
        emit_instruction_20: CSAGenerator::emit_instruction_print_error_instruction,
        emit_instruction_21: CSAGenerator::emit_instruction_abort_instruction,
        emit_instruction_22: CSAGenerator::emit_instruction_unsafe_cast_instruction,
    },
},));

impl CSAGenerator {
    pub unsafe fn emit_graph(ret: *mut OptionalStringStack, this: *mut Self, parameters: *mut Stack<basic_string<i8>>) {
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(parameters)) {
            TorqueCodeGenerator::set_definition_variable(
                this as *mut TorqueCodeGenerator,
                &DefinitionLocation::parameter(i.offset),
                Stack::<basic_string<i8>>::peek(parameters, i),
            );
            BottomOffset::inc(&raw mut i);
        }
        let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(range).__i,
            VectorBlockPtrAllocator_2::end_const(range).__i,
        ) {
            if Block::is_dead(block) {
                continue;
            }
            print_str(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"  compiler::CodeAssemblerParameterizedLabel<".as_ptr(),
            );
            let mut first = true;
            let mut i = BottomOffset { offset: 0 };
            while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i),
                    block,
                ) {
                    if !first {
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                            rt::ok!(Type::get_generated_t_node_type_name(
                                t.p(),
                                *Stack::<*const Type>::peek(Block::input_types(block), i)
                            ));
                            t.live()
                        });
                    }
                    first = false;
                }
                BottomOffset::inc(&raw mut i);
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_str(
                        print_str(
                            print_string(
                                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"> ".as_ptr()),
                                {
                                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                                    t.live()
                                },
                            ),
                            c"(&ca_, compiler::CodeAssemblerLabel::".as_ptr(),
                        ),
                        if Block::is_deferred(block) { c"kDeferred".as_ptr() } else { c"kNonDeferred".as_ptr() },
                    ),
                    c");\n".as_ptr(),
                );
            }
        }
        Self::emit_instruction_goto_instruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg))).0,
            parameters,
        );
        let range_2: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(range_2).__i,
            VectorBlockPtrAllocator_2::end_const(range_2).__i,
        ) {
            if ControlFlowGraph::end((*this).base.cfg).to_bool()
                && *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end((*this).base.cfg)) == block
            {
                continue;
            }
            if Block::is_dead(block) {
                continue;
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            // Redirect the output of non-declarations into a buffer and only output
            // declarations right away.
            rt::local!(out_buffer, basic_stringstream);
            basic_stringstream::construct(out_buffer);
            let _out_buffer = rt::guard(out_buffer);
            let old_out = (*this).base.out;
            (*this).base.out =
                (out_buffer as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream;
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  if (".as_ptr()),
                        {
                            TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                            t.live()
                        },
                    ),
                    c".is_used()) {\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::ok!(Self::emit_block(t.p(), this, block));
                t.live();
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
            // All declarations have been printed now, so we can append the buffered
            // output and redirect back to the original output stream.
            (*this).base.out = old_out;
            {
                rt::temp!(t, basic_string<i8>);
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    basic_stringstream::str(t.p(), out_buffer);
                    t.live()
                });
            }
        }
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            *ret = {
                let mut t = rt::room!(optional<*mut Block>);
                rt::temp!(t_2, Stack<basic_string<i8>>);
                OptionalStringStack::from_v({
                    rt::ok!(Self::emit_block(
                        t_2.p(),
                        this,
                        *optional::<*mut Block>::deref_mut_3({
                            t = ControlFlowGraph::end((*this).base.cfg);
                            &raw mut t
                        })
                    ));
                    t_2.live()
                })
            };
            return;
        }
        *ret = OptionalStringStack::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn emit_block(ret: *mut Stack<basic_string<i8>>, this: *mut Self, block: *const Block) {
        *ret = Stack::<basic_string<i8>>::new();
        let _stack = rt::guard(ret);
        rt::local!(phi_names, basic_stringstream);
        basic_stringstream::construct(phi_names);
        let _phi_names = rt::guard(phi_names);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
            let def: *const DefinitionLocation = Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i);
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(ret, {
                    TorqueCodeGenerator::definition_to_variable(t.p(), this as *mut TorqueCodeGenerator, def);
                    t.live()
                });
            }
            if DefinitionLocation::is_phi_from_block(def, block) {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::get_generated_t_node_type_name(
                                            t.p(),
                                            *Stack::<*const Type>::peek(Block::input_types(block), i)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::top(ret),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                print_string(
                    print_str(
                        (phi_names as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c", &".as_ptr(),
                    ),
                    Stack::<basic_string<i8>>::top(ret),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    ca_.Bind(&".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                            t.live()
                        },
                    ),
                    {
                        basic_stringstream::str(t_2.p(), phi_names);
                        t_2.live()
                    },
                ),
                c");\n".as_ptr(),
            );
        }
        let range: *const VectorInstruction = Block::instructions_const(block);
        for instruction in rt::each(VectorInstruction::begin_const(range).__i, VectorInstruction::end_const(range).__i)
        {
            rt::ok!(TorqueCodeGenerator::emit_instruction(this as *mut TorqueCodeGenerator, instruction, ret));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn emit_source_position(this: *mut Self, pos: SourcePosition, always_emit: bool) {
        rt::local!(file, basic_string<i8>);
        SourceFileMap::absolute_path(file, pos.source);
        let _file = rt::guard(file);
        if always_emit
            || !SourcePosition::compare_start_ignore_column(&raw const (*this).base.previous_position, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.SetSourcePosition(\"".as_ptr(),
                            ),
                            file,
                        ),
                        c"\", ".as_ptr(),
                    ),
                    pos.start.line.wrapping_add(1),
                ),
                c");\n".as_ptr(),
            );
            (*this).base.previous_position = pos;
        }
    }

    pub unsafe fn emit_instruction(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // TODO(turbofan): This can trigger an error in CSA if it is used. Instead, we
        // should prevent usage of uninitialized in the type system. This
        // requires "if constexpr" being evaluated at Torque time.
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut str_,
                {
                    add_str_move(t_2.p(), c"ca_.Uninitialized<".as_ptr(), {
                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), (*instruction).type_));
                        t.live()
                    });
                    t_2.live()
                },
                c">()".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const str_);
                t.live()
            });
        }
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushUninitializedInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                &raw mut str_,
                {
                    add_str(
                        t.p(),
                        c"ca_.UncheckedCast<BuiltinPtr>(ca_.SmiConstant(Builtin::k".as_ptr(),
                        &raw const (*instruction).external_name,
                    );
                    t.live()
                },
                c"))".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const str_);
                t.live()
            });
        }
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let type_: *const Type = Value::type_((*instruction).constant as *const Value);
        rt::scoped!(VectorStringAllocator, results = VectorStringAllocator::new());
        rt::local!(lowered, VectorTypePtrAllocator);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = NamespaceConstantInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(stack, {
                    <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::back(&raw mut results));
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_t_node_type_name(
                                        t.p(),
                                        *VectorTypePtrAllocator::index_const(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::struct_supertype(type_).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if VectorStringAllocator::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    VectorStringAllocator::index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        print_str(
            print_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                NamespaceConstant::external_name((*instruction).constant),
            ),
            c"(state_)".as_ptr(),
        );
        if Type::struct_supertype(type_).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c".Flatten();\n".as_ptr());
        } else {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c";\n".as_ptr());
        }
    }

    pub unsafe fn process_arguments_common(
        ret: *mut VectorStringAllocator,
        this: *mut Self,
        parameter_types: *const VectorTypePtrAllocator,
        constexpr_arguments: *mut VectorStringAllocator,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        *ret = VectorStringAllocator::new();
        let _args = rt::guard(ret);
        let range: IteratorRangeType = reversed::<
            *const VectorTypePtrAllocator,
            reverse_iterator<__wrap_iter<*const *const Type>>,
            VectorTypePtrAllocator,
        >(parameter_types);
        let mut begin: reverse_iterator<__wrap_iter<*const *const Type>> = range.begin();
        let end: reverse_iterator<__wrap_iter<*const *const Type>> = range.end();
        while ne_ptr___wrap_iter::<*const *const Type>(begin, end) {
            let type_ = *begin.deref_4();
            if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
                VectorStringAllocator::push_back_move_move_8(ret, VectorStringAllocator::back(constexpr_arguments));
                VectorStringAllocator::pop_back_2(constexpr_arguments);
            } else {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                let slot_count: usize = rt::ok!(lowered_slot_count(type_));
                rt::local!(arg, VisitResult);
                VisitResult::construct_with_stack_range(
                    arg,
                    type_,
                    Stack::<basic_string<i8>>::top_range(stack, slot_count),
                );
                let _arg = rt::guard(arg);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::emit_csa_value(
                        {
                            VisitResult::construct_copy(t.p(), arg);
                            t.live()
                        },
                        stack,
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream
                    ));
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(ret, {
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                }
                {
                    rt::temp!(t, VectorStringAllocator);
                    Stack::<basic_string<i8>>::pop_many(t.p(), stack, slot_count);
                    t.live();
                }
            }
            reverse_iterator::<__wrap_iter<*const *const Type>>::inc(&raw mut begin);
        }
        reverse_ptr___wrap_iter::<basic_string<i8>>(VectorStringAllocator::begin(ret), VectorStringAllocator::end(ret));
        core::mem::forget(_args);
    }

    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(
            parameter_types,
            &raw const (*Callable::signature((*instruction).intrinsic as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments_common(
                args,
                this,
                parameter_types,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*instruction).constexpr_arguments);
                    t.live()
                },
                stack
            ));
        }
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        let return_type = (*Callable::signature((*instruction).intrinsic as *const Callable)).return_type;
        rt::scoped!(VectorStringAllocator, results = VectorStringAllocator::new());
        rt::local!(lowered, VectorTypePtrAllocator);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallIntrinsicInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(stack, {
                    <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::back(&raw mut results));
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_t_node_type_name(
                                        t.p(),
                                        *VectorTypePtrAllocator::index_const(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::struct_supertype(return_type).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if VectorStringAllocator::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    VectorStringAllocator::index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        if eq_str(Callable::external_name((*instruction).intrinsic as *const Callable), c"%RawDownCast".as_ptr()) {
            if VectorTypePtrAllocator::size(parameter_types) != 1 {
                {
                    report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                        b"%RawDownCast must take a single parameter\0",
                    ));
                    return rt::nothing();
                };
            }
            let original_type = *VectorTypePtrAllocator::index(parameter_types, 0);
            let is_subtype = ((**(return_type as *const *const TypeVtable)).is_subtype_of)(return_type, original_type)
                || (original_type == rt::ok!(TypeOracle::get_uninitialized_heap_object_type())
                    && ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                        return_type,
                        rt::ok!(TypeOracle::get_heap_object_type()),
                    ));
            if !is_subtype {
                {
                    report_error_type::<21, *const Type, 22>(
                        rt::literal(b"%RawDownCast error: \0"),
                        return_type,
                        rt::literal(b" is not a subtype of \0"),
                        original_type,
                    );
                    return rt::nothing();
                };
            }
            if {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                !Type::struct_supertype(original_type).to_bool()
                    && !eq(
                        {
                            rt::ok!(Type::get_generated_t_node_type_name(t.p(), return_type));
                            t.live()
                        },
                        {
                            rt::ok!(Type::get_generated_t_node_type_name(t_2.p(), original_type));
                            t_2.live()
                        },
                    )
            } {
                if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                    return_type,
                    rt::ok!(TypeOracle::get_tagged_type()),
                ) {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"TORQUE_CAST".as_ptr());
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"ca_.UncheckedCast<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), return_type));
                                    t.live()
                                },
                            ),
                            c">".as_ptr(),
                        );
                    }
                }
            }
        } else if eq_str(
            Callable::external_name((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            if !VectorTypePtrAllocator::empty(parameter_types) {
                {
                    report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                        b"%GetClassMapConstant must not take parameters\0",
                    ));
                    return rt::nothing();
                };
            }
            if VectorTypePtrAllocator::size(&raw const (*instruction).specialization_types) != 1 {
                {
                    report_error::<*const [i8; 74], *const [i8; 74]>(rt::literal(
                        b"%GetClassMapConstant must take a single class as specialization parameter\0",
                    ));
                    return rt::nothing();
                };
            }
            let class_type: *const ClassType = ClassType::dynamic_cast_2(*VectorTypePtrAllocator::index_const(
                &raw const (*instruction).specialization_types,
                0,
            ) as *const TypeBase);
            if class_type.is_null() {
                {
                    report_error::<*const [i8; 54], *const [i8; 54]>(rt::literal(
                        b"%GetClassMapConstant must take a class type parameter\0",
                    ));
                    return rt::nothing();
                };
            }
            // If the class isn't actually used as the parameter to a TNode,
            // then we can't rely on the class existing in C++ or being of the same
            // type (e.g. it could be a template), so don't use the template CSA
            // machinery for accessing the class' map.
            let mut class_name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                if !eq(AggregateType::name(class_type as *const AggregateType), {
                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), class_type as *const Type));
                    t.live()
                }) {
                    <basic_string<i8>>::construct_with_s(
                        &raw mut class_name,
                        c"void".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                } else {
                    <basic_string<i8>>::construct_copy(
                        &raw mut class_name,
                        AggregateType::name(class_type as *const AggregateType),
                    );
                }
            }
            let _class_name = rt::guard(&raw mut class_name);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    add_move_str(
                        t_3.p(),
                        {
                            add_move(
                                t_2.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"CodeStubAssembler(state_).GetClassMapConstant<".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                &raw const class_name,
                            );
                            t_2.live()
                        },
                        c">".as_ptr(),
                    );
                    t_3.live()
                });
            }
        } else if eq_str(
            Callable::external_name((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            if VectorTypePtrAllocator::size(parameter_types) != 1
                || !{
                    let object = *VectorTypePtrAllocator::index(parameter_types, 0);
                    ((**(object as *const *const TypeVtable)).is_constexpr)(object)
                }
            {
                {
                    report_error::<*const [i8; 64], *const [i8; 64]>(rt::literal(
                        b"%FromConstexpr must take a single parameter with constexpr type\0",
                    ));
                    return rt::nothing();
                };
            }
            if ((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type) {
                {
                    report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                        b"%FromConstexpr must return a non-constexpr type\0",
                    ));
                    return rt::nothing();
                };
            }
            if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_smi_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.SmiConstant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_number_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.NumberConstant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_string_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.StringConstant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_object_type()),
            ) {
                {
                    report_error::<*const [i8; 84], *const [i8; 84]>(rt::literal(
                        b"%FromConstexpr cannot cast to subclass of HeapObject unless it's a String or Number\0",
                    ));
                    return rt::nothing();
                };
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_int_ptr_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.IntPtrConstant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_uint_ptr_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.UintPtrConstant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_int32_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Int32Constant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_uint8_type()),
            ) {
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"TNode<Uint8T>::UncheckedCast(ca_.Uint32Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_uint32_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Uint32Constant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_int64_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Int64Constant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_uint64_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Uint64Constant".as_ptr());
            } else if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_bool_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.BoolConstant".as_ptr());
            } else {
                rt::local!(s, basic_stringstream);
                basic_stringstream::construct(s);
                let _s = rt::guard(s);
                rt::ok!(print_type(
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"%FromConstexpr does not support return type ".as_ptr()
                    ),
                    return_type
                ));
                {
                    rt::temp!(t, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            basic_stringstream::str(t.p(), s);
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            // Wrap the raw constexpr value in a static_cast to ensure that
            // enums get properly casted to their backing integral value.
            print_str(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"(CastToUnderlyingTypeIfEnum".as_ptr(),
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        add_str(
                            t.p(),
                            c"no built in intrinsic with name ".as_ptr(),
                            Callable::external_name((*instruction).intrinsic as *const Callable),
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"(".as_ptr());
        print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        if eq_str(Callable::external_name((*instruction).intrinsic as *const Callable), c"%FromConstexpr".as_ptr()) {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
            if ((**(return_type as *const *const TypeVtable)).is_subtype_of)(
                return_type,
                rt::ok!(TypeOracle::get_uint8_type()),
            ) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
            }
        }
        if Type::struct_supertype(return_type).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c").Flatten();\n".as_ptr());
        } else {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
    }

    pub unsafe fn emit_instruction_call_csa_macro_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments_common(
                args,
                this,
                parameter_types,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*instruction).constexpr_arguments);
                    t.live()
                },
                stack
            ));
        }
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        rt::scoped!(VectorStringAllocator, results = VectorStringAllocator::new());
        rt::local!(lowered, VectorTypePtrAllocator);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallCsaMacroInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(stack, {
                    <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::back(&raw mut results));
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_t_node_type_name(
                                        t.p(),
                                        *VectorTypePtrAllocator::index_const(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        let needs_flattening: bool = Type::struct_supertype(return_type).base.base.base.base.base.has_value();
        if needs_flattening {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if VectorStringAllocator::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    VectorStringAllocator::index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        let extern_macro: *mut ExternMacro = ExternMacro::dynamic_cast((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::insert_move_string(
                    args,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(args)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
        }
        print_str(
            print_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::external_name((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        if needs_flattening {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c").Flatten();\n".as_ptr());
        } else {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            return_type,
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::get_exception_object_definition(instruction)),
        );
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments_common(
                args,
                this,
                parameter_types,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*instruction).constexpr_arguments);
                    t.live()
                },
                stack
            ));
        }
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        rt::scoped!(VectorStringAllocator, results = VectorStringAllocator::new());
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::local!(lowered, VectorTypePtrAllocator);
            rt::ok!(lower_type(lowered, return_type));
            let _lowered = rt::guard(lowered);
            let mut i: usize = 0;
            while i < VectorTypePtrAllocator::size(lowered) {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut results, {
                        TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t = CallCsaMacroAndBranchInstruction::get_value_definition(instruction, i);
                            &raw const t
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::get_generated_t_node_type_name(
                                            t.p(),
                                            *VectorTypePtrAllocator::index_const(lowered, i)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            VectorStringAllocator::back(&raw mut results),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i += 1;
            }
        }
        rt::scoped!(VectorStringAllocator, label_names = VectorStringAllocator::new());
        rt::scoped!(VectorStringVectorAllocator, var_names = VectorStringVectorAllocator::new());
        let labels = &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).labels;
        let mut i: usize = 0;
        while i < VectorLabelDeclaration::size(labels) {
            {
                rt::local!(label_parameters, VectorTypePtrAllocator);
                VectorTypePtrAllocator::construct_copy_2(
                    label_parameters,
                    &raw const (*VectorLabelDeclaration::index_const(labels, i)).types,
                );
                let _label_parameters = rt::guard(label_parameters);
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut label_names, {
                        TorqueCodeGenerator::fresh_label_name(t.p(), this as *mut TorqueCodeGenerator);
                        t.live()
                    });
                }
                VectorStringVectorAllocator::push_back_move_move_9(
                    &raw mut var_names,
                    &mut rt::scoped(VectorStringAllocator::new()).0,
                );
                let mut j: usize = 0;
                while j < VectorTypePtrAllocator::size(label_parameters) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(
                            VectorStringVectorAllocator::index(&raw mut var_names, i),
                            {
                                TorqueCodeGenerator::fresh_node_name(t.p(), this as *mut TorqueCodeGenerator);
                                t.live()
                            },
                        );
                    }
                    let def: DefinitionLocation =
                        rt::ok!(CallCsaMacroAndBranchInstruction::get_label_value_definition(instruction, i, j));
                    {
                        rt::temp!(t, basic_string<i8>);
                        TorqueCodeGenerator::set_definition_variable(
                            this as *mut TorqueCodeGenerator,
                            &raw const def,
                            {
                                add_str_string(
                                    t.p(),
                                    VectorStringAllocator::back(VectorStringVectorAllocator::index(
                                        &raw mut var_names,
                                        i,
                                    )),
                                    c".value()".as_ptr(),
                                );
                                t.live()
                            },
                        );
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"    compiler::TypedCodeAssemblerVariable<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::get_generated_t_node_type_name(
                                                t.p(),
                                                *VectorTypePtrAllocator::index(label_parameters, j)
                                            ));
                                            t.live()
                                        },
                                    ),
                                    c"> ".as_ptr(),
                                ),
                                VectorStringAllocator::index(
                                    VectorStringVectorAllocator::index(&raw mut var_names, i),
                                    j,
                                ),
                            ),
                            c"(&ca_);\n".as_ptr(),
                        );
                    }
                    j += 1;
                }
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    compiler::CodeAssemblerLabel ".as_ptr(),
                        ),
                        VectorStringAllocator::index(&raw mut label_names, i),
                    ),
                    c"(&ca_);\n".as_ptr(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if VectorStringAllocator::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    VectorStringAllocator::index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        } else if VectorStringAllocator::size(&raw const results) > 1 {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        }
        let extern_macro: *mut ExternMacro = ExternMacro::dynamic_cast((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::insert_move_string(
                    args,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(args)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
        }
        print_str(
            print_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::external_name((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        let mut first: bool = VectorStringAllocator::empty(args);
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(&raw const label_names) {
            if !first {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
            }
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"&".as_ptr()),
                VectorStringAllocator::index(&raw mut label_names, i),
            );
            first = false;
            let mut j: usize = 0;
            while j < VectorStringAllocator::size(VectorStringVectorAllocator::index(&raw mut var_names, i)) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", &".as_ptr()),
                    VectorStringAllocator::index(VectorStringVectorAllocator::index(&raw mut var_names, i), j),
                );
                j += 1;
            }
            i += 1;
        }
        if Type::struct_supertype(return_type).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c").Flatten();\n".as_ptr());
        } else {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            return_type,
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::get_exception_object_definition(instruction)),
        );
        if (*instruction).return_continuation.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ca_.Goto(&".as_ptr()),
                    {
                        TorqueCodeGenerator::block_name(
                            t.p(),
                            this as *mut TorqueCodeGenerator,
                            *optional::<*mut Block>::deref(&raw const (*instruction).return_continuation),
                        );
                        t.live()
                    },
                );
            }
            let input_definitions: *const Stack<DefinitionLocation> =
                Block::input_definitions(*optional::<*mut Block>::deref(&raw const (*instruction).return_continuation));
            let mut i = BottomOffset { offset: 0 };
            while i.lt(Stack::<DefinitionLocation>::above_top(input_definitions)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(input_definitions, i),
                    *optional::<*mut Block>::deref(&raw const (*instruction).return_continuation),
                ) {
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                        if i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
                            Stack::<basic_string<i8>>::peek(stack, i)
                        } else {
                            VectorStringAllocator::index(&raw mut results, i.offset)
                        },
                    );
                }
                BottomOffset::inc(&raw mut i);
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        let mut l: usize = 0;
        while l < VectorStringAllocator::size(&raw const label_names) {
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    if (".as_ptr()),
                    VectorStringAllocator::index(&raw mut label_names, l),
                ),
                c".is_used()) {\n".as_ptr(),
            );
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Bind(&".as_ptr()),
                    VectorStringAllocator::index(&raw mut label_names, l),
                ),
                c");\n".as_ptr(),
            );
            {
                rt::temp!(t, basic_string<i8>);
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Goto(&".as_ptr()),
                    {
                        TorqueCodeGenerator::block_name(
                            t.p(),
                            this as *mut TorqueCodeGenerator,
                            *VectorBlockPtrAllocator_2::index_const(&raw const (*instruction).label_blocks, l),
                        );
                        t.live()
                    },
                );
            }
            let label_definitions: *const Stack<DefinitionLocation> = Block::input_definitions(
                *VectorBlockPtrAllocator_2::index_const(&raw const (*instruction).label_blocks, l),
            );
            let mut i = BottomOffset { offset: 0 };
            while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(label_definitions, i),
                    *VectorBlockPtrAllocator_2::index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                        Stack::<basic_string<i8>>::peek(stack, i),
                    );
                }
                BottomOffset::inc(&raw mut i);
            }
            let mut k: usize = 0;
            while k < VectorStringAllocator::size(VectorStringVectorAllocator::index(&raw mut var_names, l)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(label_definitions, i),
                    *VectorBlockPtrAllocator_2::index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                            VectorStringAllocator::index(VectorStringVectorAllocator::index(&raw mut var_names, l), k),
                        ),
                        c".value()".as_ptr(),
                    );
                }
                k += 1;
                BottomOffset::inc(&raw mut i);
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
            l += 1;
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, VectorTypePtrAllocator);
        VectorTypePtrAllocator::construct_copy_2(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments_common(
                args,
                this,
                parameter_types,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*instruction).constexpr_arguments);
                    t.live()
                },
                stack
            ));
        }
        let _args = rt::guard(args);
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const result_name);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator), c"  ".as_ptr()),
                            {
                                rt::ok!(Type::get_generated_type_name(t.p(), (*instruction).result_type));
                                t.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            );
        }
        // We assume here that the CodeAssemblerState will outlive any usage of
        // the generated std::function that binds it. Likewise, copies of TNode values
        // are only valid during generation of the current builtin.
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr()),
                &raw const result_name,
            ),
            c" = [=] () { return ".as_ptr(),
        );
        let mut first = true;
        let extern_macro = ExternMacro::dynamic_cast((*instruction).macro_ as *mut Declarable) as *const ExternMacro;
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    print_str(
                        print_string(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            ExternMacro::external_assembler_name(extern_macro),
                        ),
                        c"(state_).".as_ptr(),
                    ),
                    Callable::external_name(extern_macro as *const Callable),
                ),
                c"(".as_ptr(),
            );
        } else {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Callable::external_name((*instruction).macro_ as *const Callable),
                ),
                c"(state_".as_ptr(),
            );
            first = false;
        }
        if !VectorStringAllocator::empty(args) {
            if !first {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
            }
            print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"); };\n".as_ptr());
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(VectorStringAllocator);
        Stack::<basic_string<i8>>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        rt::local!(result_types, VectorTypePtrAllocator);
        rt::ok!(lower_type(
            result_types,
            (*Callable::signature((*instruction).builtin as *const Callable)).return_type
        ));
        let _result_types = rt::guard(result_types);
        if (*instruction).is_tailcall {
            if Builtin::is_java_script((*instruction).builtin) {
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"   CodeStubAssembler(state_).TailCallJSBuiltin(Builtin::k".as_ptr(),
                    ),
                    Callable::external_name((*instruction).builtin as *const Callable),
                );
            } else {
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"   CodeStubAssembler(state_).TailCallBuiltin(Builtin::k".as_ptr(),
                    ),
                    Callable::external_name((*instruction).builtin as *const Callable),
                );
            }
            if !rt::ok!(Signature::has_context_parameter(Callable::signature(
                (*instruction).builtin as *const Callable
            ))) {
                // Add dummy context parameter to satisfy the TailCallBuiltin signature.
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", TNode<Object>()".as_ptr());
            }
            for argument in rt::each(
                VectorStringAllocator::begin(&raw mut arguments).__i,
                VectorStringAllocator::end(&raw mut arguments).__i,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    argument,
                );
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        } else {
            rt::local!(result_names, VectorStringAllocator);
            VectorStringAllocator::construct_from_string(result_names, VectorTypePtrAllocator::size(result_types));
            let _result_names = rt::guard(result_names);
            let mut i: usize = 0;
            while i < VectorTypePtrAllocator::size(result_types) {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, basic_string<i8>);
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallBuiltinInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    let a = t_2.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(result_names, i), a);
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::get_generated_t_node_type_name(
                                            t.p(),
                                            *VectorTypePtrAllocator::index(result_types, i)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            VectorStringAllocator::index(result_names, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i += 1;
            }
            rt::local!(lhs_name, basic_string<i8>);
            <basic_string<i8>>::construct(lhs_name);
            let _lhs_name = rt::guard(lhs_name);
            rt::local!(lhs_type, basic_string<i8>);
            <basic_string<i8>>::construct(lhs_type);
            let _lhs_type = rt::guard(lhs_type);
            match VectorTypePtrAllocator::size(result_types) {
                0 => {
                    // If a builtin call is annotated to never return, it has 0 return
                    // types (defining true void builtins is not allowed).
                }
                1 => {
                    <basic_string<i8>>::assign_str_str_2(lhs_name, VectorStringAllocator::index(result_names, 0));
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::assign_move(lhs_type, {
                            rt::ok!(Type::get_generated_t_node_type_name(
                                t.p(),
                                *VectorTypePtrAllocator::index(result_types, 0)
                            ));
                            t.live()
                        });
                    }
                }
                2 => {
                    // If a builtin returns two values, the return type is represented as a
                    // TNode containing a pair. We need a temporary place to store that
                    // result so we can unpack it into separate TNodes.
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::assign_move(lhs_name, {
                            add_move(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t.p(),
                                        VectorStringAllocator::index(result_names, 0),
                                        c"_and_".as_ptr(),
                                    );
                                    t.live()
                                },
                                VectorStringAllocator::index(result_names, 1),
                            );
                            t_2.live()
                        });
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        <basic_string<i8>>::assign_move(lhs_type, {
                            add_move_str(
                                t_6.p(),
                                {
                                    add_move_move(
                                        t_5.p(),
                                        {
                                            add_move_str(
                                                t_3.p(),
                                                {
                                                    add_str_move(t_2.p(), c"PairT<".as_ptr(), {
                                                        rt::ok!(Type::get_generated_t_node_type_name(
                                                            t.p(),
                                                            *VectorTypePtrAllocator::index(result_types, 0)
                                                        ));
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c", ".as_ptr(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            rt::ok!(Type::get_generated_t_node_type_name(
                                                t_4.p(),
                                                *VectorTypePtrAllocator::index(result_types, 1)
                                            ));
                                            t_4.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c">".as_ptr(),
                            );
                            t_6.live()
                        });
                    }
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    lhs_type,
                                ),
                                c"> ".as_ptr(),
                            ),
                            lhs_name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
                _ => {
                    {
                        report_error_i8_4::<66, *mut usize, usize>(
                            rt::literal(b"Torque can only call builtins that return one or two values, not \0"),
                            &mut VectorTypePtrAllocator::size(result_types),
                        );
                        return rt::nothing();
                    };
                }
            }
            rt::local!(catch_name, basic_string<i8>);
            Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::local!(pre_call_stack, Stack<basic_string<i8>>);
            Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
            let _pre_call_stack = rt::guard(pre_call_stack);
            for name in
                rt::each(VectorStringAllocator::begin(result_names).__i, VectorStringAllocator::end(result_names).__i)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(stack, {
                        <basic_string<i8>>::construct_copy(t.p(), name);
                        t.live()
                    });
                }
            }
            // Currently we don't support calling javascript builtins directly. If ever
            // needed, supporting that should be as easy as generating a call to
            // CodeStubAssembler::call_js_builtin here though.
            if VectorTypePtrAllocator::empty(result_types) {
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"ca_.CallBuiltinVoid(Builtin::k".as_ptr(),
                    ),
                    Callable::external_name((*instruction).builtin as *const Callable),
                );
            } else {
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr()),
                        lhs_name,
                    ),
                    c" = ".as_ptr(),
                );
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"ca_.CallBuiltin<".as_ptr(),
                            ),
                            lhs_type,
                        ),
                        c">(Builtin::k".as_ptr(),
                    ),
                    Callable::external_name((*instruction).builtin as *const Callable),
                );
            }
            if !rt::ok!(Signature::has_context_parameter(Callable::signature(
                (*instruction).builtin as *const Callable
            ))) {
                // Add dummy context parameter to satisfy the CallBuiltin signature.
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", TNode<Object>()".as_ptr());
            }
            for argument in rt::each(
                VectorStringAllocator::begin(&raw mut arguments).__i,
                VectorStringAllocator::end(&raw mut arguments).__i,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    argument,
                );
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if VectorTypePtrAllocator::size(result_types) > 1 {
                let mut i: usize = 0;
                while i < VectorTypePtrAllocator::size(result_types) {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    ".as_ptr(),
                                            ),
                                            VectorStringAllocator::index(result_names, i),
                                        ),
                                        c" = ca_.Projection<".as_ptr(),
                                    ),
                                    i,
                                ),
                                c">(".as_ptr(),
                            ),
                            lhs_name,
                        ),
                        c");\n".as_ptr(),
                    );
                    i += 1;
                }
            }
            Self::post_callable_exception_preparation(
                this,
                catch_name,
                if VectorTypePtrAllocator::empty(result_types) {
                    rt::ok!(TypeOracle::get_void_type())
                } else {
                    *VectorTypePtrAllocator::index(result_types, 0)
                },
                (*instruction).catch_block,
                pre_call_stack,
                &rt::ok!(CallBuiltinInstruction::get_exception_object_definition(instruction)),
            );
        }
    }

    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(VectorStringAllocator);
        Stack::<basic_string<i8>>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let mut function = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut function, stack);
        let _function = rt::guard(&raw mut function);
        rt::local!(result_types, VectorTypePtrAllocator);
        rt::ok!(lower_type(result_types, BuiltinPointerType::return_type((*instruction).type_)));
        let _result_types = rt::guard(result_types);
        if VectorTypePtrAllocator::size(result_types) != 1 {
            {
                report_error::<*const [i8; 38], *const [i8; 38]>(rt::literal(
                    b"builtins must have exactly one result\0",
                ));
                return rt::nothing();
            };
        }
        if (*instruction).is_tailcall {
            {
                report_error::<*const [i8; 49], *const [i8; 49]>(rt::literal(
                    b"tail-calls to builtin pointers are not supported\0",
                ));
                return rt::nothing();
            };
        }
        {
            let mut t = rt::room!(DefinitionLocation);
            rt::temp!(t_2, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                    t = CallBuiltinPointerInstruction::get_value_definition(instruction, 0);
                    &raw const t
                });
                t_2.live()
            });
        }
        rt::local!(generated_type, basic_string<i8>);
        rt::ok!(Type::get_generated_t_node_type_name(generated_type, *VectorTypePtrAllocator::index(result_types, 0)));
        let _generated_type = rt::guard(generated_type);
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator), c"  TNode<".as_ptr()),
                        generated_type,
                    ),
                    c"> ".as_ptr(),
                ),
                Stack::<basic_string<i8>>::top(stack),
            ),
            c";\n".as_ptr(),
        );
        print_str(
            print_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Stack::<basic_string<i8>>::top(stack),
            ),
            c" = ".as_ptr(),
        );
        if !eq_str(generated_type, c"Object".as_ptr()) {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"TORQUE_CAST(".as_ptr());
        }
        print_string(print_str(basic_ostream::shl_usize(print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"CodeStubAssembler(state_).CallBuiltinPointer(Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType(".as_ptr()), BuiltinPointerType::function_pointer_type_id((*instruction).type_)), c")), ".as_ptr()), &raw const function);
        if !rt::ok!(BuiltinPointerType::has_context_parameter((*instruction).type_)) {
            // Add dummy context parameter to satisfy the CallBuiltinPointer signature.
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", TNode<Object>()".as_ptr());
        }
        for argument in rt::each(
            VectorStringAllocator::begin(&raw mut arguments).__i,
            VectorStringAllocator::end(&raw mut arguments).__i,
        ) {
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                argument,
            );
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        if !eq_str(generated_type, c"Object".as_ptr()) {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c";\n".as_ptr());
    }

    pub unsafe fn pre_callable_exception_preparation(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        catch_block: optional<*mut Block>,
    ) {
        <basic_string<i8>>::construct(ret);
        let _catch_name = rt::guard(ret);
        if catch_block.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::assign_move(ret, {
                    TorqueCodeGenerator::fresh_catch_name(t.p(), this as *mut TorqueCodeGenerator);
                    t.live()
                });
            }
            print_str(
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    compiler::CodeAssemblerExceptionHandlerLabel ".as_ptr(),
                    ),
                    ret,
                ),
                c"__label(&ca_, compiler::CodeAssemblerLabel::kDeferred);\n".as_ptr(),
            );
            print_str(
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    { compiler::ScopedExceptionHandler s(&ca_, &".as_ptr(),
                    ),
                    ret,
                ),
                c"__label);\n".as_ptr(),
            );
        }
        core::mem::forget(_catch_name);
    }

    pub unsafe fn post_callable_exception_preparation(
        this: *mut Self,
        catch_name: *const basic_string<i8>,
        return_type: *const Type,
        mut catch_block: optional<*mut Block>,
        stack: *mut Stack<basic_string<i8>>,
        exception_object_definition: *const optional<DefinitionLocation>,
    ) {
        if catch_block.to_bool() {
            let mut block_name = rt::room!(basic_string<i8>);
            TorqueCodeGenerator::block_name(
                &raw mut block_name,
                this as *mut TorqueCodeGenerator,
                *optional::<*mut Block>::deref_mut(&raw mut catch_block),
            );
            let _block_name = rt::guard(&raw mut block_name);
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    if (".as_ptr()),
                    catch_name,
                ),
                c"__label.is_used()) {\n".as_ptr(),
            );
            print_str(
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      compiler::CodeAssemblerLabel ".as_ptr(),
                    ),
                    catch_name,
                ),
                c"_skip(&ca_);\n".as_ptr(),
            );
            if !Type::is_never(return_type) {
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"      ca_.Goto(&".as_ptr(),
                        ),
                        catch_name,
                    ),
                    c"_skip);\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                            c"      TNode<JSAny> ".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::definition_to_variable(
                                t.p(),
                                this as *mut TorqueCodeGenerator,
                                optional::<DefinitionLocation>::deref_2(exception_object_definition),
                            );
                            t.live()
                        },
                    ),
                    c";\n".as_ptr(),
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"      ca_.Bind(&".as_ptr(),
                                ),
                                catch_name,
                            ),
                            c"__label, &".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::definition_to_variable(
                                t.p(),
                                this as *mut TorqueCodeGenerator,
                                optional::<DefinitionLocation>::deref_2(exception_object_definition),
                            );
                            t.live()
                        },
                    ),
                    c");\n".as_ptr(),
                );
            }
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Goto(&".as_ptr()),
                &raw const block_name,
            );
            let input_definitions: *const Stack<DefinitionLocation> =
                Block::input_definitions(*optional::<*mut Block>::deref_mut(&raw mut catch_block));
            let mut i = BottomOffset { offset: 0 };
            while i.lt(Stack::<DefinitionLocation>::above_top(input_definitions)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(input_definitions, i),
                    *optional::<*mut Block>::deref_mut(&raw mut catch_block),
                ) {
                    if i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
                        print_string(
                            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                            Stack::<basic_string<i8>>::peek(stack, i),
                        );
                    } else {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                                {
                                    TorqueCodeGenerator::definition_to_variable(
                                        t.p(),
                                        this as *mut TorqueCodeGenerator,
                                        optional::<DefinitionLocation>::deref_2(exception_object_definition),
                                    );
                                    t.live()
                                },
                            );
                        }
                    }
                }
                BottomOffset::inc(&raw mut i);
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if !Type::is_never(return_type) {
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"      ca_.Bind(&".as_ptr(),
                        ),
                        catch_name,
                    ),
                    c"_skip);\n".as_ptr(),
                );
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
        }
    }

    pub unsafe fn emit_instruction_call_runtime_instruction(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(VectorStringAllocator);
        Stack::<basic_string<i8>>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let return_type = (*Callable::signature((*instruction).runtime_function as *const Callable)).return_type;
        rt::scoped!(VectorTypePtrAllocator, result_types = VectorTypePtrAllocator::new());
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            {
                rt::temp!(t, VectorTypePtrAllocator);
                VectorTypePtrAllocator::assign_move_vector_move(&raw mut result_types, {
                    rt::ok!(lower_type(t.p(), return_type));
                    t.live()
                });
            }
        }
        if VectorTypePtrAllocator::size(&raw const result_types) > 1 {
            {
                report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                    b"runtime function must have at most one result\0",
                ));
                return rt::nothing();
            };
        }
        if (*instruction).is_tailcall {
            print_str(
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).TailCallRuntime(Runtime::k".as_ptr(),
                    ),
                    Callable::external_name((*instruction).runtime_function as *const Callable),
                ),
                c", ".as_ptr(),
            );
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const arguments,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        } else {
            rt::local!(result_name, basic_string<i8>);
            <basic_string<i8>>::construct(result_name);
            let _result_name = rt::guard(result_name);
            if VectorTypePtrAllocator::size(&raw const result_types) == 1 {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::assign_move(result_name, {
                        TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t = CallRuntimeInstruction::get_value_definition(instruction, 0);
                            &raw const t
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::get_generated_t_node_type_name(
                                            t.p(),
                                            *VectorTypePtrAllocator::index(&raw mut result_types, 0)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            result_name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            rt::local!(catch_name, basic_string<i8>);
            Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::local!(pre_call_stack, Stack<basic_string<i8>>);
            Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
            let _pre_call_stack = rt::guard(pre_call_stack);
            if VectorTypePtrAllocator::size(&raw const result_types) == 1 {
                rt::local!(generated_type, basic_string<i8>);
                rt::ok!(Type::get_generated_t_node_type_name(
                    generated_type,
                    *VectorTypePtrAllocator::index(&raw mut result_types, 0)
                ));
                let _generated_type = rt::guard(generated_type);
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(stack, {
                        <basic_string<i8>>::construct_copy(t.p(), result_name);
                        t.live()
                    });
                }
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr()),
                        result_name,
                    ),
                    c" = ".as_ptr(),
                );
                if !eq_str(generated_type, c"Object".as_ptr()) {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"TORQUE_CAST(".as_ptr());
                }
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"CodeStubAssembler(state_).CallRuntime(Runtime::k".as_ptr(),
                        ),
                        Callable::external_name((*instruction).runtime_function as *const Callable),
                    ),
                    c", ".as_ptr(),
                );
                print_comma_separated_list_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    &raw const arguments,
                );
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
                if !eq_str(generated_type, c"Object".as_ptr()) {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
                }
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"; \n".as_ptr());
            } else {
                print_str(
                    print_string(
                        print_str(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    CodeStubAssembler(state_).CallRuntime(Runtime::k".as_ptr(),
                        ),
                        Callable::external_name((*instruction).runtime_function as *const Callable),
                    ),
                    c", ".as_ptr(),
                );
                print_comma_separated_list_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    &raw const arguments,
                );
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
                if return_type == rt::ok!(TypeOracle::get_never_type()) {
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).Unreachable();\n".as_ptr(),
                    );
                }
            }
            Self::post_callable_exception_preparation(
                this,
                catch_name,
                return_type,
                (*instruction).catch_block,
                pre_call_stack,
                &rt::ok!(CallRuntimeInstruction::get_exception_object_definition(instruction)),
            );
        }
    }

    pub unsafe fn emit_instruction_branch_instruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.Branch(".as_ptr(),
                            ),
                            {
                                Stack::<basic_string<i8>>::pop_string(t.p(), stack);
                                t.live()
                            },
                        ),
                        c", &".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::block_name(
                            t_2.p(),
                            this as *mut TorqueCodeGenerator,
                            (*instruction).if_true,
                        );
                        t_2.live()
                    },
                ),
                c", std::vector<compiler::Node*>{".as_ptr(),
            );
        }
        let true_definitions: *const Stack<DefinitionLocation> = Block::input_definitions((*instruction).if_true);
        let mut first = true;
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                if !first {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
                }
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack::<basic_string<i8>>::peek(stack, i),
                );
                first = false;
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"}, &".as_ptr()),
                    {
                        TorqueCodeGenerator::block_name(
                            t.p(),
                            this as *mut TorqueCodeGenerator,
                            (*instruction).if_false,
                        );
                        t.live()
                    },
                ),
                c", std::vector<compiler::Node*>{".as_ptr(),
            );
        }
        let false_definitions: *const Stack<DefinitionLocation> = Block::input_definitions((*instruction).if_false);
        first = true;
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                if !first {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
                }
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack::<basic_string<i8>>::peek(stack, i),
                );
                first = false;
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"});\n".as_ptr());
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    if ((".as_ptr()),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Goto(&".as_ptr()),
                {
                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, (*instruction).if_true);
                    t.live()
                },
            );
        }
        let true_definitions: *const Stack<DefinitionLocation> = Block::input_definitions((*instruction).if_true);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<basic_string<i8>>::peek(stack, i),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    } else {\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Goto(&".as_ptr()),
                {
                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, (*instruction).if_false);
                    t.live()
                },
            );
        }
        let false_definitions: *const Stack<DefinitionLocation> = Block::input_definitions((*instruction).if_false);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<basic_string<i8>>::peek(stack, i),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
    }

    pub unsafe fn emit_instruction_goto_instruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ca_.Goto(&".as_ptr()),
                {
                    TorqueCodeGenerator::block_name(
                        t.p(),
                        this as *mut TorqueCodeGenerator,
                        (*instruction).destination,
                    );
                    t.live()
                },
            );
        }
        let destination_definitions: *const Stack<DefinitionLocation> =
            Block::input_definitions((*instruction).destination);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(destination_definitions, i),
                (*instruction).destination,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<basic_string<i8>>::peek(stack, i),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut it: ReverseIteratorString =
            VectorStringAllocator::rbegin_const(&raw const (*instruction).variable_names);
        while ne_ptr___wrap_iter::<*const basic_string<i8>>(
            it,
            VectorStringAllocator::rend_const(&raw const (*instruction).variable_names),
        ) {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"    *".as_ptr(),
                                ),
                                it.deref_4(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        {
                            Stack::<basic_string<i8>>::pop_string(t.p(), stack);
                            t.live()
                        },
                    ),
                    c";\n".as_ptr(),
                );
            }
            ReverseIteratorString::inc(&raw mut it);
        }
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ca_.Goto(".as_ptr()),
                &raw const (*instruction).destination,
            ),
            c");\n".as_ptr(),
        );
    }

    pub unsafe fn emit_instruction_return_instruction(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        if matches!(*optional::<BuiltinKind>::deref_mut(&raw mut (*this).linkage), BuiltinKind::VarArgsJavaScript) {
            print_str(
                print_str(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr()),
                    *ARGUMENTS_VARIABLE_STRING.p(),
                ),
                c".PopAndReturn(".as_ptr(),
            );
        } else {
            print_str(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"    CodeStubAssembler(state_).Return(".as_ptr(),
            );
        }
        let mut values = rt::room!(VectorStringAllocator);
        Stack::<basic_string<i8>>::pop_many(&raw mut values, stack, (*instruction).count);
        let _values = rt::guard(&raw mut values);
        print_comma_separated_list_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const values,
        );
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn emit_instruction_print_error_instruction(
        this: *mut Self,
        instruction: *const PrintErrorInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).PrintErr(".as_ptr(),
                    ),
                    {
                        string_literal_quote(t.p(), &raw const (*instruction).message);
                        t.live()
                    },
                ),
                c");\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_abort_instruction(
        this: *mut Self,
        instruction: *const AbortInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        match (*instruction).kind {
            AbortInstructionKind::Unreachable => {
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    CodeStubAssembler(state_).Unreachable();\n".as_ptr(),
                );
            }
            AbortInstructionKind::DebugBreak => {
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    CodeStubAssembler(state_).DebugBreak();\n".as_ptr(),
                );
            }
            AbortInstructionKind::AssertionFailure => {
                rt::local!(file, basic_string<i8>);
                string_literal_quote(file, SourceFileMap::path_from_v8_root((*instruction).pos.source));
                let _file = rt::guard(file);
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    {\n".as_ptr());
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      auto pos_stack = ca_.GetMacroSourcePositionStack();\n".as_ptr(),
                );
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"      pos_stack.push_back({".as_ptr(),
                                ),
                                file,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*instruction).pos.start.line.wrapping_add(1),
                    ),
                    c"});\n".as_ptr(),
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"      CodeStubAssembler(state_).FailAssert(".as_ptr(),
                            ),
                            {
                                string_literal_quote(t.p(), &raw const (*instruction).message);
                                t.live()
                            },
                        ),
                        c", pos_stack);\n".as_ptr(),
                    );
                }
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
            }
        }
    }

    pub unsafe fn emit_instruction_unsafe_cast_instruction(
        this: *mut Self,
        instruction: *const UnsafeCastInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                &raw mut str_,
                {
                    add_move(
                        t_4.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str_move(t_3.p(), c"ca_.UncheckedCast<".as_ptr(), {
                                        rt::ok!(Type::get_generated_t_node_type_name(
                                            t.p(),
                                            (*instruction).destination_type
                                        ));
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c">(".as_ptr(),
                            );
                            t_2.live()
                        },
                        Stack::<basic_string<i8>>::top(stack),
                    );
                    t_4.live()
                },
                c")".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::poke_string(stack, Stack::<basic_string<i8>>::above_top(stack).sub(1), {
                <basic_string<i8>>::construct_copy(t.p(), &raw const str_);
                t.live()
            });
        }
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_load_reference_instruction(
        this: *mut Self,
        instruction: *const LoadReferenceInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(
            !TypeBase::is_builtin_pointer_type((*instruction).type_ as *const TypeBase),
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadReferenceInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut offset = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const result_name);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator), c"  ".as_ptr()),
                            {
                                rt::ok!(Type::get_generated_type_name(t.p(), (*instruction).type_));
                                t.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    ".as_ptr(),
                                            ),
                                            &raw const result_name,
                                        ),
                                        c" = CodeStubAssembler(state_).LoadReference<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), (*instruction).type_));
                                        t.live()
                                    },
                                ),
                                c">(CodeStubAssembler::Reference{".as_ptr(),
                            ),
                            &raw const object,
                        ),
                        c", ".as_ptr(),
                    ),
                    &raw const offset,
                ),
                c"});\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_reference_instruction(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(
            !TypeBase::is_builtin_pointer_type((*instruction).type_ as *const TypeBase),
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut value = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut offset = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    CodeStubAssembler(state_).StoreReference<".as_ptr(),
                                            ),
                                            {
                                                rt::ok!(Type::get_generated_t_node_type_name(
                                                    t.p(),
                                                    (*instruction).type_
                                                ));
                                                t.live()
                                            },
                                        ),
                                        c">(CodeStubAssembler::Reference{".as_ptr(),
                                    ),
                                    &raw const object,
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const offset,
                        ),
                        c"}, ".as_ptr(),
                    ),
                    &raw const value,
                ),
                c");\n".as_ptr(),
            );
        }
    }
}

pub unsafe fn get_bit_field_specialization(ret: *mut basic_string<i8>, container: *const Type, field: *const BitField) {
    let smi_tagged_type: optional<*const Type> =
        Type::match_unary_generic(container, rt::ok!(TypeOracle::get_smi_tagged_generic()));
    let mut container_type = rt::room!(basic_string<i8>);
    if smi_tagged_type.to_bool() {
        <basic_string<i8>>::construct_with_s(
            &raw mut container_type,
            c"uintptr_t".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
    } else {
        rt::ok!(((**(container as *const *const TypeVtable)).get_constexpr_generated_type_name)(
            &raw mut container_type,
            container
        ));
    }
    let _container_type = rt::guard(&raw mut container_type);
    let offset: i32 = if smi_tagged_type.to_bool() {
        (*field).offset.wrapping_add(TargetArchitecture::smi_tag_and_shift_size())
    } else {
        (*field).offset
    };
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, basic_string<i8>);
        print_str(
            print_string(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    print_string(
                                        print_str(
                                            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
                                            c"base::BitField<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(((**((*field).name_and_type.type_ as *const *const TypeVtable))
                                                .get_constexpr_generated_type_name)(
                                                t.p(),
                                                (*field).name_and_type.type_
                                            ));
                                            t.live()
                                        },
                                    ),
                                    c", ".as_ptr(),
                                ),
                                offset,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*field).num_bits,
                    ),
                    c", ".as_ptr(),
                ),
                &raw const container_type,
            ),
            c">".as_ptr(),
        );
    }
    basic_stringstream::str(ret, stream);
}

impl CSAGenerator {
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadBitFieldInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut bit_field_struct = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const result_name);
                t.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: optional<*const Type> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::local!(struct_word_type, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _struct_word_type = rt::guard(struct_word_type);
        rt::local!(decoder, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            decoder,
            if struct_is_pointer_size {
                if field_is_pointer_size { c"DecodeWord".as_ptr() } else { c"DecodeWord32FromWord".as_ptr() }
            } else if field_is_pointer_size {
                c"DecodeWordFromWord32".as_ptr()
            } else {
                c"DecodeWord32".as_ptr()
            },
            rt::zeroed!(allocator<i8>),
        );
        let _decoder = rt::guard(decoder);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator), c"  ".as_ptr()),
                            {
                                rt::ok!(Type::get_generated_type_name(t.p(), field_type));
                                t.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            );
        }
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut bit_field_struct, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(
                                t.p(),
                                c"ca_.BitcastTaggedToWordForTagAndSmiBits(".as_ptr(),
                                &raw const bit_field_struct,
                            );
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        print_string(
                                                            print_str(
                                                                TorqueCodeGenerator::out(
                                                                    this as *mut TorqueCodeGenerator,
                                                                ),
                                                                c"    ".as_ptr(),
                                                            ),
                                                            &raw const result_name,
                                                        ),
                                                        c" = ca_.UncheckedCast<".as_ptr(),
                                                    ),
                                                    {
                                                        rt::ok!(Type::get_generated_t_node_type_name(
                                                            t.p(),
                                                            field_type
                                                        ));
                                                        t.live()
                                                    },
                                                ),
                                                c">(CodeStubAssembler(state_).".as_ptr(),
                                            ),
                                            decoder,
                                        ),
                                        c"<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(get_bit_field_specialization(
                                            t_2.p(),
                                            struct_type,
                                            &raw const (*instruction).bit_field
                                        ));
                                        t_2.live()
                                    },
                                ),
                                c">(ca_.UncheckedCast<".as_ptr(),
                            ),
                            struct_word_type,
                        ),
                        c">(".as_ptr(),
                    ),
                    &raw const bit_field_struct,
                ),
                c")));\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &StoreBitFieldInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut value = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut bit_field_struct = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const result_name);
                t.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: optional<*const Type> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::local!(struct_word_type, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _struct_word_type = rt::guard(struct_word_type);
        rt::local!(field_word_type, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            field_word_type,
            if field_is_pointer_size { c"UintPtrT".as_ptr() } else { c"Uint32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _field_word_type = rt::guard(field_word_type);
        rt::local!(encoder, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(
            encoder,
            if struct_is_pointer_size {
                if field_is_pointer_size { c"UpdateWord".as_ptr() } else { c"UpdateWord32InWord".as_ptr() }
            } else if field_is_pointer_size {
                c"UpdateWordInWord32".as_ptr()
            } else {
                c"UpdateWord32".as_ptr()
            },
            rt::zeroed!(allocator<i8>),
        );
        let _encoder = rt::guard(encoder);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator), c"  ".as_ptr()),
                            {
                                rt::ok!(Type::get_generated_type_name(t.p(), struct_type));
                                t.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            );
        }
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut bit_field_struct, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(
                                t.p(),
                                c"ca_.BitcastTaggedToWordForTagAndSmiBits(".as_ptr(),
                                &raw const bit_field_struct,
                            );
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        let mut result_expression = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                &raw mut result_expression,
                {
                    add_move_str(
                        t_5.p(),
                        {
                            add_move_str(
                                t_6.p(),
                                {
                                    add_move(
                                        t_7.p(),
                                        {
                                            add_move_str(
                                                t_8.p(),
                                                {
                                                    add_move(
                                                        t_9.p(),
                                                        {
                                                            add_move_str(
                                                                t_10.p(),
                                                                {
                                                                    add_move(
                                                                        t_11.p(),
                                                                        {
                                                                            add_move_str(
                                                                                t_12.p(),
                                                                                {
                                                                                    add_move(
                                                                                        t_13.p(),
                                                                                        {
                                                                                            add_move_str(
                                                                                                t_14.p(),
                                                                                                {
                                                                                                    add_move_move(
                                                                                                        t_4.p(),
                                                                                                        {
                                                                                                            add_move_str(t_2.p(), {
                                                                add_str(t.p(), c"CodeStubAssembler(state_).".as_ptr(), encoder);
                                                                t.live()
                                                            }, c"<".as_ptr());
                                                                                                            t_2.live()
                                                                                                        },
                                                                                                        {
                                                                                                            rt::ok!(get_bit_field_specialization(t_3.p(), struct_type, &raw const (*instruction).bit_field));
                                                                                                            t_3.live()
                                                                                                        },
                                                                                                    );
                                                                                                    t_4.live()
                                                                                                },
                                                                                                c">(ca_.UncheckedCast<"
                                                                                                    .as_ptr(),
                                                                                            );
                                                                                            t_14.live()
                                                                                        },
                                                                                        struct_word_type,
                                                                                    );
                                                                                    t_13.live()
                                                                                },
                                                                                c">(".as_ptr(),
                                                                            );
                                                                            t_12.live()
                                                                        },
                                                                        &raw const bit_field_struct,
                                                                    );
                                                                    t_11.live()
                                                                },
                                                                c"), ca_.UncheckedCast<".as_ptr(),
                                                            );
                                                            t_10.live()
                                                        },
                                                        field_word_type,
                                                    );
                                                    t_9.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_8.live()
                                        },
                                        &raw const value,
                                    );
                                    t_7.live()
                                },
                                c")".as_ptr(),
                            );
                            t_6.live()
                        },
                        if (*instruction).starts_as_zero { c", true".as_ptr() } else { rt::EMPTY.as_ptr() },
                    );
                    t_5.live()
                },
                c")".as_ptr(),
            );
        }
        let _result_expression = rt::guard(&raw mut result_expression);
        if smi_tagged_type.to_bool() {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut result_expression, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"ca_.BitcastWordToTaggedSigned(".as_ptr(), &raw const result_expression);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        c"    ".as_ptr(),
                                    ),
                                    &raw const result_name,
                                ),
                                c" = ca_.UncheckedCast<".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::get_generated_t_node_type_name(t.p(), struct_type));
                                t.live()
                            },
                        ),
                        c">(".as_ptr(),
                    ),
                    &raw const result_expression,
                ),
                c");\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_csa_value(
        result: *mut VisitResult,
        values: *const Stack<basic_string<i8>>,
        out: *mut basic_ostream,
    ) {
        if !VisitResult::is_on_stack(result) {
            print_string(out, VisitResult::constexpr_value(result));
        } else {
            let mut struct_type: optional<*const StructType> = Type::struct_supertype(VisitResult::type_(result));
            if struct_type.to_bool() {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(out, {
                            rt::ok!(Type::get_generated_type_name(
                                t.p(),
                                *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Type
                            ));
                            t.live()
                        }),
                        c"{".as_ptr(),
                    );
                }
                let mut first = true;
                let range: *const VectorField = rt::ok!(AggregateType::fields(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                ));
                for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                    if !first {
                        print_str(out, c", ".as_ptr());
                    }
                    first = false;
                    {
                        rt::temp!(t, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(Self::emit_csa_value(
                            {
                                rt::ok!(project_struct_field(
                                    t_2.p(),
                                    {
                                        VisitResult::construct_copy(t.p(), result);
                                        t.live()
                                    },
                                    &raw const (*field).name_and_type.name
                                ));
                                t_2.live()
                            },
                            values,
                            out
                        ));
                    }
                }
                print_str(out, c"}".as_ptr());
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_string(out, {
                                    rt::ok!(Type::get_generated_type_name(t.p(), VisitResult::type_(result)));
                                    t.live()
                                }),
                                c"{".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::peek(values, (*VisitResult::stack_range(result)).begin()),
                        ),
                        c"}".as_ptr(),
                    );
                }
            }
        }
    }
}
