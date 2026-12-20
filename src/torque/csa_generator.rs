// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/csa-generator.cc, src/torque/csa-generator.h

use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseStringStack, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq, eq_str, string};
use crate::lib::vector::{LabelDeclarationVector, TypeVector, VectorStringVector, vector};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::algorithm::reverse;
use crate::src::torque::declarable::{Builtin, BuiltinKind, Callable, Declarable, ExternMacro, NamespaceConstant, Value};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GotoExternalInstruction, GotoInstruction, Instruction,
    LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction,
    PrintErrorInstruction, PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction,
    StoreBitFieldInstruction, StoreReferenceInstruction, UnsafeCastInstruction,
};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::torque_code_generator::{TORQUE_CODE_GENERATOR_TYPE_INFO, TorqueCodeGenerator};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, Signature, StructType, Type, TypeBase, VisitResult,
    is_pointer_size_integral_type, lower_type, lowered_slot_count, print_type, project_struct_field,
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
        out: *mut ostream,
        linkage: optional<BuiltinKind>,
    ) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = rt::table!(CSA_GENERATOR_VTABLE);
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
    pub emit_instruction: unsafe fn(*mut CSAGenerator, *const PushUninitializedInstruction, *mut Stack<string>),
    pub emit_instruction_2: unsafe fn(*mut CSAGenerator, *const PushBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_3: unsafe fn(*mut CSAGenerator, *const LoadReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_4: unsafe fn(*mut CSAGenerator, *const StoreReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_5: unsafe fn(*mut CSAGenerator, *const LoadBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_6: unsafe fn(*mut CSAGenerator, *const StoreBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_7: unsafe fn(*mut CSAGenerator, *const CallCsaMacroInstruction, *mut Stack<string>),
    pub emit_instruction_8: unsafe fn(*mut CSAGenerator, *const CallIntrinsicInstruction, *mut Stack<string>),
    pub emit_instruction_9: unsafe fn(*mut CSAGenerator, *const NamespaceConstantInstruction, *mut Stack<string>),
    pub emit_instruction_10: unsafe fn(*mut CSAGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<string>),
    pub emit_instruction_11: unsafe fn(*mut CSAGenerator, *const CallBuiltinInstruction, *mut Stack<string>),
    pub emit_instruction_12: unsafe fn(*mut CSAGenerator, *const CallRuntimeInstruction, *mut Stack<string>),
    pub emit_instruction_13: unsafe fn(*mut CSAGenerator, *const CallBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_14: unsafe fn(*mut CSAGenerator, *const BranchInstruction, *mut Stack<string>),
    pub emit_instruction_15: unsafe fn(*mut CSAGenerator, *const ConstexprBranchInstruction, *mut Stack<string>),
    pub emit_instruction_16: unsafe fn(*mut CSAGenerator, *const GotoInstruction, *mut Stack<string>),
    pub emit_instruction_17: unsafe fn(*mut CSAGenerator, *const GotoExternalInstruction, *mut Stack<string>),
    pub emit_instruction_18: unsafe fn(*mut CSAGenerator, *const MakeLazyNodeInstruction, *mut Stack<string>),
    pub emit_instruction_19: unsafe fn(*mut CSAGenerator, *const ReturnInstruction, *mut Stack<string>),
    pub emit_instruction_20: unsafe fn(*mut CSAGenerator, *const PrintErrorInstruction, *mut Stack<string>),
    pub emit_instruction_21: unsafe fn(*mut CSAGenerator, *const AbortInstruction, *mut Stack<string>),
    pub emit_instruction_22: unsafe fn(*mut CSAGenerator, *const UnsafeCastInstruction, *mut Stack<string>),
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
    pub unsafe fn emit_graph(
        ret: *mut optional_2<Stack<string>, OptionalMoveBaseStringStack>,
        this: *mut Self,
        parameters: *mut Stack<string>,
    ) {
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<string>::above_top(parameters)) {
            TorqueCodeGenerator::set_definition_variable(
                this as *mut TorqueCodeGenerator,
                &DefinitionLocation::parameter(i.offset),
                Stack::<string>::peek(parameters, i),
            );
            BottomOffset::inc(&raw mut i);
        }
        let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            vector::<*mut Block, allocator<*mut Block>>::begin(range).__i,
            vector::<*mut Block, allocator<*mut Block>>::end(range).__i,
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
                        rt::temp!(t, string);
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
                rt::temp!(t, string);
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
        let range_2: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            vector::<*mut Block, allocator<*mut Block>>::begin(range_2).__i,
            vector::<*mut Block, allocator<*mut Block>>::end(range_2).__i,
        ) {
            if ControlFlowGraph::end((*this).base.cfg).to_bool()
                && *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end((*this).base.cfg)) == block
            {
                continue;
            }
            if Block::is_dead(block) {
                continue;
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            // Redirect the output of non-declarations into a buffer and only output
            // declarations right away.
            rt::local!(out_buffer, stringstream);
            stringstream::construct(out_buffer);
            let _out_buffer = rt::guard(out_buffer);
            let old_out = (*this).base.out;
            (*this).base.out = (out_buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream;
            {
                rt::temp!(t, string);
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
                rt::temp!(t, Stack<string>);
                rt::ok!(Self::emit_block(t.p(), this, block));
                t.live();
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
            // All declarations have been printed now, so we can append the buffered
            // output and redirect back to the original output stream.
            (*this).base.out = old_out;
            {
                rt::temp!(t, string);
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    stringstream::str(t.p(), out_buffer);
                    t.live()
                });
            }
        }
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            *ret = {
                let mut t = rt::room!(optional<*mut Block>);
                rt::temp!(t_2, Stack<string>);
                optional_2::<Stack<string>, OptionalMoveBaseStringStack>::from_v({
                    rt::ok!(Self::emit_block(
                        t_2.p(),
                        this,
                        *optional::<*mut Block>::deref_move({
                            t = ControlFlowGraph::end((*this).base.cfg);
                            &raw mut t
                        })
                    ));
                    t_2.live()
                })
            };
            return;
        }
        *ret = optional_2::<Stack<string>, OptionalMoveBaseStringStack>::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn emit_block(ret: *mut Stack<string>, this: *mut Self, block: *const Block) {
        *ret = Stack::<string>::new();
        let _stack = rt::guard(ret);
        rt::local!(phi_names, stringstream);
        stringstream::construct(phi_names);
        let _phi_names = rt::guard(phi_names);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
            let def: *const DefinitionLocation = Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i);
            {
                rt::temp!(t, string);
                Stack::<string>::push(ret, {
                    TorqueCodeGenerator::definition_to_variable(t.p(), this as *mut TorqueCodeGenerator, def);
                    t.live()
                });
            }
            if DefinitionLocation::is_phi_from_block(def, block) {
                {
                    rt::temp!(t, string);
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
                            Stack::<string>::top(ret),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                print_string(
                    print_str(
                        (phi_names as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c", &".as_ptr(),
                    ),
                    Stack::<string>::top(ret),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
                        stringstream::str(t_2.p(), phi_names);
                        t_2.live()
                    },
                ),
                c");\n".as_ptr(),
            );
        }
        let range: *const vector<Instruction, allocator<Instruction>> = Block::instructions(block);
        for instruction in rt::each(
            vector::<Instruction, allocator<Instruction>>::begin(range).__i,
            vector::<Instruction, allocator<Instruction>>::end(range).__i,
        ) {
            rt::ok!(TorqueCodeGenerator::emit_instruction_instruction(
                this as *mut TorqueCodeGenerator,
                instruction,
                ret
            ));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn emit_source_position(this: *mut Self, pos: SourcePosition, always_emit: bool) {
        rt::local!(file, string);
        SourceFileMap::absolute_path(file, pos.source);
        let _file = rt::guard(file);
        if always_emit
            || !SourcePosition::compare_start_ignore_column(&raw const (*this).base.previous_position, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            print_str(
                ostream::shl_i32(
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
        stack: *mut Stack<string>,
    ) {
        // TODO(turbofan): This can trigger an error in CSA if it is used. Instead, we
        // should prevent usage of uninitialized in the type system. This
        // requires "if constexpr" being evaluated at Torque time.
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                &raw mut str_,
                {
                    add_str(t_2.p(), c"ca_.Uninitialized<".as_ptr(), {
                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), (*instruction).type_));
                        t.live()
                    });
                    t_2.live()
                },
                c">()".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const str_)).0);
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushUninitializedInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            add_str_string(
                &raw mut str_,
                {
                    add_str_copy(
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
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const str_)).0);
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<string>,
    ) {
        let type_: *const Type = Value::type_((*instruction).constant as *const Value);
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < TypeVector::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector::<string, allocator<string>>::push_back_move_5(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = NamespaceConstantInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            Stack::<string>::push(
                stack,
                &mut rt::scoped(string::new_copy(vector::<string, allocator<string>>::back_mut(&raw mut results))).0,
            );
            {
                rt::temp!(t, string);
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
                                        *TypeVector::index(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<string>::top(stack),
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
        } else if vector::<string, allocator<string>>::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector::<string, allocator<string>>::index_mut(&raw mut results, 0),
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
        ret: *mut vector<string, allocator<string>>,
        this: *mut Self,
        parameter_types: *const TypeVector,
        constexpr_arguments: *mut vector<string, allocator<string>>,
        stack: *mut Stack<string>,
    ) {
        *ret = vector::<string, allocator<string>>::new();
        let _args = rt::guard(ret);
        let range: iterator_range<reverse_iterator<__wrap_iter<*const *const Type>>> =
            reversed::<*const TypeVector, reverse_iterator<__wrap_iter<*const *const Type>>, TypeVector>(
                parameter_types,
            );
        let mut begin: reverse_iterator<__wrap_iter<*const *const Type>> = range.begin();
        let end: reverse_iterator<__wrap_iter<*const *const Type>> = range.end();
        while ne_wrap_iter::<*const *const Type>(begin, end) {
            let type_ = *begin.deref();
            if Type::dyn_is_constexpr(type_) {
                vector::<string, allocator<string>>::push_back_move_5(
                    ret,
                    vector::<string, allocator<string>>::back_mut(constexpr_arguments),
                );
                vector::<string, allocator<string>>::pop_back_2(constexpr_arguments);
            } else {
                rt::local!(s, stringstream);
                stringstream::construct(s);
                let _s = rt::guard(s);
                let slot_count: usize = rt::ok!(lowered_slot_count(type_));
                rt::local!(arg, VisitResult);
                VisitResult::construct_with_stack_range(arg, type_, Stack::<string>::top_range(stack, slot_count));
                let _arg = rt::guard(arg);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::emit_csa_value(
                        {
                            VisitResult::construct_copy(t.p(), arg);
                            t.live()
                        },
                        stack,
                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream
                    ));
                }
                {
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_move_5(ret, {
                        stringstream::str(t.p(), s);
                        t.live()
                    });
                }
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    Stack::<string>::pop_many(t.p(), stack, slot_count);
                    t.live();
                }
            }
            reverse_iterator::<__wrap_iter<*const *const Type>>::inc_2(&raw mut begin);
        }
        reverse(vector::<string, allocator<string>>::begin_mut(ret), vector::<string, allocator<string>>::end_mut(ret));
        core::mem::forget(_args);
    }

    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(
                &raw const (*Callable::signature((*instruction).intrinsic as *const Callable)).parameter_types.types
            )
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments_common(
            args,
            this,
            &raw const parameter_types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        let _pre_call_stack = rt::scoped(Stack::<string>::new_copy_string(stack));
        let return_type = (*Callable::signature((*instruction).intrinsic as *const Callable)).return_type;
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < TypeVector::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector::<string, allocator<string>>::push_back_move_5(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallIntrinsicInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            Stack::<string>::push(
                stack,
                &mut rt::scoped(string::new_copy(vector::<string, allocator<string>>::back_mut(&raw mut results))).0,
            );
            {
                rt::temp!(t, string);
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
                                        *TypeVector::index(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<string>::top(stack),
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
        } else if vector::<string, allocator<string>>::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector::<string, allocator<string>>::index_mut(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        if eq_str(Callable::external_name((*instruction).intrinsic as *const Callable), c"%RawDownCast".as_ptr()) {
            if TypeVector::size(&raw const parameter_types) != 1 {
                {
                    report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                        b"%RawDownCast must take a single parameter\0",
                    ));
                    return rt::nothing();
                };
            }
            let original_type = *TypeVector::index_mut(&raw mut parameter_types, 0);
            let is_subtype = Type::dyn_is_subtype_of(return_type, original_type)
                || (original_type == rt::ok!(TypeOracle::get_uninitialized_heap_object_type())
                    && Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_heap_object_type())));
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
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
                if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_tagged_type())) {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"TORQUE_CAST".as_ptr());
                } else {
                    {
                        rt::temp!(t, string);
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
            if !TypeVector::empty(&raw const parameter_types) {
                {
                    report_error::<*const [i8; 46], *const [i8; 46]>(rt::literal(
                        b"%GetClassMapConstant must not take parameters\0",
                    ));
                    return rt::nothing();
                };
            }
            if TypeVector::size(&raw const (*instruction).specialization_types) != 1 {
                {
                    report_error::<*const [i8; 74], *const [i8; 74]>(rt::literal(
                        b"%GetClassMapConstant must take a single class as specialization parameter\0",
                    ));
                    return rt::nothing();
                };
            }
            let class_type: *const ClassType = ClassType::dynamic_cast(*TypeVector::index(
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
            rt::scoped!(
                string,
                class_name = {
                    rt::temp!(t, string);
                    if !eq(AggregateType::name(class_type as *const AggregateType), {
                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), class_type as *const Type));
                        t.live()
                    }) {
                        string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>))
                    } else {
                        string::new_copy(AggregateType::name(class_type as *const AggregateType))
                    }
                }
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    add_str_string(
                        t_3.p(),
                        {
                            add_copy(
                                t_2.p(),
                                {
                                    *t.p() = string::with_s(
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
            if TypeVector::size(&raw const parameter_types) != 1
                || !Type::dyn_is_constexpr(*TypeVector::index_mut(&raw mut parameter_types, 0))
            {
                {
                    report_error::<*const [i8; 64], *const [i8; 64]>(rt::literal(
                        b"%FromConstexpr must take a single parameter with constexpr type\0",
                    ));
                    return rt::nothing();
                };
            }
            if Type::dyn_is_constexpr(return_type) {
                {
                    report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                        b"%FromConstexpr must return a non-constexpr type\0",
                    ));
                    return rt::nothing();
                };
            }
            if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_smi_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.SmiConstant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_number_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.NumberConstant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_string_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.StringConstant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_object_type())) {
                {
                    report_error::<*const [i8; 84], *const [i8; 84]>(rt::literal(
                        b"%FromConstexpr cannot cast to subclass of HeapObject unless it's a String or Number\0",
                    ));
                    return rt::nothing();
                };
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_int_ptr_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.IntPtrConstant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_uint_ptr_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.UintPtrConstant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_int32_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Int32Constant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_uint8_type())) {
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"TNode<Uint8T>::UncheckedCast(ca_.Uint32Constant".as_ptr(),
                );
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_uint32_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Uint32Constant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_int64_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Int64Constant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_uint64_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.Uint64Constant".as_ptr());
            } else if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_bool_type())) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"ca_.BoolConstant".as_ptr());
            } else {
                rt::local!(s, stringstream);
                stringstream::construct(s);
                let _s = rt::guard(s);
                rt::ok!(print_type(
                    print_str(
                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"%FromConstexpr does not support return type ".as_ptr()
                    ),
                    return_type
                ));
                {
                    rt::temp!(t, string);
                    {
                        report_error::<*mut string, string>({
                            stringstream::str(t.p(), s);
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
                rt::temp!(t, string);
                {
                    report_error::<*mut string, string>({
                        add_str_copy(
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
            if Type::dyn_is_subtype_of(return_type, rt::ok!(TypeOracle::get_uint8_type())) {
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
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(
                &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types
            )
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments_common(
            args,
            this,
            &raw const parameter_types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < TypeVector::size(lowered) {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector::<string, allocator<string>>::push_back_move_5(&raw mut results, {
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallCsaMacroInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
            Stack::<string>::push(
                stack,
                &mut rt::scoped(string::new_copy(vector::<string, allocator<string>>::back_mut(&raw mut results))).0,
            );
            {
                rt::temp!(t, string);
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
                                        *TypeVector::index(lowered, i)
                                    ));
                                    t.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<string>::top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, string);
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
        } else if vector::<string, allocator<string>>::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector::<string, allocator<string>>::index_mut(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        let extern_macro: *mut ExternMacro = ExternMacro::dynamic_cast_mut((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            vector::<string, allocator<string>>::insert_string(
                args,
                __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::begin_mut(args)),
                &mut rt::scoped(string::with_s(c"state_".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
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
            &raw mut pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::get_exception_object_definition(instruction)),
        );
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(
                &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types
            )
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments_common(
            args,
            this,
            &raw const parameter_types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::local!(lowered, TypeVector);
            rt::ok!(lower_type(lowered, return_type));
            let _lowered = rt::guard(lowered);
            let mut i: usize = 0;
            while i < TypeVector::size(lowered) {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut results, {
                        TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t = CallCsaMacroAndBranchInstruction::get_value_definition(instruction, i);
                            &raw const t
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, string);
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
                                            *TypeVector::index(lowered, i)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector::<string, allocator<string>>::back_mut(&raw mut results),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i += 1;
            }
        }
        rt::scoped!(vector<string, allocator<string>>, label_names = vector::<string, allocator<string>>::new());
        rt::scoped!(VectorStringVector, var_names = VectorStringVector::new());
        let labels = &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).labels;
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(labels) {
            {
                rt::scoped!(
                    TypeVector,
                    label_parameters =
                        TypeVector::new_copy_2(&raw const (*LabelDeclarationVector::index(labels, i)).types)
                );
                {
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut label_names, {
                        TorqueCodeGenerator::fresh_label_name(t.p(), this as *mut TorqueCodeGenerator);
                        t.live()
                    });
                }
                VectorStringVector::push_back_move_5(
                    &raw mut var_names,
                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                );
                let mut j: usize = 0;
                while j < TypeVector::size(&raw const label_parameters) {
                    {
                        rt::temp!(t, string);
                        vector::<string, allocator<string>>::push_back_move_5(
                            VectorStringVector::index_mut(&raw mut var_names, i),
                            {
                                TorqueCodeGenerator::fresh_node_name(t.p(), this as *mut TorqueCodeGenerator);
                                t.live()
                            },
                        );
                    }
                    let def: DefinitionLocation =
                        rt::ok!(CallCsaMacroAndBranchInstruction::get_label_value_definition(instruction, i, j));
                    {
                        rt::temp!(t, string);
                        TorqueCodeGenerator::set_definition_variable(
                            this as *mut TorqueCodeGenerator,
                            &raw const def,
                            {
                                add_copy_copy_str(
                                    t.p(),
                                    vector::<string, allocator<string>>::back_mut(VectorStringVector::index_mut(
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
                        rt::temp!(t, string);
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
                                                *TypeVector::index_mut(&raw mut label_parameters, j)
                                            ));
                                            t.live()
                                        },
                                    ),
                                    c"> ".as_ptr(),
                                ),
                                vector::<string, allocator<string>>::index_mut(
                                    VectorStringVector::index_mut(&raw mut var_names, i),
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
                        vector::<string, allocator<string>>::index_mut(&raw mut label_names, i),
                    ),
                    c"(&ca_);\n".as_ptr(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, string);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if vector::<string, allocator<string>>::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector::<string, allocator<string>>::index_mut(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        } else if vector::<string, allocator<string>>::size(&raw const results) > 1 {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        }
        let extern_macro: *mut ExternMacro = ExternMacro::dynamic_cast_mut((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            vector::<string, allocator<string>>::insert_string(
                args,
                __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::begin_mut(args)),
                &mut rt::scoped(string::with_s(c"state_".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        print_str(
            print_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::external_name((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        let mut first: bool = vector::<string, allocator<string>>::empty(args);
        let mut i: usize = 0;
        while i < vector::<string, allocator<string>>::size(&raw const label_names) {
            if !first {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
            }
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"&".as_ptr()),
                vector::<string, allocator<string>>::index_mut(&raw mut label_names, i),
            );
            first = false;
            let mut j: usize = 0;
            while j < vector::<string, allocator<string>>::size(VectorStringVector::index_mut(&raw mut var_names, i)) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", &".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(
                        VectorStringVector::index_mut(&raw mut var_names, i),
                        j,
                    ),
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
            &raw mut pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::get_exception_object_definition(instruction)),
        );
        if (*instruction).return_continuation.to_bool() {
            {
                rt::temp!(t, string);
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
                        if i.lt(Stack::<string>::above_top(stack)) {
                            Stack::<string>::peek(stack, i)
                        } else {
                            vector::<string, allocator<string>>::index_mut(&raw mut results, i.offset)
                        },
                    );
                }
                BottomOffset::inc(&raw mut i);
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        let mut l: usize = 0;
        while l < vector::<string, allocator<string>>::size(&raw const label_names) {
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    if (".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(&raw mut label_names, l),
                ),
                c".is_used()) {\n".as_ptr(),
            );
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Bind(&".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(&raw mut label_names, l),
                ),
                c");\n".as_ptr(),
            );
            {
                rt::temp!(t, string);
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"      ca_.Goto(&".as_ptr()),
                    {
                        TorqueCodeGenerator::block_name(
                            t.p(),
                            this as *mut TorqueCodeGenerator,
                            *vector::<*mut Block, allocator<*mut Block>>::index(
                                &raw const (*instruction).label_blocks,
                                l,
                            ),
                        );
                        t.live()
                    },
                );
            }
            let label_definitions: *const Stack<DefinitionLocation> =
                Block::input_definitions(*vector::<*mut Block, allocator<*mut Block>>::index(
                    &raw const (*instruction).label_blocks,
                    l,
                ));
            let mut i = BottomOffset { offset: 0 };
            while i.lt(Stack::<string>::above_top(stack)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(label_definitions, i),
                    *vector::<*mut Block, allocator<*mut Block>>::index(&raw const (*instruction).label_blocks, l),
                ) {
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                        Stack::<string>::peek(stack, i),
                    );
                }
                BottomOffset::inc(&raw mut i);
            }
            let mut k: usize = 0;
            while k < vector::<string, allocator<string>>::size(VectorStringVector::index_mut(&raw mut var_names, l)) {
                if DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(label_definitions, i),
                    *vector::<*mut Block, allocator<*mut Block>>::index(&raw const (*instruction).label_blocks, l),
                ) {
                    print_str(
                        print_string(
                            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                            vector::<string, allocator<string>>::index_mut(
                                VectorStringVector::index_mut(&raw mut var_names, l),
                                k,
                            ),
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
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(
                &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types
            )
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments_common(
            args,
            this,
            &raw const parameter_types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result_name)).0);
        {
            rt::temp!(t, string);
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
        let extern_macro =
            ExternMacro::dynamic_cast_mut((*instruction).macro_ as *mut Declarable) as *const ExternMacro;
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
        if !vector::<string, allocator<string>>::empty(args) {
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
        stack: *mut Stack<string>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        rt::local!(result_types, TypeVector);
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
                vector::<string, allocator<string>>::begin_mut(&raw mut arguments).__i,
                vector::<string, allocator<string>>::end_mut(&raw mut arguments).__i,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    argument,
                );
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        } else {
            rt::scoped!(vector<string, allocator<string>>, result_names = vector::<string, allocator<string>>::with_n_string(TypeVector::size(result_types)));
            let mut i: usize = 0;
            while i < TypeVector::size(result_types) {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t = CallBuiltinInstruction::get_value_definition(instruction, i);
                        &raw const t
                    });
                    let a = t_2.live();
                    string::assign_move(vector::<string, allocator<string>>::index_mut(&raw mut result_names, i), a);
                }
                {
                    rt::temp!(t, string);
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
                                            *TypeVector::index_mut(result_types, i)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector::<string, allocator<string>>::index_mut(&raw mut result_names, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i += 1;
            }
            rt::scoped!(string, lhs_name = string::new());
            rt::scoped!(string, lhs_type = string::new());
            match TypeVector::size(result_types) {
                0 => {
                    // If a builtin call is annotated to never return, it has 0 return
                    // types (defining true void builtins is not allowed).
                }
                1 => {
                    string::assign_str_str_2(
                        &raw mut lhs_name,
                        vector::<string, allocator<string>>::index_mut(&raw mut result_names, 0),
                    );
                    {
                        rt::temp!(t, string);
                        string::assign_move(&raw mut lhs_type, {
                            rt::ok!(Type::get_generated_t_node_type_name(
                                t.p(),
                                *TypeVector::index_mut(result_types, 0)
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
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        string::assign_move(&raw mut lhs_name, {
                            add_copy(
                                t_2.p(),
                                {
                                    add_copy_copy_str(
                                        t.p(),
                                        vector::<string, allocator<string>>::index_mut(&raw mut result_names, 0),
                                        c"_and_".as_ptr(),
                                    );
                                    t.live()
                                },
                                vector::<string, allocator<string>>::index_mut(&raw mut result_names, 1),
                            );
                            t_2.live()
                        });
                    }
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_5, string);
                        rt::temp!(t_6, string);
                        string::assign_move(&raw mut lhs_type, {
                            add_str_string(
                                t_6.p(),
                                {
                                    add(
                                        t_5.p(),
                                        {
                                            add_str_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"PairT<".as_ptr(), {
                                                        rt::ok!(Type::get_generated_t_node_type_name(
                                                            t.p(),
                                                            *TypeVector::index_mut(result_types, 0)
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
                                                *TypeVector::index_mut(result_types, 1)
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
                                    &raw const lhs_type,
                                ),
                                c"> ".as_ptr(),
                            ),
                            &raw const lhs_name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
                _ => {
                    {
                        report_error_i8_4::<66, *mut usize, usize>(
                            rt::literal(b"Torque can only call builtins that return one or two values, not \0"),
                            &mut TypeVector::size(result_types),
                        );
                        return rt::nothing();
                    };
                }
            }
            rt::local!(catch_name, string);
            Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
            for name in rt::each(
                vector::<string, allocator<string>>::begin_mut(&raw mut result_names).__i,
                vector::<string, allocator<string>>::end_mut(&raw mut result_names).__i,
            ) {
                Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(name)).0);
            }
            // Currently we don't support calling javascript builtins directly. If ever
            // needed, supporting that should be as easy as generating a call to
            // CodeStubAssembler::call_js_builtin here though.
            if TypeVector::empty(result_types) {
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
                        &raw const lhs_name,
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
                            &raw const lhs_type,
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
                vector::<string, allocator<string>>::begin_mut(&raw mut arguments).__i,
                vector::<string, allocator<string>>::end_mut(&raw mut arguments).__i,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    argument,
                );
            }
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if TypeVector::size(result_types) > 1 {
                let mut i: usize = 0;
                while i < TypeVector::size(result_types) {
                    print_str(
                        print_string(
                            print_str(
                                ostream::shl_usize(
                                    print_str(
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    ".as_ptr(),
                                            ),
                                            vector::<string, allocator<string>>::index_mut(&raw mut result_names, i),
                                        ),
                                        c" = ca_.Projection<".as_ptr(),
                                    ),
                                    i,
                                ),
                                c">(".as_ptr(),
                            ),
                            &raw const lhs_name,
                        ),
                        c");\n".as_ptr(),
                    );
                    i += 1;
                }
            }
            Self::post_callable_exception_preparation(
                this,
                catch_name,
                if TypeVector::empty(result_types) {
                    rt::ok!(TypeOracle::get_void_type())
                } else {
                    *TypeVector::index_mut(result_types, 0)
                },
                (*instruction).catch_block,
                &raw mut pre_call_stack,
                &rt::ok!(CallBuiltinInstruction::get_exception_object_definition(instruction)),
            );
        }
    }

    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let mut function = rt::room!(string);
        Stack::<string>::pop_string(&raw mut function, stack);
        let _function = rt::guard(&raw mut function);
        rt::local!(result_types, TypeVector);
        rt::ok!(lower_type(result_types, BuiltinPointerType::return_type((*instruction).type_)));
        let _result_types = rt::guard(result_types);
        if TypeVector::size(result_types) != 1 {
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
            rt::temp!(t_2, string);
            Stack::<string>::push(stack, {
                TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                    t = CallBuiltinPointerInstruction::get_value_definition(instruction, 0);
                    &raw const t
                });
                t_2.live()
            });
        }
        rt::local!(generated_type, string);
        rt::ok!(Type::get_generated_t_node_type_name(generated_type, *TypeVector::index_mut(result_types, 0)));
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
                Stack::<string>::top(stack),
            ),
            c";\n".as_ptr(),
        );
        print_str(
            print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), Stack::<string>::top(stack)),
            c" = ".as_ptr(),
        );
        if !eq_str(generated_type, c"Object".as_ptr()) {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"TORQUE_CAST(".as_ptr());
        }
        print_string(print_str(ostream::shl_usize(print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"CodeStubAssembler(state_).CallBuiltinPointer(Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType(".as_ptr()), BuiltinPointerType::function_pointer_type_id((*instruction).type_)), c")), ".as_ptr()), &raw const function);
        if !rt::ok!(BuiltinPointerType::has_context_parameter((*instruction).type_)) {
            // Add dummy context parameter to satisfy the CallBuiltinPointer signature.
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", TNode<Object>()".as_ptr());
        }
        for argument in rt::each(
            vector::<string, allocator<string>>::begin_mut(&raw mut arguments).__i,
            vector::<string, allocator<string>>::end_mut(&raw mut arguments).__i,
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
        ret: *mut string,
        this: *mut Self,
        catch_block: optional<*mut Block>,
    ) {
        *ret = string::new();
        let _catch_name = rt::guard(ret);
        if catch_block.to_bool() {
            {
                rt::temp!(t, string);
                string::assign_move(ret, {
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
        catch_name: *const string,
        return_type: *const Type,
        mut catch_block: optional<*mut Block>,
        stack: *mut Stack<string>,
        exception_object_definition: *const optional<DefinitionLocation>,
    ) {
        if catch_block.to_bool() {
            let mut block_name = rt::room!(string);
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
                rt::temp!(t, string);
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
                rt::temp!(t, string);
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
                    if i.lt(Stack::<string>::above_top(stack)) {
                        print_string(
                            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                            Stack::<string>::peek(stack, i),
                        );
                    } else {
                        {
                            rt::temp!(t, string);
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
        stack: *mut Stack<string>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let return_type = (*Callable::signature((*instruction).runtime_function as *const Callable)).return_type;
        rt::scoped!(TypeVector, result_types = TypeVector::new());
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            {
                rt::temp!(t, TypeVector);
                TypeVector::assign_move_move_2(&raw mut result_types, {
                    rt::ok!(lower_type(t.p(), return_type));
                    t.live()
                });
            }
        }
        if TypeVector::size(&raw const result_types) > 1 {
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
            rt::scoped!(string, result_name = string::new());
            if TypeVector::size(&raw const result_types) == 1 {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    string::assign_move(&raw mut result_name, {
                        TorqueCodeGenerator::definition_to_variable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t = CallRuntimeInstruction::get_value_definition(instruction, 0);
                            &raw const t
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, string);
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
                                            *TypeVector::index_mut(&raw mut result_types, 0)
                                        ));
                                        t.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            &raw const result_name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            rt::local!(catch_name, string);
            Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
            if TypeVector::size(&raw const result_types) == 1 {
                rt::local!(generated_type, string);
                rt::ok!(Type::get_generated_t_node_type_name(
                    generated_type,
                    *TypeVector::index_mut(&raw mut result_types, 0)
                ));
                let _generated_type = rt::guard(generated_type);
                Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result_name)).0);
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr()),
                        &raw const result_name,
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
                &raw mut pre_call_stack,
                &rt::ok!(CallRuntimeInstruction::get_exception_object_definition(instruction)),
            );
        }
    }

    pub unsafe fn emit_instruction_branch_instruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.Branch(".as_ptr(),
                            ),
                            {
                                Stack::<string>::pop_string(t.p(), stack);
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
        while i.lt(Stack::<string>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                if !first {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
                }
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack::<string>::peek(stack, i),
                );
                first = false;
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, string);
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
        while i.lt(Stack::<string>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                if !first {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
                }
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack::<string>::peek(stack, i),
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
        stack: *mut Stack<string>,
    ) {
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    if ((".as_ptr()),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t, string);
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
        while i.lt(Stack::<string>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<string>::peek(stack, i),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    } else {\n".as_ptr());
        {
            rt::temp!(t, string);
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
        while i.lt(Stack::<string>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<string>::peek(stack, i),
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
        stack: *mut Stack<string>,
    ) {
        {
            rt::temp!(t, string);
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
        while i.lt(Stack::<string>::above_top(stack)) {
            if DefinitionLocation::is_phi_from_block(
                Stack::<DefinitionLocation>::peek(destination_definitions, i),
                (*instruction).destination,
            ) {
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr()),
                    Stack::<string>::peek(stack, i),
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut it: reverse_iterator<__wrap_iter<*const string>> =
            vector::<string, allocator<string>>::rbegin(&raw const (*instruction).variable_names);
        while ne_wrap_iter::<*const string>(
            it,
            vector::<string, allocator<string>>::rend(&raw const (*instruction).variable_names),
        ) {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"    *".as_ptr(),
                                ),
                                it.deref(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        {
                            Stack::<string>::pop_string(t.p(), stack);
                            t.live()
                        },
                    ),
                    c";\n".as_ptr(),
                );
            }
            reverse_iterator::<__wrap_iter<*const string>>::inc_2(&raw mut it);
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
        stack: *mut Stack<string>,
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
        let mut values = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut values, stack, (*instruction).count);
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
        stack: *mut Stack<string>,
    ) {
        {
            rt::temp!(t, string);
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
        stack: *mut Stack<string>,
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
                rt::local!(file, string);
                string_literal_quote(file, SourceFileMap::path_from_v8_root((*instruction).pos.source));
                let _file = rt::guard(file);
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    {\n".as_ptr());
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      auto pos_stack = ca_.GetMacroSourcePositionStack();\n".as_ptr(),
                );
                print_str(
                    ostream::shl_i32(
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
                    rt::temp!(t, string);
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
        stack: *mut Stack<string>,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_str_string(
                &raw mut str_,
                {
                    add_copy(
                        t_4.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"ca_.UncheckedCast<".as_ptr(), {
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
                        Stack::<string>::top(stack),
                    );
                    t_4.live()
                },
                c")".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        Stack::<string>::poke_string(
            stack,
            Stack::<string>::above_top(stack).sub(1),
            &mut rt::scoped(string::new_copy(&raw const str_)).0,
        );
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::get_value_definition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn emit_instruction_load_reference_instruction(
        this: *mut Self,
        instruction: *const LoadReferenceInstruction,
        stack: *mut Stack<string>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(
            !TypeBase::is_builtin_pointer_type((*instruction).type_ as *const TypeBase),
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadReferenceInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut offset = rt::room!(string);
        Stack::<string>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack::<string>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result_name)).0);
        {
            rt::temp!(t, string);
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
            rt::temp!(t, string);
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
        stack: *mut Stack<string>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(
            !TypeBase::is_builtin_pointer_type((*instruction).type_ as *const TypeBase),
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut value = rt::room!(string);
        Stack::<string>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut offset = rt::room!(string);
        Stack::<string>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack::<string>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t, string);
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

pub unsafe fn get_bit_field_specialization(ret: *mut string, container: *const Type, field: *const BitField) {
    let smi_tagged_type: optional<*const Type> =
        Type::match_unary_generic(container, rt::ok!(TypeOracle::get_smi_tagged_generic()));
    let mut container_type = rt::room!(string);
    if smi_tagged_type.to_bool() {
        container_type = string::with_s(c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        rt::ok!(Type::dyn_get_constexpr_generated_type_name(&raw mut container_type, container));
    }
    let _container_type = rt::guard(&raw mut container_type);
    let offset: i32 = if smi_tagged_type.to_bool() {
        (*field).offset.wrapping_add(TargetArchitecture::smi_tag_and_shift_size())
    } else {
        (*field).offset
    };
    rt::local!(stream, stringstream);
    stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, string);
        print_str(
            print_string(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_i32(
                                print_str(
                                    print_string(
                                        print_str(
                                            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"base::BitField<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::dyn_get_constexpr_generated_type_name(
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
    stringstream::str(ret, stream);
}

impl CSAGenerator {
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadBitFieldInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut bit_field_struct = rt::room!(string);
        Stack::<string>::pop_string(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result_name)).0);
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: optional<*const Type> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::scoped!(
            string,
            struct_word_type = string::with_s(
                if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            decoder = string::with_s(
                if struct_is_pointer_size {
                    if field_is_pointer_size { c"DecodeWord".as_ptr() } else { c"DecodeWord32FromWord".as_ptr() }
                } else if field_is_pointer_size {
                    c"DecodeWordFromWord32".as_ptr()
                } else {
                    c"DecodeWord32".as_ptr()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, string);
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut bit_field_struct, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
                                            &raw const decoder,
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
                            &raw const struct_word_type,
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
        stack: *mut Stack<string>,
    ) {
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &StoreBitFieldInstruction::get_value_definition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut value = rt::room!(string);
        Stack::<string>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut bit_field_struct = rt::room!(string);
        Stack::<string>::pop_string(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result_name)).0);
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: optional<*const Type> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::scoped!(
            string,
            struct_word_type = string::with_s(
                if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            field_word_type = string::with_s(
                if field_is_pointer_size { c"UintPtrT".as_ptr() } else { c"Uint32T".as_ptr() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            encoder = string::with_s(
                if struct_is_pointer_size {
                    if field_is_pointer_size { c"UpdateWord".as_ptr() } else { c"UpdateWord32InWord".as_ptr() }
                } else if field_is_pointer_size {
                    c"UpdateWordInWord32".as_ptr()
                } else {
                    c"UpdateWord32".as_ptr()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, string);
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut bit_field_struct, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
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
        let mut result_expression = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_14, string);
            rt::temp!(t_13, string);
            rt::temp!(t_12, string);
            rt::temp!(t_11, string);
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add_str_string(
                &raw mut result_expression,
                {
                    add_str_string(
                        t_4.p(),
                        {
                            add_str_string(
                                t_5.p(),
                                {
                                    add_copy(
                                        t_6.p(),
                                        {
                                            add_str_string(
                                                t_7.p(),
                                                {
                                                    add_copy(
                                                        t_8.p(),
                                                        {
                                                            add_str_string(
                                                                t_9.p(),
                                                                {
                                                                    add_copy(
                                                                        t_10.p(),
                                                                        {
                                                                            add_str_string(
                                                                                t_11.p(),
                                                                                {
                                                                                    add_copy(
                                                                                        t_12.p(),
                                                                                        {
                                                                                            add_str_string(
                                                                                                t_13.p(),
                                                                                                {
                                                                                                    add(
                                                                                                        t_14.p(),
                                                                                                        {
                                                                                                            add_str_string(t_2.p(), {
                                                                add_str_copy(t.p(), c"CodeStubAssembler(state_).".as_ptr(), &raw const encoder);
                                                                t.live()
                                                            }, c"<".as_ptr());
                                                                                                            t_2.live()
                                                                                                        },
                                                                                                        {
                                                                                                            rt::ok!(get_bit_field_specialization(t_3.p(), struct_type, &raw const (*instruction).bit_field));
                                                                                                            t_3.live()
                                                                                                        },
                                                                                                    );
                                                                                                    t_14.live()
                                                                                                },
                                                                                                c">(ca_.UncheckedCast<"
                                                                                                    .as_ptr(),
                                                                                            );
                                                                                            t_13.live()
                                                                                        },
                                                                                        &raw const struct_word_type,
                                                                                    );
                                                                                    t_12.live()
                                                                                },
                                                                                c">(".as_ptr(),
                                                                            );
                                                                            t_11.live()
                                                                        },
                                                                        &raw const bit_field_struct,
                                                                    );
                                                                    t_10.live()
                                                                },
                                                                c"), ca_.UncheckedCast<".as_ptr(),
                                                            );
                                                            t_9.live()
                                                        },
                                                        &raw const field_word_type,
                                                    );
                                                    t_8.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_7.live()
                                        },
                                        &raw const value,
                                    );
                                    t_6.live()
                                },
                                c")".as_ptr(),
                            );
                            t_5.live()
                        },
                        if (*instruction).starts_as_zero { c", true".as_ptr() } else { rt::EMPTY.as_ptr() },
                    );
                    t_4.live()
                },
                c")".as_ptr(),
            );
        }
        let _result_expression = rt::guard(&raw mut result_expression);
        if smi_tagged_type.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut result_expression, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
                                t.p(),
                                c"ca_.BitcastWordToTaggedSigned(".as_ptr(),
                                &raw const result_expression,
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
            rt::temp!(t, string);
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

    pub unsafe fn emit_csa_value(result: *mut VisitResult, values: *const Stack<string>, out: *mut ostream) {
        if !VisitResult::is_on_stack(result) {
            print_string(out, VisitResult::constexpr_value(result));
        } else {
            let mut struct_type: optional<*const StructType> = Type::struct_supertype(VisitResult::type_(result));
            if struct_type.to_bool() {
                {
                    rt::temp!(t, string);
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
                let range: *const vector<Field, allocator<Field>> =
                    rt::ok!(AggregateType::fields(
                        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                    ));
                for field in rt::each(
                    vector::<Field, allocator<Field>>::begin(range).__i,
                    vector::<Field, allocator<Field>>::end(range).__i,
                ) {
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
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(out, {
                                    rt::ok!(Type::get_generated_type_name(t.p(), VisitResult::type_(result)));
                                    t.live()
                                }),
                                c"{".as_ptr(),
                            ),
                            Stack::<string>::peek(values, (*VisitResult::stack_range(result)).begin()),
                        ),
                        c"}".as_ptr(),
                    );
                }
            }
        }
    }
}
