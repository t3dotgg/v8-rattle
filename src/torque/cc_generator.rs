// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cc-generator.cc, src/torque/cc-generator.h

use crate::lib::iterator::{__wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseStringStack, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq, eq_str, string};
use crate::lib::vector::{TypeVector, vector};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::FieldSynchronization;
use crate::src::torque::copies::lib::algorithm::reverse;
use crate::src::torque::declarable::Callable;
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
    AggregateType, BitField, Field, StructType, Type, VisitResult, lower_type, lowered_slot_count, project_struct_field,
};
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, Stack, error, print_comma_separated_list_string, report_error, report_error_type,
    string_literal_quote,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGenerator {
    pub base: TorqueCodeGenerator,
    pub is_cc_debug: bool,
}

impl CCGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TorqueCodeGenerator::destroy(this as *mut TorqueCodeGenerator); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut ostream, is_cc_debug: bool) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = rt::table!(CC_GENERATOR_VTABLE);
        (*this).is_cc_debug = is_cc_debug;
    }
}

pub static CC_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque11CCGeneratorE", TORQUE_CODE_GENERATOR_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut CCGenerator, SourcePosition, bool),
    pub emit_instruction: unsafe fn(*mut CCGenerator, *const PushUninitializedInstruction, *mut Stack<string>),
    pub emit_instruction_2: unsafe fn(*mut CCGenerator, *const PushBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_3: unsafe fn(*mut CCGenerator, *const LoadReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_4: unsafe fn(*mut CCGenerator, *const StoreReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_5: unsafe fn(*mut CCGenerator, *const LoadBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_6: unsafe fn(*mut CCGenerator, *const StoreBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_7: unsafe fn(*mut CCGenerator, *const CallCsaMacroInstruction, *mut Stack<string>),
    pub emit_instruction_8: unsafe fn(*mut CCGenerator, *const CallIntrinsicInstruction, *mut Stack<string>),
    pub emit_instruction_9: unsafe fn(*mut CCGenerator, *const NamespaceConstantInstruction, *mut Stack<string>),
    pub emit_instruction_10: unsafe fn(*mut CCGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<string>),
    pub emit_instruction_11: unsafe fn(*mut CCGenerator, *const CallBuiltinInstruction, *mut Stack<string>),
    pub emit_instruction_12: unsafe fn(*mut CCGenerator, *const CallRuntimeInstruction, *mut Stack<string>),
    pub emit_instruction_13: unsafe fn(*mut CCGenerator, *const CallBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_14: unsafe fn(*mut CCGenerator, *const BranchInstruction, *mut Stack<string>),
    pub emit_instruction_15: unsafe fn(*mut CCGenerator, *const ConstexprBranchInstruction, *mut Stack<string>),
    pub emit_instruction_16: unsafe fn(*mut CCGenerator, *const GotoInstruction, *mut Stack<string>),
    pub emit_instruction_17: unsafe fn(*mut CCGenerator, *const GotoExternalInstruction, *mut Stack<string>),
    pub emit_instruction_18: unsafe fn(*mut CCGenerator, *const MakeLazyNodeInstruction, *mut Stack<string>),
    pub emit_instruction_19: unsafe fn(*mut CCGenerator, *const ReturnInstruction, *mut Stack<string>),
    pub emit_instruction_20: unsafe fn(*mut CCGenerator, *const PrintErrorInstruction, *mut Stack<string>),
    pub emit_instruction_21: unsafe fn(*mut CCGenerator, *const AbortInstruction, *mut Stack<string>),
    pub emit_instruction_22: unsafe fn(*mut CCGenerator, *const UnsafeCastInstruction, *mut Stack<string>),
}

impl rt::Destroy for CCGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CCGenerator) { CCGenerator::destroy(this) }
}

pub static CC_GENERATOR_VTABLE: rt::Const<(rt::VTable<CCGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CC_GENERATOR_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CCGeneratorVtable {
        emit_source_position: CCGenerator::emit_source_position,
        emit_instruction: CCGenerator::emit_instruction,
        emit_instruction_2: CCGenerator::emit_instruction_push_builtin_pointer_instruction,
        emit_instruction_3: CCGenerator::emit_instruction_load_reference_instruction,
        emit_instruction_4: CCGenerator::emit_instruction_store_reference_instruction,
        emit_instruction_5: CCGenerator::emit_instruction_load_bit_field_instruction,
        emit_instruction_6: CCGenerator::emit_instruction_store_bit_field_instruction,
        emit_instruction_7: CCGenerator::emit_instruction_call_csa_macro_instruction,
        emit_instruction_8: CCGenerator::emit_instruction_call_intrinsic_instruction,
        emit_instruction_9: CCGenerator::emit_instruction_namespace_constant_instruction,
        emit_instruction_10: CCGenerator::emit_instruction_call_csa_macro_and_branch_instruction,
        emit_instruction_11: CCGenerator::emit_instruction_call_builtin_instruction,
        emit_instruction_12: CCGenerator::emit_instruction_call_runtime_instruction,
        emit_instruction_13: CCGenerator::emit_instruction_call_builtin_pointer_instruction,
        emit_instruction_14: CCGenerator::emit_instruction_branch_instruction,
        emit_instruction_15: CCGenerator::emit_instruction_constexpr_branch_instruction,
        emit_instruction_16: CCGenerator::emit_instruction_goto_instruction,
        emit_instruction_17: CCGenerator::emit_instruction_goto_external_instruction,
        emit_instruction_18: CCGenerator::emit_instruction_make_lazy_node_instruction,
        emit_instruction_19: CCGenerator::emit_instruction_return_instruction,
        emit_instruction_20: CCGenerator::emit_instruction_print_error_instruction,
        emit_instruction_21: CCGenerator::emit_instruction_abort_instruction,
        emit_instruction_22: CCGenerator::emit_instruction_unsafe_cast_instruction,
    },
},));

impl CCGenerator {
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
        // Redirect the output of non-declarations into a buffer and only output
        // declarations right away.
        rt::local!(out_buffer, stringstream);
        stringstream::construct(out_buffer);
        let _out_buffer = rt::guard(out_buffer);
        let old_out = (*this).base.out;
        (*this).base.out = (out_buffer as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream;
        Self::emit_instruction_goto_instruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg))).0,
            parameters,
        );
        let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            vector::<*mut Block, allocator<*mut Block>>::begin(range).__i,
            vector::<*mut Block, allocator<*mut Block>>::end(range).__i,
        ) {
            if ControlFlowGraph::end((*this).base.cfg).to_bool()
                && *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end((*this).base.cfg)) == block
            {
                continue;
            }
            if Block::is_dead(block) {
                continue;
            }
            {
                rt::temp!(t, Stack<string>);
                rt::ok!(Self::emit_block(t.p(), this, block));
                t.live();
            }
        }
        *ret = optional_2::<Stack<string>, OptionalMoveBaseStringStack>::new();
        let _result = rt::guard(ret);
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            {
                let mut t = rt::room!(optional<*mut Block>);
                rt::temp!(t_2, Stack<string>);
                optional_2::<Stack<string>, OptionalMoveBaseStringStack>::assign_v_2::<*mut Stack<string>>(ret, {
                    rt::ok!(Self::emit_block(
                        t_2.p(),
                        this,
                        *optional::<*mut Block>::deref_move({
                            t = ControlFlowGraph::end((*this).base.cfg);
                            &raw mut t
                        })
                    ));
                    t_2.live()
                });
            }
        }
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
        core::mem::forget(_result);
    }

    pub unsafe fn emit_block(ret: *mut Stack<string>, this: *mut Self, block: *const Block) {
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr()), {
                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                    t.live()
                }),
                c":\n".as_ptr(),
            );
        }
        *ret = Stack::<string>::new();
        let _stack = rt::guard(ret);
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
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                                c"  ".as_ptr(),
                                            ),
                                            {
                                                if (*this).is_cc_debug {
                                                    rt::ok!(Type::dyn_get_debug_type(
                                                        t.p(),
                                                        *Stack::<*const Type>::peek(Block::input_types(block), i)
                                                    ));
                                                } else {
                                                    rt::ok!(Type::dyn_get_runtime_type(
                                                        t.p(),
                                                        *Stack::<*const Type>::peek(Block::input_types(block), i)
                                                    ));
                                                }
                                                t.live()
                                            },
                                        ),
                                        c" ".as_ptr(),
                                    ),
                                    Stack::<string>::top(ret),
                                ),
                                c"{}; USE(".as_ptr(),
                            ),
                            Stack::<string>::top(ret),
                        ),
                        c");\n".as_ptr(),
                    );
                }
            }
            BottomOffset::inc(&raw mut i);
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
                            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  // ".as_ptr()),
                            file,
                        ),
                        c":".as_ptr(),
                    ),
                    pos.start.line.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            (*this).base.previous_position = pos;
        }
    }

    pub unsafe fn emit_instruction(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 47], *const [i8; 47]>(rt::literal(
                b"Not supported in C++ output: PushUninitialized\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                b"Not supported in C++ output: PushBuiltinPointer\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 58], *const [i8; 58]>(rt::literal(
                b"Not supported in C++ output: NamespaceConstantInstruction\0",
            ));
            return rt::nothing();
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
                    rt::ok!(Self::emit_cc_value(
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
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug {
                                                rt::ok!(Type::dyn_get_debug_type(
                                                    t.p(),
                                                    *TypeVector::index(lowered, i)
                                                ));
                                            } else {
                                                rt::ok!(Type::dyn_get_runtime_type(
                                                    t.p(),
                                                    *TypeVector::index(lowered, i)
                                                ));
                                            }
                                            t.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<string>::top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<string>::top(stack),
                    ),
                    c");\n".as_ptr(),
                );
            }
            i += 1;
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr());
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
                            rt::ok!(Type::dyn_get_runtime_type(t.p(), return_type));
                            t.live()
                        },
                        {
                            rt::ok!(Type::dyn_get_runtime_type(t_2.p(), original_type));
                            t_2.live()
                        },
                    )
            } {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"static_cast<".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::dyn_get_runtime_type(t.p(), return_type));
                                t.live()
                            },
                        ),
                        c">".as_ptr(),
                    );
                }
            }
        } else if eq_str(
            Callable::external_name((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            {
                report_error::<*const [i8; 55], *const [i8; 55]>(rt::literal(
                    b"C++ generator doesn't yet support %GetClassMapConstant\0",
                ));
                return rt::nothing();
            };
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
                if (*this).is_cc_debug {
                    print_str(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"Internals::IntToSmi".as_ptr(),
                    );
                } else {
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"Smi::FromInt".as_ptr());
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
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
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
        let _pre_call_stack = rt::scoped(Stack::<string>::new_copy_string(stack));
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
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug {
                                                rt::ok!(Type::dyn_get_debug_type(
                                                    t.p(),
                                                    *TypeVector::index(lowered, i)
                                                ));
                                            } else {
                                                rt::ok!(Type::dyn_get_runtime_type(
                                                    t.p(),
                                                    *TypeVector::index(lowered, i)
                                                ));
                                            }
                                            t.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<string>::top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<string>::top(stack),
                    ),
                    c");\n".as_ptr(),
                );
            }
            i += 1;
        }
        // We should have inlined any calls requiring complex control flow.
        check!(!(*instruction).catch_block.to_bool(), c"!instruction.catch_block");
        print_str(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            if (*this).is_cc_debug { c"  ASSIGN_OR_RETURN(".as_ptr() } else { c"  ".as_ptr() },
        );
        if Type::struct_supertype(return_type).base.base.base.base.base.has_value() {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"std::tie(".as_ptr());
            print_comma_separated_list_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            print_str(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                if (*this).is_cc_debug { c"), ".as_ptr() } else { c") = ".as_ptr() },
            );
        } else if vector::<string, allocator<string>>::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector::<string, allocator<string>>::index_mut(&raw mut results, 0),
                ),
                if (*this).is_cc_debug { c", ".as_ptr() } else { c" = ".as_ptr() },
            );
        }
        if (*this).is_cc_debug {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        Callable::dyn_cc_debug_name(t.p(), (*instruction).macro_ as *const Callable);
                        t.live()
                    }),
                    c"(accessor".as_ptr(),
                );
            }
            if !vector::<string, allocator<string>>::empty(args) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
            }
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        Callable::dyn_cc_name(t.p(), (*instruction).macro_ as *const Callable);
                        t.live()
                    }),
                    c"(".as_ptr(),
                );
            }
        }
        print_comma_separated_list_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        if (*this).is_cc_debug {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"));\n".as_ptr());
        } else {
            print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 51], *const [i8; 51]>(rt::literal(
                b"Not supported in C++ output: CallCsaMacroAndBranch\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                b"Not supported in C++ output: MakeLazyNode\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 41], *const [i8; 41]>(rt::literal(
                b"Not supported in C++ output: CallBuiltin\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 48], *const [i8; 48]>(rt::literal(
                b"Not supported in C++ output: CallBuiltinPointer\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_runtime_instruction(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 41], *const [i8; 41]>(rt::literal(
                b"Not supported in C++ output: CallRuntime\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_branch_instruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  if (".as_ptr()),
                    {
                        Stack::<string>::pop_string(t.p(), stack);
                        t.live()
                    },
                ),
                c") {\n".as_ptr(),
            );
        }
        Self::emit_goto(
            this,
            (*instruction).if_true,
            stack,
            &mut rt::scoped(string::with_s(c"    ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  } else {\n".as_ptr());
        Self::emit_goto(
            this,
            (*instruction).if_false,
            stack,
            &mut rt::scoped(string::with_s(c"    ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack<string>,
    ) {
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  if ((".as_ptr()),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        Self::emit_goto(
            this,
            (*instruction).if_true,
            stack,
            &mut rt::scoped(string::with_s(c"    ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  } else {\n".as_ptr());
        Self::emit_goto(
            this,
            (*instruction).if_false,
            stack,
            &mut rt::scoped(string::with_s(c"    ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn emit_goto(
        this: *mut Self,
        destination: *const Block,
        stack: *mut Stack<string>,
        indentation: *mut string,
    ) {
        let destination_definitions: *const Stack<DefinitionLocation> = Block::input_definitions(destination);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<string>::above_top(stack)) {
            let def = *Stack::<DefinitionLocation>::peek(destination_definitions, i);
            if DefinitionLocation::is_phi_from_block(&raw const def, destination) {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_string(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        indentation,
                                    ),
                                    {
                                        TorqueCodeGenerator::definition_to_variable(
                                            t.p(),
                                            this as *mut TorqueCodeGenerator,
                                            &raw const def,
                                        );
                                        t.live()
                                    },
                                ),
                                c" = ".as_ptr(),
                            ),
                            Stack::<string>::peek(stack, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), indentation),
                        c"goto ".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, destination);
                        t.live()
                    },
                ),
                c";\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_goto_instruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack<string>,
    ) {
        Self::emit_goto(
            this,
            (*instruction).destination,
            stack,
            &mut rt::scoped(string::with_s(c"  ".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 42], *const [i8; 42]>(rt::literal(
                b"Not supported in C++ output: GotoExternal\0",
            ));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_return_instruction(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 36], *const [i8; 36]>(rt::literal(b"Not supported in C++ output: Return\0"));
            return rt::nothing();
        }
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
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  std::cerr << ".as_ptr()),
                    {
                        string_literal_quote(t.p(), &raw const (*instruction).message);
                        t.live()
                    },
                ),
                c";\n".as_ptr(),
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
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  UNREACHABLE();\n".as_ptr());
            }
            AbortInstructionKind::DebugBreak => {
                print_str(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"  base::OS::DebugBreak();\n".as_ptr(),
                );
            }
            AbortInstructionKind::AssertionFailure => {
                rt::local!(file, string);
                string_literal_quote(file, SourceFileMap::path_from_v8_root((*instruction).pos.source));
                let _file = rt::guard(file);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"  CHECK(false, \"Failed Torque assertion: '\"".as_ptr(),
                                            ),
                                            {
                                                string_literal_quote(t.p(), &raw const (*instruction).message);
                                                t.live()
                                            },
                                        ),
                                        c"\"' at \"".as_ptr(),
                                    ),
                                    file,
                                ),
                                c"\":\"".as_ptr(),
                            ),
                            {
                                string_literal_quote(t_2.p(), {
                                    to_string(t_3.p(), (*instruction).pos.start.line.wrapping_add(1));
                                    t_3.live()
                                });
                                t_2.live()
                            },
                        ),
                        c");\n".as_ptr(),
                    );
                }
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
                                    add_str(t_3.p(), c"static_cast<".as_ptr(), {
                                        rt::ok!(Type::dyn_get_runtime_type(t.p(), (*instruction).destination_type));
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
        if !(*this).is_cc_debug {
            rt::local!(result_type, string);
            rt::ok!(Type::dyn_get_runtime_type(result_type, (*instruction).type_));
            let _result_type = rt::guard(result_type);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  ".as_ptr(),
                                    ),
                                    result_type,
                                ),
                                c" ".as_ptr(),
                            ),
                            &raw const result_name,
                        ),
                        c"{}; USE(".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c");\n".as_ptr(),
            );
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr()),
                    &raw const result_name,
                ),
                c" = ".as_ptr(),
            );
            if Type::dyn_is_subtype_of((*instruction).type_, rt::ok!(TypeOracle::get_tagged_type())) {
                // Currently, all of the tagged loads we emit are for smi values, so there
                // is no point in providing an PtrComprCageBase. If at some point we start
                // emitting loads for tagged fields which might be HeapObjects, then we
                // should plumb an PtrComprCageBase through the generated functions that
                // need it.
                if !Type::dyn_is_subtype_of((*instruction).type_, rt::ok!(TypeOracle::get_smi_type())) {
                    {
                        rt::temp!(t, MessageBuilder);
                        error::<*const [i8; 67], *const [i8; 67]>(
                            t.p(),
                            rt::literal(b"Not supported in C++ output: LoadReference on non-smi tagged value\0"),
                        );
                        t.live();
                    }
                }
                if !matches!((*instruction).synchronization, FieldSynchronization::None) {
                    // TODO(ishell): generate proper TaggedField<..>::load() call once
                    // there's a real use case.
                    {
                        report_error::<*const [i8; 70], *const [i8; 70]>(rt::literal(
                            b"Torque doesn't support @cppRelaxedLoad/@cppAcquireLoad on tagged data\0",
                        ));
                        return rt::nothing();
                    };
                }
                // References and slices can cause some values to have the Torque type
                // HeapObject|TaggedZeroPattern, which is output as "Object". TaggedField
                // requires HeapObject, so we need a cast.
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                            c"TaggedField<".as_ptr(),
                                        ),
                                        result_type,
                                    ),
                                    c">::load(UncheckedCast<HeapObject>(".as_ptr(),
                                ),
                                &raw const object,
                            ),
                            c"), static_cast<int>(".as_ptr(),
                        ),
                        &raw const offset,
                    ),
                    c"));\n".as_ptr(),
                );
            } else {
                // This code replicates the way we load the field in accessors, see
                // CppClassGenerator::EmitLoadFieldStatement().
                let load: *const i8 = match (*instruction).synchronization {
                    FieldSynchronization::None => c"ReadField".as_ptr(),
                    FieldSynchronization::Relaxed => c"Relaxed_ReadField".as_ptr(),
                    FieldSynchronization::AcquireRelease => {
                        report_error::<*const [i8; 56], *const [i8; 56]>(rt::literal(
                            b"Torque doesn't support @cppAcquireLoad on untagged data\0",
                        ));
                        return rt::nothing();
                    }
                };
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_string(
                                                print_str(
                                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                    c"(".as_ptr(),
                                                ),
                                                &raw const object,
                                            ),
                                            c")->".as_ptr(),
                                        ),
                                        load,
                                    ),
                                    c"<".as_ptr(),
                                ),
                                result_type,
                            ),
                            c">(".as_ptr(),
                        ),
                        &raw const offset,
                    ),
                    c");\n".as_ptr(),
                );
            }
        } else {
            rt::local!(result_type, string);
            rt::ok!(Type::dyn_get_debug_type(result_type, (*instruction).type_));
            let _result_type = rt::guard(result_type);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  ".as_ptr(),
                                    ),
                                    result_type,
                                ),
                                c" ".as_ptr(),
                            ),
                            &raw const result_name,
                        ),
                        c"{}; USE(".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c");\n".as_ptr(),
            );
            if Type::dyn_is_subtype_of((*instruction).type_, rt::ok!(TypeOracle::get_tagged_type())) {
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                            c"  READ_TAGGED_FIELD_OR_FAIL(".as_ptr(),
                                        ),
                                        &raw const result_name,
                                    ),
                                    c", accessor, ".as_ptr(),
                                ),
                                &raw const object,
                            ),
                            c", static_cast<int>(".as_ptr(),
                        ),
                        &raw const offset,
                    ),
                    c"));\n".as_ptr(),
                );
            } else {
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
                                                    c"  READ_FIELD_OR_FAIL(".as_ptr(),
                                                ),
                                                result_type,
                                            ),
                                            c", ".as_ptr(),
                                        ),
                                        &raw const result_name,
                                    ),
                                    c", accessor, ".as_ptr(),
                                ),
                                &raw const object,
                            ),
                            c", ".as_ptr(),
                        ),
                        &raw const offset,
                    ),
                    c");\n".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn emit_instruction_store_reference_instruction(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 44], *const [i8; 44]>(rt::literal(
                b"Not supported in C++ output: StoreReference\0",
            ));
            return rt::nothing();
        }
    }
}

pub unsafe fn get_bit_field_specialization(ret: *mut string, container: *const Type, field: *const BitField) {
    rt::local!(stream, stringstream);
    stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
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
                                (*field).offset,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*field).num_bits,
                    ),
                    c", ".as_ptr(),
                ),
                {
                    rt::ok!(Type::dyn_get_constexpr_generated_type_name(t_2.p(), container));
                    t_2.live()
                },
            ),
            c">".as_ptr(),
        );
    }
    stringstream::str(ret, stream);
}

impl CCGenerator {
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
        let mut struct_type = (*instruction).bit_field_struct_type;
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  ".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::dyn_get_runtime_type(
                                            t.p(),
                                            (*instruction).bit_field.name_and_type.type_
                                        ));
                                        t.live()
                                    },
                                ),
                                c" ".as_ptr(),
                            ),
                            &raw const result_name,
                        ),
                        c"{}; USE(".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c");\n".as_ptr(),
            );
        }
        let mut smi_tagged_type: optional<*const Type> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        if smi_tagged_type.to_bool() {
            // Get the untagged value and its type.
            if (*this).is_cc_debug {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    string::assign_move(&raw mut bit_field_struct, {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"Internals::SmiValue(".as_ptr(), &raw const bit_field_struct);
                                t.live()
                            },
                            c")".as_ptr(),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, string);
                    string::assign_move(&raw mut bit_field_struct, {
                        add_copy_copy_str(t.p(), &raw const bit_field_struct, c".value()".as_ptr());
                        t.live()
                    });
                }
            }
            struct_type = *optional::<*const Type>::deref_mut(&raw mut smi_tagged_type);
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
                                        c"  ".as_ptr(),
                                    ),
                                    &raw const result_name,
                                ),
                                c" = CastToUnderlyingTypeIfEnum(".as_ptr(),
                            ),
                            {
                                rt::ok!(get_bit_field_specialization(
                                    t.p(),
                                    struct_type,
                                    &raw const (*instruction).bit_field
                                ));
                                t.live()
                            },
                        ),
                        c"::decode(".as_ptr(),
                    ),
                    &raw const bit_field_struct,
                ),
                c"));\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack<string>,
    ) {
        {
            report_error::<*const [i8; 43], *const [i8; 43]>(rt::literal(
                b"Not supported in C++ output: StoreBitField\0",
            ));
            return rt::nothing();
        }
    }
}

pub unsafe fn collect_all_fields(
    result: *const VisitResult,
    values: *const Stack<string>,
    all_fields: *mut vector<string, allocator<string>>,
) {
    if !VisitResult::is_on_stack(result) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string(
            all_fields,
            VisitResult::constexpr_value(result),
        );
    } else {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(VisitResult::type_(result));
        if struct_type.to_bool() {
            let range: *const vector<Field, allocator<Field>> =
                rt::ok!(AggregateType::fields(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                ));
            for field in rt::each(
                vector::<Field, allocator<Field>>::begin(range).__i,
                vector::<Field, allocator<Field>>::end(range).__i,
            ) {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(collect_all_fields(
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
                        all_fields
                    ));
                }
            }
        } else {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                all_fields,
                Stack::<string>::peek(values, (*VisitResult::stack_range(result)).begin()),
            );
        }
    }
}

impl CCGenerator {
    pub unsafe fn emit_cc_value(result: *mut VisitResult, values: *const Stack<string>, out: *mut ostream) {
        rt::scoped!(vector<string, allocator<string>>, all_fields = vector::<string, allocator<string>>::new());
        rt::ok!(collect_all_fields(result, values, &raw mut all_fields));
        if vector::<string, allocator<string>>::size(&raw const all_fields) == 1 {
            print_string(out, vector::<string, allocator<string>>::index_mut(&raw mut all_fields, 0));
        } else {
            print_str(out, c"std::make_tuple(".as_ptr());
            print_comma_separated_list_string(out, &raw const all_fields);
            print_str(out, c")".as_ptr());
        }
    }
}
