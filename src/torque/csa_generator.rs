// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/csa-generator.cc, src/torque/csa-generator.h

use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{NULLOPT, OptionalMoveBaseStringStack, optional, optional_2, optional_3};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    add_str, add_str_copy, add_string, add_string_copy, add_string_string, add_string_string_copy, eq, eq_str, string,
};
use crate::lib::vector::{TypeVector, VectorStringVector, vector};
use crate::src::base::iterator::{iterator_range, reversed_vector};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::declarable::{BuiltinKind, ExternMacro};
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
    BitField, ClassType, Field, StructType, Type, VisitResult, is_pointer_size_integral_type, lower_type,
    lowered_slot_count, print_type, project_struct_field,
};
use crate::src::torque::utils::{
    BottomOffset, Stack, print_comma_separated_list_string, report_error_4, report_error_type, report_error_with_arg,
    string_literal_quote,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::torque::types::is32_bit_integral_type};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage: optional_2<BuiltinKind>,
}

rt::derives!(CSAGenerator, base: TorqueCodeGenerator);

impl CSAGenerator {
    #[inline]
    pub unsafe fn destroy(&self) { TorqueCodeGenerator::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, cfg: Ptr<ControlFlowGraph>, out: Ptr<ostream>, linkage: optional_2<BuiltinKind>) {
        TorqueCodeGenerator::construct(self, cfg, out);
        self.m().vptr = Ptr::new(rt::table!(CSA_GENERATOR_VTABLE));
        self.m().linkage = linkage;
    }
}

pub static ARGUMENTS_VARIABLE_STRING: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"arguments".as_ptr()));

pub static CSA_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque12CSAGeneratorE",
        TORQUE_CODE_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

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
    unsafe fn destroy(this: *mut CSAGenerator) { CSAGenerator::destroy(&*this) }
}

pub static CSA_GENERATOR_VTABLE: rt::Const<(rt::VTable<CSAGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CSA_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: CSAGeneratorVtable {
        emit_source_position: |p0, p1, p2| unsafe { (*p0).emit_source_position(p1, p2) },
        emit_instruction: |p0, p1, p2| unsafe { (*p0).emit_instruction(Ptr::new(p1), Ptr::new(p2)) },
        emit_instruction_2: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_push_builtin_pointer_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_3: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_load_reference_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_4: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_store_reference_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_5: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_load_bit_field_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_6: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_store_bit_field_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_7: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_csa_macro_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_8: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_intrinsic_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_9: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_namespace_constant_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_10: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_csa_macro_and_branch_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_11: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_builtin_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_12: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_runtime_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_13: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_call_builtin_pointer_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_14: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_branch_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_15: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_constexpr_branch_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_16: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_goto_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_17: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_goto_external_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_18: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_make_lazy_node_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_19: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_return_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_20: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_print_error_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_21: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_abort_instruction(Ptr::new(p1), Ptr::new(p2))
        },
        emit_instruction_22: |p0, p1, p2| unsafe {
            (*p0).emit_instruction_unsafe_cast_instruction(Ptr::new(p1), Ptr::new(p2))
        },
    },
},));

impl CSAGenerator {
    pub unsafe fn emit_graph(
        &self,
        ret: Ptr<optional<Stack<string>, OptionalMoveBaseStringStack>>,
        parameters: Ptr<Stack<string>>,
    ) {
        let i = BottomOffset { offset: 0 };
        while i.lt(parameters.above_top()) {
            self.set_definition_variable(Ptr::to(&mut DefinitionLocation::parameter(i.offset)), parameters.peek(i));
            i.inc();
        }
        let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        for block in rt::values(range.begin().__i, range.end().__i) {
            if block.is_dead() {
                continue;
            }
            print_str(self.out(), c"  compiler::CodeAssemblerParameterizedLabel<".p());
            let mut first = true;
            // DCHECK_EQ(block->input_types().Size(), block->input_definitions().Size());
            let i = BottomOffset { offset: 0 };
            while i.lt(block.input_types().above_top()) {
                if block.input_definitions().peek(i).is_phi_from_block(block) {
                    if !first {
                        print_str(self.out(), c", ".p());
                    }
                    {
                        rt::temp!(t, string);
                        print_string(self.out(), {
                            rt::ok!((*block.input_types().peek(i)).get_generated_t_node_type_name(t.p()));
                            t.live()
                        });
                    }
                    first = false;
                }
                i.inc();
            }
            {
                rt::temp!(t, string);
                print_str(
                    print_str(
                        print_str(
                            print_string(print_str(self.out(), c"> ".p()), {
                                self.block_name(t.p(), block);
                                t.live()
                            }),
                            c"(&ca_, compiler::CodeAssemblerLabel::".p(),
                        ),
                        if block.is_deferred() { c"kDeferred".p() } else { c"kNonDeferred".p() },
                    ),
                    c");\n".p(),
                );
            }
        }
        self.emit_instruction_goto_instruction(
            Ptr::to(&mut rt::scoped(GotoInstruction::new(self.cfg.start())).0),
            parameters,
        );
        let range_2: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        for block in rt::values(range_2.begin().__i, range_2.end().__i) {
            if self.cfg.end().to_bool() && *(*Ptr::to(&mut self.cfg.end())).deref_move() == block {
                continue;
            }
            if block.is_dead() {
                continue;
            }
            print_str(self.out(), c"\n".p());
            // Redirect the output of non-declarations into a buffer and only output
            // declarations right away.
            rt::local!(out_buffer, stringstream);
            out_buffer.construct();
            let _out_buffer = rt::guard(out_buffer);
            let old_out = self.out;
            self.m().out = out_buffer.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(self.out(), c"  if (".p()), {
                        self.block_name(t.p(), block);
                        t.live()
                    }),
                    c".is_used()) {\n".p(),
                );
            }
            {
                rt::temp!(t, Stack<string>);
                rt::ok!(self.emit_block(t.p(), block));
                t.live();
            }
            print_str(self.out(), c"  }\n".p());
            // All declarations have been printed now, so we can append the buffered
            // output and redirect back to the original output stream.
            self.m().out = old_out;
            {
                rt::temp!(t, string);
                print_string(self.out(), {
                    out_buffer.str(t.p());
                    t.live()
                });
            }
        }
        if self.cfg.end().to_bool() {
            print_str(self.out(), c"\n".p());
            *ret.m() = {
                let mut t = rt::room!(optional_2<Ptr<Block>>);
                rt::temp!(t_2, Stack<string>);
                optional::<Stack<string>, OptionalMoveBaseStringStack>::from_value_stack({
                    rt::ok!(
                        self.emit_block(
                            t_2.p(),
                            *(*{
                                t = self.cfg.end();
                                t.p()
                            })
                            .deref_move()
                        )
                    );
                    t_2.live()
                })
            };
            return;
        }
        *ret.m() = optional::from_nullopt_t(NULLOPT);
    }

    pub unsafe fn emit_block(&self, ret: Ptr<Stack<string>>, block: Ptr<Block>) {
        *ret.m() = Stack::new();
        let _stack = rt::guard(ret);
        rt::local!(phi_names, stringstream);
        phi_names.construct();
        let _phi_names = rt::guard(phi_names);
        let i = BottomOffset { offset: 0 };
        while i.lt(block.input_types().above_top()) {
            let def: Ptr<DefinitionLocation> = block.input_definitions().peek(i);
            {
                rt::temp!(t, string);
                ret.push({
                    self.definition_to_variable(t.p(), def);
                    t.live()
                });
            }
            if def.is_phi_from_block(block) {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.decls(), c"  TNode<".p()), {
                                    rt::ok!((*block.input_types().peek(i)).get_generated_t_node_type_name(t.p()));
                                    t.live()
                                }),
                                c"> ".p(),
                            ),
                            ret.top(),
                        ),
                        c";\n".p(),
                    );
                }
                print_string(
                    print_str(phi_names.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c", &".p()),
                    ret.top(),
                );
            }
            i.inc();
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_string(print_str(self.out(), c"    ca_.Bind(&".p()), {
                        self.block_name(t.p(), block);
                        t.live()
                    }),
                    {
                        phi_names.str(t_2.p());
                        t_2.live()
                    },
                ),
                c");\n".p(),
            );
        }
        let range: Ptr<vector<Instruction, allocator<Instruction>>> = block.instructions();
        for instruction in rt::each(range.begin().__i, range.end().__i) {
            rt::ok!(TorqueCodeGenerator::emit_instruction_instruction(self, instruction, ret));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn emit_source_position(&self, pos: SourcePosition, always_emit: bool) {
        rt::local!(file, string);
        SourceFileMap::absolute_path(file, pos.source);
        let _file = rt::guard(file);
        if always_emit || !self.previous_position.compare_start_ignore_column(pos.p()) {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            print_str(
                print_str(print_string(print_str(self.out(), c"    ca_.SetSourcePosition(\"".p()), file), c"\", ".p())
                    .shl_i32(pos.start.line.wrapping_add(1)),
                c");\n".p(),
            );
            self.m().previous_position = pos;
        }
    }

    pub unsafe fn emit_instruction(&self, instruction: Ptr<PushUninitializedInstruction>, stack: Ptr<Stack<string>>) {
        // TODO(turbofan): This can trigger an error in CSA if it is used. Instead, we
        // should prevent usage of uninitialized in the type system. This
        // requires "if constexpr" being evaluated at Torque time.
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                str_.p(),
                {
                    add_str(t_2.p(), c"ca_.Uninitialized<".p(), {
                        rt::ok!(instruction.type_.get_generated_t_node_type_name(t.p()));
                        t.live()
                    });
                    t_2.live()
                },
                c">()".p(),
            );
        }
        let _str = rt::guard(str_.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(str_.p())).0));
        self.set_definition_variable(Ptr::to(&mut instruction.get_value_definition()), str_.p());
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        &self,
        instruction: Ptr<PushBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string(
                str_.p(),
                {
                    add_str_copy(
                        t.p(),
                        c"ca_.UncheckedCast<BuiltinPtr>(ca_.SmiConstant(Builtin::k".p(),
                        instruction.external_name.p(),
                    );
                    t.live()
                },
                c"))".p(),
            );
        }
        let _str = rt::guard(str_.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(str_.p())).0));
        self.set_definition_variable(Ptr::to(&mut instruction.get_value_definition()), str_.p());
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        &self,
        instruction: Ptr<NamespaceConstantInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let type_: Ptr<Type> = instruction.constant.type_();
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < lowered.size() {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                results.push_back_move_3({
                    self.definition_to_variable(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
            stack.push(Ptr::to(&mut rt::scoped(string::new_copy(results.back_mut())).0));
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(self.decls(), c"  TNode<".p()), {
                                rt::ok!((*lowered.index(i)).get_generated_t_node_type_name(t.p()));
                                t.live()
                            }),
                            c"> ".p(),
                        ),
                        stack.top(),
                    ),
                    c";\n".p(),
                );
            }
            i += 1;
        }
        print_str(self.out(), c"    ".p());
        if type_.struct_supertype().to_bool() {
            print_str(self.out(), c"std::tie(".p());
            print_comma_separated_list_string(self.out(), results.p());
            print_str(self.out(), c") = ".p());
        } else if results.size() == 1 {
            print_str(print_string(self.out(), results.index_mut(0)), c" = ".p());
        }
        print_str(print_string(self.out(), instruction.constant.external_name()), c"(state_)".p());
        if type_.struct_supertype().to_bool() {
            print_str(self.out(), c".Flatten();\n".p());
        } else {
            print_str(self.out(), c";\n".p());
        }
    }

    pub unsafe fn process_arguments_common(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        parameter_types: Ptr<TypeVector>,
        constexpr_arguments: Ptr<vector<string, allocator<string>>>,
        stack: Ptr<Stack<string>>,
    ) {
        *ret.m() = vector::new();
        let _args = rt::guard(ret);
        let range: iterator_range<reverse_iterator<__wrap_iter<Ptr<Ptr<Type>>>>> = reversed_vector(parameter_types);
        let begin: reverse_iterator<__wrap_iter<Ptr<Ptr<Type>>>> = range.begin_2();
        let end: reverse_iterator<__wrap_iter<Ptr<Ptr<Type>>>> = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let type_ = *begin.deref();
            if type_.dyn_is_constexpr() {
                ret.push_back_move_3(constexpr_arguments.back_mut());
                constexpr_arguments.pop_back_2();
            } else {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                let slot_count: usize = rt::ok!(lowered_slot_count(type_));
                rt::local!(arg, VisitResult);
                arg.construct_with_stack_range(type_, stack.top_range(slot_count));
                let _arg = rt::guard(arg);
                {
                    rt::temp!(t, VisitResult);
                    rt::ok!(Self::emit_csa_value(
                        {
                            t.p().construct_copy(arg);
                            t.live()
                        },
                        stack,
                        s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast()
                    ));
                }
                {
                    rt::temp!(t, string);
                    ret.push_back_move_3({
                        s.str(t.p());
                        t.live()
                    });
                }
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    stack.pop_many(t.p(), slot_count);
                    t.live();
                }
            }
            begin.inc();
        }
        reverse_ptr___wrap_iter::<string>(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_args);
    }

    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        &self,
        instruction: Ptr<CallIntrinsicInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(instruction.intrinsic.signature().parameter_types.types.p())
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments_common(
            args,
            parameter_types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        let _pre_call_stack = rt::scoped(Stack::<string>::new_copy_string(stack));
        let return_type = instruction.intrinsic.signature().return_type;
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < lowered.size() {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                results.push_back_move_3({
                    self.definition_to_variable(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
            stack.push(Ptr::to(&mut rt::scoped(string::new_copy(results.back_mut())).0));
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(self.decls(), c"  TNode<".p()), {
                                rt::ok!((*lowered.index(i)).get_generated_t_node_type_name(t.p()));
                                t.live()
                            }),
                            c"> ".p(),
                        ),
                        stack.top(),
                    ),
                    c";\n".p(),
                );
            }
            i += 1;
        }
        print_str(self.out(), c"    ".p());
        if return_type.struct_supertype().to_bool() {
            print_str(self.out(), c"std::tie(".p());
            print_comma_separated_list_string(self.out(), results.p());
            print_str(self.out(), c") = ".p());
        } else if results.size() == 1 {
            print_str(print_string(self.out(), results.index_mut(0)), c" = ".p());
        }
        if eq_str(instruction.intrinsic.external_name(), c"%RawDownCast".p()) {
            if parameter_types.size() != 1 {
                {
                    report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                        b"%RawDownCast must take a single parameter\0",
                    )));
                    return rt::nothing();
                };
            }
            let original_type = *parameter_types.index_mut(0);
            let is_subtype = return_type.dyn_is_subtype_of(original_type)
                || (original_type == rt::ok!(TypeOracle::get_uninitialized_heap_object_type())
                    && return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_heap_object_type())));
            if !is_subtype {
                {
                    report_error_type::<21, _, 22>(
                        Ptr::new(rt::literal(b"%RawDownCast error: \0")),
                        return_type,
                        Ptr::new(rt::literal(b" is not a subtype of \0")),
                        original_type,
                    );
                    return rt::nothing();
                };
            }
            if {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                !original_type.struct_supertype().to_bool()
                    && !eq(
                        {
                            rt::ok!(return_type.get_generated_t_node_type_name(t.p()));
                            t.live()
                        },
                        {
                            rt::ok!(original_type.get_generated_t_node_type_name(t_2.p()));
                            t_2.live()
                        },
                    )
            } {
                if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                    print_str(self.out(), c"TORQUE_CAST".p());
                } else {
                    {
                        rt::temp!(t, string);
                        print_str(
                            print_string(print_str(self.out(), c"ca_.UncheckedCast<".p()), {
                                rt::ok!(return_type.get_generated_t_node_type_name(t.p()));
                                t.live()
                            }),
                            c">".p(),
                        );
                    }
                }
            }
        } else if eq_str(instruction.intrinsic.external_name(), c"%GetClassMapConstant".p()) {
            if !parameter_types.empty() {
                {
                    report_error_with_arg::<Ptr<[i8; 46]>, [i8; 46]>(Ptr::new(rt::literal(
                        b"%GetClassMapConstant must not take parameters\0",
                    )));
                    return rt::nothing();
                };
            }
            if instruction.specialization_types.size() != 1 {
                {
                    report_error_with_arg::<Ptr<[i8; 74]>, [i8; 74]>(Ptr::new(rt::literal(
                        b"%GetClassMapConstant must take a single class as specialization parameter\0",
                    )));
                    return rt::nothing();
                };
            }
            let class_type: Ptr<ClassType> =
                ClassType::dynamic_cast((*instruction.specialization_types.index(0)).cast());
            if class_type.is_null() {
                {
                    report_error_with_arg::<Ptr<[i8; 54]>, [i8; 54]>(Ptr::new(rt::literal(
                        b"%GetClassMapConstant must take a class type parameter\0",
                    )));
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
                    if !eq(class_type.name(), {
                        rt::ok!(class_type.get_generated_t_node_type_name(t.p()));
                        t.live()
                    }) {
                        string::with_value(c"void".p(), rt::zeroed!(allocator<i8>))
                    } else {
                        string::new_copy(class_type.name())
                    }
                }
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_string(self.out(), {
                    add_string(
                        t_3.p(),
                        {
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    *t.p().m() = string::with_value(
                                        c"CodeStubAssembler(state_).GetClassMapConstant<".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                },
                                class_name.p(),
                            );
                            t_2.live()
                        },
                        c">".p(),
                    );
                    t_3.live()
                });
            }
        } else if eq_str(instruction.intrinsic.external_name(), c"%FromConstexpr".p()) {
            if parameter_types.size() != 1 || !(*parameter_types.index_mut(0)).dyn_is_constexpr() {
                {
                    report_error_with_arg::<Ptr<[i8; 64]>, [i8; 64]>(Ptr::new(rt::literal(
                        b"%FromConstexpr must take a single parameter with constexpr type\0",
                    )));
                    return rt::nothing();
                };
            }
            if return_type.dyn_is_constexpr() {
                {
                    report_error_with_arg::<Ptr<[i8; 48]>, [i8; 48]>(Ptr::new(rt::literal(
                        b"%FromConstexpr must return a non-constexpr type\0",
                    )));
                    return rt::nothing();
                };
            }
            if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
                print_str(self.out(), c"ca_.SmiConstant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_number_type())) {
                print_str(self.out(), c"ca_.NumberConstant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_string_type())) {
                print_str(self.out(), c"ca_.StringConstant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_object_type())) {
                {
                    report_error_with_arg::<Ptr<[i8; 84]>, [i8; 84]>(Ptr::new(rt::literal(
                        b"%FromConstexpr cannot cast to subclass of HeapObject unless it's a String or Number\0",
                    )));
                    return rt::nothing();
                };
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int_ptr_type())) {
                print_str(self.out(), c"ca_.IntPtrConstant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint_ptr_type())) {
                print_str(self.out(), c"ca_.UintPtrConstant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int32_type())) {
                print_str(self.out(), c"ca_.Int32Constant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint8_type())) {
                print_str(self.out(), c"TNode<Uint8T>::UncheckedCast(ca_.Uint32Constant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint32_type())) {
                print_str(self.out(), c"ca_.Uint32Constant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_int64_type())) {
                print_str(self.out(), c"ca_.Int64Constant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint64_type())) {
                print_str(self.out(), c"ca_.Uint64Constant".p());
            } else if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_bool_type())) {
                print_str(self.out(), c"ca_.BoolConstant".p());
            } else {
                rt::local!(s, stringstream);
                s.construct();
                let _s = rt::guard(s);
                rt::ok!(print_type(
                    print_str(
                        s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        c"%FromConstexpr does not support return type ".p()
                    ),
                    return_type
                ));
                {
                    rt::temp!(t, string);
                    {
                        report_error_with_arg::<string, string>({
                            s.str(t.p());
                            t.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            // Wrap the raw constexpr value in a static_cast to ensure that
            // enums get properly casted to their backing integral value.
            print_str(self.out(), c"(CastToUnderlyingTypeIfEnum".p());
        } else {
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        add_str_copy(
                            t.p(),
                            c"no built in intrinsic with name ".p(),
                            instruction.intrinsic.external_name(),
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        print_str(self.out(), c"(".p());
        print_comma_separated_list_string(self.out(), args);
        if eq_str(instruction.intrinsic.external_name(), c"%FromConstexpr".p()) {
            print_str(self.out(), c")".p());
            if return_type.dyn_is_subtype_of(rt::ok!(TypeOracle::get_uint8_type())) {
                print_str(self.out(), c")".p());
            }
        }
        if return_type.struct_supertype().to_bool() {
            print_str(self.out(), c").Flatten();\n".p());
        } else {
            print_str(self.out(), c");\n".p());
        }
    }

    pub unsafe fn emit_instruction_call_csa_macro_instruction(
        &self,
        instruction: Ptr<CallCsaMacroInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(instruction.macro_.signature().parameter_types.types.p())
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments_common(
            args,
            parameter_types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let return_type = instruction.macro_.signature().return_type;
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < lowered.size() {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                results.push_back_move_3({
                    self.definition_to_variable(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
            stack.push(Ptr::to(&mut rt::scoped(string::new_copy(results.back_mut())).0));
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(self.decls(), c"  TNode<".p()), {
                                rt::ok!((*lowered.index(i)).get_generated_t_node_type_name(t.p()));
                                t.live()
                            }),
                            c"> ".p(),
                        ),
                        stack.top(),
                    ),
                    c";\n".p(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        print_str(self.out(), c"    ".p());
        let needs_flattening: bool = return_type.struct_supertype().has_value();
        if needs_flattening {
            print_str(self.out(), c"std::tie(".p());
            print_comma_separated_list_string(self.out(), results.p());
            print_str(self.out(), c") = ".p());
        } else if results.size() == 1 {
            print_str(print_string(self.out(), results.index_mut(0)), c" = ".p());
            // DCHECK_EQ(0, results.size());
        }
        let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(instruction.macro_.cast());
        if !extern_macro.is_null() {
            print_str(print_string(self.out(), extern_macro.external_assembler_name()), c"(state_).".p());
        } else {
            args.insert_string(
                __wrap_iter::from_ptr(args.begin_mut()),
                Ptr::to(&mut rt::scoped(string::with_value(c"state_".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        print_str(print_string(self.out(), instruction.macro_.external_name()), c"(".p());
        print_comma_separated_list_string(self.out(), args);
        if needs_flattening {
            print_str(self.out(), c").Flatten();\n".p());
        } else {
            print_str(self.out(), c");\n".p());
        }
        self.post_callable_exception_preparation(
            catch_name,
            return_type,
            instruction.catch_block,
            pre_call_stack.p(),
            Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
        );
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        &self,
        instruction: Ptr<CallCsaMacroAndBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(instruction.macro_.signature().parameter_types.types.p())
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments_common(
            args,
            parameter_types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        rt::scoped!(vector<string, allocator<string>>, results = vector::<string, allocator<string>>::new());
        let return_type = instruction.macro_.signature().return_type;
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            rt::local!(lowered, TypeVector);
            rt::ok!(lower_type(lowered, return_type));
            let _lowered = rt::guard(lowered);
            let mut i: usize = 0;
            while i < lowered.size() {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    results.push_back_move_3({
                        self.definition_to_variable(t_2.p(), {
                            t = instruction.get_value_definition(i);
                            t.p()
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.decls(), c"  TNode<".p()), {
                                    rt::ok!((*lowered.index(i)).get_generated_t_node_type_name(t.p()));
                                    t.live()
                                }),
                                c"> ".p(),
                            ),
                            results.back_mut(),
                        ),
                        c";\n".p(),
                    );
                }
                i += 1;
            }
        }
        rt::scoped!(vector<string, allocator<string>>, label_names = vector::<string, allocator<string>>::new());
        rt::scoped!(VectorStringVector, var_names = VectorStringVector::new());
        let labels = instruction.macro_.signature().labels.p();
        // DCHECK_EQ(labels.size(), instruction.label_blocks.size());
        let mut i: usize = 0;
        while i < labels.size() {
            {
                rt::scoped!(TypeVector, label_parameters = TypeVector::new_copy_2(labels.index(i).types.p()));
                {
                    rt::temp!(t, string);
                    label_names.push_back_move_3({
                        self.fresh_label_name(t.p());
                        t.live()
                    });
                }
                var_names.push_back_move_3(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
                let mut j: usize = 0;
                while j < label_parameters.size() {
                    {
                        rt::temp!(t, string);
                        var_names.index_mut(i).push_back_move_3({
                            self.fresh_node_name(t.p());
                            t.live()
                        });
                    }
                    let def: DefinitionLocation = rt::ok!(instruction.get_label_value_definition(i, j));
                    {
                        rt::temp!(t, string);
                        self.set_definition_variable(def.p(), {
                            add_string_copy(t.p(), var_names.index_mut(i).back_mut(), c".value()".p());
                            t.live()
                        });
                    }
                    {
                        rt::temp!(t, string);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(self.decls(), c"    compiler::TypedCodeAssemblerVariable<".p()),
                                        {
                                            rt::ok!(
                                                (*label_parameters.index_mut(j)).get_generated_t_node_type_name(t.p())
                                            );
                                            t.live()
                                        },
                                    ),
                                    c"> ".p(),
                                ),
                                var_names.index_mut(i).index_mut(j),
                            ),
                            c"(&ca_);\n".p(),
                        );
                    }
                    j += 1;
                }
                print_str(
                    print_string(
                        print_str(self.out(), c"    compiler::CodeAssemblerLabel ".p()),
                        label_names.index_mut(i),
                    ),
                    c"(&ca_);\n".p(),
                );
            }
            i += 1;
        }
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        print_str(self.out(), c"    ".p());
        if results.size() == 1 {
            print_str(print_string(self.out(), results.index_mut(0)), c" = ".p());
        } else if results.size() > 1 {
            print_str(self.out(), c"std::tie(".p());
            print_comma_separated_list_string(self.out(), results.p());
            print_str(self.out(), c") = ".p());
        }
        let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(instruction.macro_.cast());
        if !extern_macro.is_null() {
            print_str(print_string(self.out(), extern_macro.external_assembler_name()), c"(state_).".p());
        } else {
            args.insert_string(
                __wrap_iter::from_ptr(args.begin_mut()),
                Ptr::to(&mut rt::scoped(string::with_value(c"state_".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        print_str(print_string(self.out(), instruction.macro_.external_name()), c"(".p());
        print_comma_separated_list_string(self.out(), args);
        let mut first: bool = args.empty();
        let mut i: usize = 0;
        while i < label_names.size() {
            if !first {
                print_str(self.out(), c", ".p());
            }
            print_string(print_str(self.out(), c"&".p()), label_names.index_mut(i));
            first = false;
            let mut j: usize = 0;
            while j < var_names.index_mut(i).size() {
                print_string(print_str(self.out(), c", &".p()), var_names.index_mut(i).index_mut(j));
                j += 1;
            }
            i += 1;
        }
        if return_type.struct_supertype().to_bool() {
            print_str(self.out(), c").Flatten();\n".p());
        } else {
            print_str(self.out(), c");\n".p());
        }
        self.post_callable_exception_preparation(
            catch_name,
            return_type,
            instruction.catch_block,
            pre_call_stack.p(),
            Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
        );
        if instruction.return_continuation.to_bool() {
            {
                rt::temp!(t, string);
                print_string(print_str(self.out(), c"    ca_.Goto(&".p()), {
                    self.block_name(t.p(), *instruction.return_continuation.deref());
                    t.live()
                });
            }
            // DCHECK_EQ(stack->Size() + results.size(), (*instruction.return_continuation)->input_definitions().Size());
            let input_definitions: Ptr<Stack<DefinitionLocation>> =
                (*instruction.return_continuation.deref()).input_definitions();
            let mut i = BottomOffset { offset: 0 };
            while i.lt(input_definitions.above_top()) {
                if input_definitions.peek(i).is_phi_from_block(*instruction.return_continuation.deref()) {
                    print_string(
                        print_str(self.out(), c", ".p()),
                        if i.lt(stack.above_top()) { stack.peek(i) } else { results.index_mut(i.offset) },
                    );
                }
                i.inc();
            }
            print_str(self.out(), c");\n".p());
        }
        let mut l: usize = 0;
        while l < label_names.size() {
            print_str(
                print_string(print_str(self.out(), c"    if (".p()), label_names.index_mut(l)),
                c".is_used()) {\n".p(),
            );
            print_str(
                print_string(print_str(self.out(), c"      ca_.Bind(&".p()), label_names.index_mut(l)),
                c");\n".p(),
            );
            {
                rt::temp!(t, string);
                print_string(print_str(self.out(), c"      ca_.Goto(&".p()), {
                    self.block_name(t.p(), *instruction.label_blocks.index(l));
                    t.live()
                });
            }
            // DCHECK_EQ(stack->Size() + var_names[l].size(), instruction.label_blocks[l]->input_definitions().Size());
            let label_definitions: Ptr<Stack<DefinitionLocation>> =
                (*instruction.label_blocks.index(l)).input_definitions();
            let mut i = BottomOffset { offset: 0 };
            while i.lt(stack.above_top()) {
                if label_definitions.peek(i).is_phi_from_block(*instruction.label_blocks.index(l)) {
                    print_string(print_str(self.out(), c", ".p()), stack.peek(i));
                }
                i.inc();
            }
            let mut k: usize = 0;
            while k < var_names.index_mut(l).size() {
                if label_definitions.peek(i).is_phi_from_block(*instruction.label_blocks.index(l)) {
                    print_str(
                        print_string(print_str(self.out(), c", ".p()), var_names.index_mut(l).index_mut(k)),
                        c".value()".p(),
                    );
                }
                k += 1;
                i.inc();
            }
            print_str(self.out(), c");\n".p());
            print_str(self.out(), c"    }\n".p());
            l += 1;
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        &self,
        instruction: Ptr<MakeLazyNodeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            TypeVector,
            parameter_types = TypeVector::new_copy_2(instruction.macro_.signature().parameter_types.types.p())
        );
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments_common(
            args,
            parameter_types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        let mut result_name = rt::room!(string);
        self.definition_to_variable(result_name.p(), Ptr::to(&mut instruction.get_value_definition()));
        let _result_name = rt::guard(result_name.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result_name.p())).0));
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.decls(), c"  ".p()), {
                            rt::ok!(instruction.result_type.get_generated_type_name(t.p()));
                            t.live()
                        }),
                        c" ".p(),
                    ),
                    result_name.p(),
                ),
                c";\n".p(),
            );
        }
        // We assume here that the CodeAssemblerState will outlive any usage of
        // the generated std::function that binds it. Likewise, copies of TNode values
        // are only valid during generation of the current builtin.
        print_str(print_string(print_str(self.out(), c"    ".p()), result_name.p()), c" = [=] () { return ".p());
        let mut first = true;
        let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(instruction.macro_.cast());
        if !extern_macro.is_null() {
            print_str(
                print_string(
                    print_str(print_string(self.out(), extern_macro.external_assembler_name()), c"(state_).".p()),
                    extern_macro.external_name(),
                ),
                c"(".p(),
            );
        } else {
            print_str(print_string(self.out(), instruction.macro_.external_name()), c"(state_".p());
            first = false;
        }
        if !args.empty() {
            if !first {
                print_str(self.out(), c", ".p());
            }
            print_comma_separated_list_string(self.out(), args);
        }
        print_str(self.out(), c"); };\n".p());
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        &self,
        instruction: Ptr<CallBuiltinInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        stack.pop_many(arguments.p(), instruction.argc);
        let _arguments = rt::guard(arguments.p());
        rt::local!(result_types, TypeVector);
        rt::ok!(lower_type(result_types, instruction.builtin.signature().return_type));
        let _result_types = rt::guard(result_types);
        if instruction.is_tailcall {
            if instruction.builtin.is_java_script() {
                print_string(
                    print_str(self.out(), c"   CodeStubAssembler(state_).TailCallJSBuiltin(Builtin::k".p()),
                    instruction.builtin.external_name(),
                );
            } else {
                print_string(
                    print_str(self.out(), c"   CodeStubAssembler(state_).TailCallBuiltin(Builtin::k".p()),
                    instruction.builtin.external_name(),
                );
            }
            if !rt::ok!(instruction.builtin.signature().has_context_parameter()) {
                // Add dummy context parameter to satisfy the TailCallBuiltin signature.
                print_str(self.out(), c", TNode<Object>()".p());
            }
            for argument in rt::each(arguments.begin_mut().__i, arguments.end_mut().__i) {
                print_string(print_str(self.out(), c", ".p()), argument);
            }
            print_str(self.out(), c");\n".p());
        } else {
            rt::scoped!(vector<string, allocator<string>>, result_names = vector::<string, allocator<string>>::with_n_3(result_types.size()));
            let mut i: usize = 0;
            while i < result_types.size() {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    self.definition_to_variable(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    let a = t_2.live();
                    result_names.index_mut(i).assign_move(a);
                }
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.decls(), c"  TNode<".p()), {
                                    rt::ok!((*result_types.index_mut(i)).get_generated_t_node_type_name(t.p()));
                                    t.live()
                                }),
                                c"> ".p(),
                            ),
                            result_names.index_mut(i),
                        ),
                        c";\n".p(),
                    );
                }
                i += 1;
            }
            rt::scoped!(string, lhs_name = string::new());
            rt::scoped!(string, lhs_type = string::new());
            match result_types.size() {
                0 => {
                    // If a builtin call is annotated to never return, it has 0 return
                    // types (defining true void builtins is not allowed).
                }
                1 => {
                    lhs_name.assign_str_str_2(result_names.index_mut(0));
                    {
                        rt::temp!(t, string);
                        lhs_type.assign_move({
                            rt::ok!((*result_types.index_mut(0)).get_generated_t_node_type_name(t.p()));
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
                        lhs_name.assign_move({
                            add_string_string_copy(
                                t_2.p(),
                                {
                                    add_string_copy(t.p(), result_names.index_mut(0), c"_and_".p());
                                    t.live()
                                },
                                result_names.index_mut(1),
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
                        lhs_type.assign_move({
                            add_string(
                                t_6.p(),
                                {
                                    add_string_string(
                                        t_5.p(),
                                        {
                                            add_string(
                                                t_3.p(),
                                                {
                                                    add_str(t_2.p(), c"PairT<".p(), {
                                                        rt::ok!(
                                                            (*result_types.index_mut(0))
                                                                .get_generated_t_node_type_name(t.p())
                                                        );
                                                        t.live()
                                                    });
                                                    t_2.live()
                                                },
                                                c", ".p(),
                                            );
                                            t_3.live()
                                        },
                                        {
                                            rt::ok!(
                                                (*result_types.index_mut(1)).get_generated_t_node_type_name(t_4.p())
                                            );
                                            t_4.live()
                                        },
                                    );
                                    t_5.live()
                                },
                                c">".p(),
                            );
                            t_6.live()
                        });
                    }
                    print_str(
                        print_string(
                            print_str(print_string(print_str(self.decls(), c"  TNode<".p()), lhs_type.p()), c"> ".p()),
                            lhs_name.p(),
                        ),
                        c";\n".p(),
                    );
                }
                _ => {
                    {
                        report_error_4::<usize, 66, usize>(
                            Ptr::new(rt::literal(
                                b"Torque can only call builtins that return one or two values, not \0",
                            )),
                            Ptr::to(&mut result_types.size()),
                        );
                        return rt::nothing();
                    };
                }
            }
            rt::local!(catch_name, string);
            self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
            for name in rt::each(result_names.begin_mut().__i, result_names.end_mut().__i) {
                stack.push(Ptr::to(&mut rt::scoped(string::new_copy(name)).0));
            }
            // Currently we don't support calling javascript builtins directly. If ever
            // needed, supporting that should be as easy as generating a call to
            // CodeStubAssembler::call_js_builtin here though.
            rt::dcheck!(!instruction.builtin.is_java_script());
            if result_types.empty() {
                print_string(
                    print_str(self.out(), c"ca_.CallBuiltinVoid(Builtin::k".p()),
                    instruction.builtin.external_name(),
                );
            } else {
                print_str(print_string(print_str(self.out(), c"    ".p()), lhs_name.p()), c" = ".p());
                print_string(
                    print_str(
                        print_string(print_str(self.out(), c"ca_.CallBuiltin<".p()), lhs_type.p()),
                        c">(Builtin::k".p(),
                    ),
                    instruction.builtin.external_name(),
                );
            }
            if !rt::ok!(instruction.builtin.signature().has_context_parameter()) {
                // Add dummy context parameter to satisfy the CallBuiltin signature.
                print_str(self.out(), c", TNode<Object>()".p());
            }
            for argument in rt::each(arguments.begin_mut().__i, arguments.end_mut().__i) {
                print_string(print_str(self.out(), c", ".p()), argument);
            }
            print_str(self.out(), c");\n".p());
            if result_types.size() > 1 {
                let mut i: usize = 0;
                while i < result_types.size() {
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    print_string(print_str(self.out(), c"    ".p()), result_names.index_mut(i)),
                                    c" = ca_.Projection<".p(),
                                )
                                .shl_usize(i),
                                c">(".p(),
                            ),
                            lhs_name.p(),
                        ),
                        c");\n".p(),
                    );
                    i += 1;
                }
            }
            self.post_callable_exception_preparation(
                catch_name,
                if result_types.empty() { rt::ok!(TypeOracle::get_void_type()) } else { *result_types.index_mut(0) },
                instruction.catch_block,
                pre_call_stack.p(),
                Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
            );
        }
    }

    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        &self,
        instruction: Ptr<CallBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        stack.pop_many(arguments.p(), instruction.argc);
        let _arguments = rt::guard(arguments.p());
        let mut function = rt::room!(string);
        stack.pop_string(function.p());
        let _function = rt::guard(function.p());
        rt::local!(result_types, TypeVector);
        rt::ok!(lower_type(result_types, instruction.type_.return_type()));
        let _result_types = rt::guard(result_types);
        if result_types.size() != 1 {
            {
                report_error_with_arg::<Ptr<[i8; 38]>, [i8; 38]>(Ptr::new(rt::literal(
                    b"builtins must have exactly one result\0",
                )));
                return rt::nothing();
            };
        }
        if instruction.is_tailcall {
            {
                report_error_with_arg::<Ptr<[i8; 49]>, [i8; 49]>(Ptr::new(rt::literal(
                    b"tail-calls to builtin pointers are not supported\0",
                )));
                return rt::nothing();
            };
        }
        rt::dcheck!(1 == instruction.get_value_definition_count());
        {
            let mut t = rt::room!(DefinitionLocation);
            rt::temp!(t_2, string);
            stack.push({
                self.definition_to_variable(t_2.p(), {
                    t = instruction.get_value_definition(0);
                    t.p()
                });
                t_2.live()
            });
        }
        rt::local!(generated_type, string);
        rt::ok!((*result_types.index_mut(0)).get_generated_t_node_type_name(generated_type));
        let _generated_type = rt::guard(generated_type);
        print_str(
            print_string(
                print_str(print_string(print_str(self.decls(), c"  TNode<".p()), generated_type), c"> ".p()),
                stack.top(),
            ),
            c";\n".p(),
        );
        print_str(print_string(self.out(), stack.top()), c" = ".p());
        if !eq_str(generated_type, c"Object".p()) {
            print_str(self.out(), c"TORQUE_CAST(".p());
        }
        print_string(print_str(print_str(self.out(), c"CodeStubAssembler(state_).CallBuiltinPointer(Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType(".p()).shl_usize(instruction.type_.function_pointer_type_id()), c")), ".p()), function.p());
        if !rt::ok!(instruction.type_.has_context_parameter()) {
            // Add dummy context parameter to satisfy the CallBuiltinPointer signature.
            print_str(self.out(), c", TNode<Object>()".p());
        }
        for argument in rt::each(arguments.begin_mut().__i, arguments.end_mut().__i) {
            print_string(print_str(self.out(), c", ".p()), argument);
        }
        print_str(self.out(), c")".p());
        if !eq_str(generated_type, c"Object".p()) {
            print_str(self.out(), c")".p());
        }
        print_str(self.out(), c";\n".p());
    }

    pub unsafe fn pre_callable_exception_preparation(&self, ret: Ptr<string>, catch_block: optional_2<Ptr<Block>>) {
        *ret.m() = string::new();
        let _catch_name = rt::guard(ret);
        if catch_block.to_bool() {
            {
                rt::temp!(t, string);
                ret.assign_move({
                    self.fresh_catch_name(t.p());
                    t.live()
                });
            }
            print_str(
                print_string(print_str(self.out(), c"    compiler::CodeAssemblerExceptionHandlerLabel ".p()), ret),
                c"__label(&ca_, compiler::CodeAssemblerLabel::kDeferred);\n".p(),
            );
            print_str(
                print_string(print_str(self.out(), c"    { compiler::ScopedExceptionHandler s(&ca_, &".p()), ret),
                c"__label);\n".p(),
            );
        }
        core::mem::forget(_catch_name);
    }

    pub unsafe fn post_callable_exception_preparation(
        &self,
        catch_name: Ptr<string>,
        return_type: Ptr<Type>,
        catch_block: optional_2<Ptr<Block>>,
        stack: Ptr<Stack<string>>,
        exception_object_definition: Ptr<optional_3<DefinitionLocation>>,
    ) {
        if catch_block.to_bool() {
            // DCHECK(exception_object_definition);
            let mut block_name = rt::room!(string);
            self.block_name(block_name.p(), *catch_block.deref_mut());
            let _block_name = rt::guard(block_name.p());
            print_str(self.out(), c"    }\n".p());
            print_str(print_string(print_str(self.out(), c"    if (".p()), catch_name), c"__label.is_used()) {\n".p());
            print_str(
                print_string(print_str(self.out(), c"      compiler::CodeAssemblerLabel ".p()), catch_name),
                c"_skip(&ca_);\n".p(),
            );
            if !return_type.is_never() {
                print_str(print_string(print_str(self.out(), c"      ca_.Goto(&".p()), catch_name), c"_skip);\n".p());
            }
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(self.decls(), c"      TNode<JSAny> ".p()), {
                        self.definition_to_variable(t.p(), (*exception_object_definition).deref_2());
                        t.live()
                    }),
                    c";\n".p(),
                );
            }
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(self.out(), c"      ca_.Bind(&".p()), catch_name),
                            c"__label, &".p(),
                        ),
                        {
                            self.definition_to_variable(t.p(), (*exception_object_definition).deref_2());
                            t.live()
                        },
                    ),
                    c");\n".p(),
                );
            }
            print_string(print_str(self.out(), c"      ca_.Goto(&".p()), block_name.p());
            // DCHECK_EQ(stack->Size() + 1, (*catch_block)->input_definitions().Size());
            let input_definitions: Ptr<Stack<DefinitionLocation>> = (*catch_block.deref_mut()).input_definitions();
            let i = BottomOffset { offset: 0 };
            while i.lt(input_definitions.above_top()) {
                if input_definitions.peek(i).is_phi_from_block(*catch_block.deref_mut()) {
                    if i.lt(stack.above_top()) {
                        print_string(print_str(self.out(), c", ".p()), stack.peek(i));
                    } else {
                        // DCHECK_EQ(i, stack->above_top());
                        {
                            rt::temp!(t, string);
                            print_string(print_str(self.out(), c", ".p()), {
                                self.definition_to_variable(t.p(), (*exception_object_definition).deref_2());
                                t.live()
                            });
                        }
                    }
                }
                i.inc();
            }
            print_str(self.out(), c");\n".p());
            if !return_type.is_never() {
                print_str(print_string(print_str(self.out(), c"      ca_.Bind(&".p()), catch_name), c"_skip);\n".p());
            }
            print_str(self.out(), c"    }\n".p());
        }
    }

    pub unsafe fn emit_instruction_call_runtime_instruction(
        &self,
        instruction: Ptr<CallRuntimeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        stack.pop_many(arguments.p(), instruction.argc);
        let _arguments = rt::guard(arguments.p());
        let return_type = instruction.runtime_function.signature().return_type;
        rt::scoped!(TypeVector, result_types = TypeVector::new());
        if return_type != rt::ok!(TypeOracle::get_never_type()) {
            {
                rt::temp!(t, TypeVector);
                result_types.assign_move_move_2({
                    rt::ok!(lower_type(t.p(), return_type));
                    t.live()
                });
            }
        }
        if result_types.size() > 1 {
            {
                report_error_with_arg::<Ptr<[i8; 46]>, [i8; 46]>(Ptr::new(rt::literal(
                    b"runtime function must have at most one result\0",
                )));
                return rt::nothing();
            };
        }
        if instruction.is_tailcall {
            print_str(
                print_string(
                    print_str(self.out(), c"    CodeStubAssembler(state_).TailCallRuntime(Runtime::k".p()),
                    instruction.runtime_function.external_name(),
                ),
                c", ".p(),
            );
            print_comma_separated_list_string(self.out(), arguments.p());
            print_str(self.out(), c");\n".p());
        } else {
            rt::scoped!(string, result_name = string::new());
            if result_types.size() == 1 {
                {
                    let mut t = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    result_name.assign_move({
                        self.definition_to_variable(t_2.p(), {
                            t = instruction.get_value_definition(0);
                            t.p()
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.decls(), c"  TNode<".p()), {
                                    rt::ok!((*result_types.index_mut(0)).get_generated_t_node_type_name(t.p()));
                                    t.live()
                                }),
                                c"> ".p(),
                            ),
                            result_name.p(),
                        ),
                        c";\n".p(),
                    );
                }
            }
            rt::local!(catch_name, string);
            self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
            if result_types.size() == 1 {
                rt::local!(generated_type, string);
                rt::ok!((*result_types.index_mut(0)).get_generated_t_node_type_name(generated_type));
                let _generated_type = rt::guard(generated_type);
                stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result_name.p())).0));
                print_str(print_string(print_str(self.out(), c"    ".p()), result_name.p()), c" = ".p());
                if !eq_str(generated_type, c"Object".p()) {
                    print_str(self.out(), c"TORQUE_CAST(".p());
                }
                print_str(
                    print_string(
                        print_str(self.out(), c"CodeStubAssembler(state_).CallRuntime(Runtime::k".p()),
                        instruction.runtime_function.external_name(),
                    ),
                    c", ".p(),
                );
                print_comma_separated_list_string(self.out(), arguments.p());
                print_str(self.out(), c")".p());
                if !eq_str(generated_type, c"Object".p()) {
                    print_str(self.out(), c")".p());
                }
                print_str(self.out(), c"; \n".p());
            } else {
                // DCHECK_EQ(0, result_types.size());
                print_str(
                    print_string(
                        print_str(self.out(), c"    CodeStubAssembler(state_).CallRuntime(Runtime::k".p()),
                        instruction.runtime_function.external_name(),
                    ),
                    c", ".p(),
                );
                print_comma_separated_list_string(self.out(), arguments.p());
                print_str(self.out(), c");\n".p());
                if return_type == rt::ok!(TypeOracle::get_never_type()) {
                    print_str(self.out(), c"    CodeStubAssembler(state_).Unreachable();\n".p());
                    // DCHECK(return_type == TypeOracle::get_void_type());
                }
            }
            self.post_callable_exception_preparation(
                catch_name,
                return_type,
                instruction.catch_block,
                pre_call_stack.p(),
                Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
            );
        }
    }

    pub unsafe fn emit_instruction_branch_instruction(
        &self,
        instruction: Ptr<BranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.out(), c"    ca_.Branch(".p()), {
                            stack.pop_string(t.p());
                            t.live()
                        }),
                        c", &".p(),
                    ),
                    {
                        self.block_name(t_2.p(), instruction.if_true);
                        t_2.live()
                    },
                ),
                c", std::vector<compiler::Node*>{".p(),
            );
        }
        let true_definitions: Ptr<Stack<DefinitionLocation>> = instruction.if_true.input_definitions();
        // DCHECK_EQ(stack->Size(), true_definitions.Size());
        let mut first = true;
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            if true_definitions.peek(i).is_phi_from_block(instruction.if_true) {
                if !first {
                    print_str(self.out(), c", ".p());
                }
                print_string(self.out(), stack.peek(i));
                first = false;
            }
            i.inc();
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(self.out(), c"}, &".p()), {
                    self.block_name(t.p(), instruction.if_false);
                    t.live()
                }),
                c", std::vector<compiler::Node*>{".p(),
            );
        }
        let false_definitions: Ptr<Stack<DefinitionLocation>> = instruction.if_false.input_definitions();
        // DCHECK_EQ(stack->Size(), false_definitions.Size());
        first = true;
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            if false_definitions.peek(i).is_phi_from_block(instruction.if_false) {
                if !first {
                    print_str(self.out(), c", ".p());
                }
                print_string(self.out(), stack.peek(i));
                first = false;
            }
            i.inc();
        }
        print_str(self.out(), c"});\n".p());
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        &self,
        instruction: Ptr<ConstexprBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        print_str(print_string(print_str(self.out(), c"    if ((".p()), instruction.condition.p()), c")) {\n".p());
        {
            rt::temp!(t, string);
            print_string(print_str(self.out(), c"      ca_.Goto(&".p()), {
                self.block_name(t.p(), instruction.if_true);
                t.live()
            });
        }
        let true_definitions: Ptr<Stack<DefinitionLocation>> = instruction.if_true.input_definitions();
        // DCHECK_EQ(stack->Size(), true_definitions.Size());
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            if true_definitions.peek(i).is_phi_from_block(instruction.if_true) {
                print_string(print_str(self.out(), c", ".p()), stack.peek(i));
            }
            i.inc();
        }
        print_str(self.out(), c");\n".p());
        print_str(self.out(), c"    } else {\n".p());
        {
            rt::temp!(t, string);
            print_string(print_str(self.out(), c"      ca_.Goto(&".p()), {
                self.block_name(t.p(), instruction.if_false);
                t.live()
            });
        }
        let false_definitions: Ptr<Stack<DefinitionLocation>> = instruction.if_false.input_definitions();
        // DCHECK_EQ(stack->Size(), false_definitions.Size());
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            if false_definitions.peek(i).is_phi_from_block(instruction.if_false) {
                print_string(print_str(self.out(), c", ".p()), stack.peek(i));
            }
            i.inc();
        }
        print_str(self.out(), c");\n".p());
        print_str(self.out(), c"    }\n".p());
    }

    pub unsafe fn emit_instruction_goto_instruction(
        &self,
        instruction: Ptr<GotoInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            print_string(print_str(self.out(), c"    ca_.Goto(&".p()), {
                self.block_name(t.p(), instruction.destination);
                t.live()
            });
        }
        let destination_definitions: Ptr<Stack<DefinitionLocation>> = instruction.destination.input_definitions();
        // DCHECK_EQ(stack->Size(), destination_definitions.Size());
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            if destination_definitions.peek(i).is_phi_from_block(instruction.destination) {
                print_string(print_str(self.out(), c", ".p()), stack.peek(i));
            }
            i.inc();
        }
        print_str(self.out(), c");\n".p());
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        &self,
        instruction: Ptr<GotoExternalInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let it: reverse_iterator<__wrap_iter<Ptr<string>>> = instruction.variable_names.rbegin();
        while ne_ptr___wrap_iter(it, instruction.variable_names.rend()) {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(print_string(print_str(self.out(), c"    *".p()), it.deref()), c" = ".p()),
                        {
                            stack.pop_string(t.p());
                            t.live()
                        },
                    ),
                    c";\n".p(),
                );
            }
            it.inc();
        }
        print_str(print_string(print_str(self.out(), c"    ca_.Goto(".p()), instruction.destination.p()), c");\n".p());
    }

    pub unsafe fn emit_instruction_return_instruction(
        &self,
        instruction: Ptr<ReturnInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        if matches!(*self.linkage.deref_mut(), BuiltinKind::VarArgsJavaScript) {
            print_str(
                print_str(print_str(self.out(), c"    ".p()), *ARGUMENTS_VARIABLE_STRING.p()),
                c".PopAndReturn(".p(),
            );
        } else {
            print_str(self.out(), c"    CodeStubAssembler(state_).Return(".p());
        }
        let mut values = rt::room!(vector<string, allocator<string>>);
        stack.pop_many(values.p(), instruction.count);
        let _values = rt::guard(values.p());
        print_comma_separated_list_string(self.out(), values.p());
        print_str(self.out(), c");\n".p());
    }

    pub unsafe fn emit_instruction_print_error_instruction(
        &self,
        instruction: Ptr<PrintErrorInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(self.out(), c"    CodeStubAssembler(state_).PrintErr(".p()), {
                    string_literal_quote(t.p(), instruction.message.p());
                    t.live()
                }),
                c");\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_abort_instruction(
        &self,
        instruction: Ptr<AbortInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        match instruction.kind {
            AbortInstructionKind::Unreachable => {
                // DCHECK(instruction.message.empty());
                print_str(self.out(), c"    CodeStubAssembler(state_).Unreachable();\n".p());
            }
            AbortInstructionKind::DebugBreak => {
                // DCHECK(instruction.message.empty());
                print_str(self.out(), c"    CodeStubAssembler(state_).DebugBreak();\n".p());
            }
            AbortInstructionKind::AssertionFailure => {
                rt::local!(file, string);
                string_literal_quote(file, SourceFileMap::path_from_v8_root(instruction.pos.source));
                let _file = rt::guard(file);
                print_str(self.out(), c"    {\n".p());
                print_str(self.out(), c"      auto pos_stack = ca_.GetMacroSourcePositionStack();\n".p());
                print_str(
                    print_str(print_string(print_str(self.out(), c"      pos_stack.push_back({".p()), file), c", ".p())
                        .shl_i32(instruction.pos.start.line.wrapping_add(1)),
                    c"});\n".p(),
                );
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(print_str(self.out(), c"      CodeStubAssembler(state_).FailAssert(".p()), {
                            string_literal_quote(t.p(), instruction.message.p());
                            t.live()
                        }),
                        c", pos_stack);\n".p(),
                    );
                }
                print_str(self.out(), c"    }\n".p());
            }
        }
    }

    pub unsafe fn emit_instruction_unsafe_cast_instruction(
        &self,
        instruction: Ptr<UnsafeCastInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_string(
                str_.p(),
                {
                    add_string_string_copy(
                        t_4.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"ca_.UncheckedCast<".p(), {
                                        rt::ok!(instruction.destination_type.get_generated_t_node_type_name(t.p()));
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c">(".p(),
                            );
                            t_2.live()
                        },
                        stack.top(),
                    );
                    t_4.live()
                },
                c")".p(),
            );
        }
        let _str = rt::guard(str_.p());
        stack.poke_string(stack.above_top().sub(1), Ptr::to(&mut rt::scoped(string::new_copy(str_.p())).0));
        self.set_definition_variable(Ptr::to(&mut instruction.get_value_definition()), str_.p());
    }

    pub unsafe fn emit_instruction_load_reference_instruction(
        &self,
        instruction: Ptr<LoadReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(!instruction.type_.is_builtin_pointer_type(), c"!instruction.type->IsBuiltinPointerType()");
        let mut result_name = rt::room!(string);
        self.definition_to_variable(result_name.p(), Ptr::to(&mut instruction.get_value_definition()));
        let _result_name = rt::guard(result_name.p());
        let mut offset = rt::room!(string);
        stack.pop_string(offset.p());
        let _offset = rt::guard(offset.p());
        let mut object = rt::room!(string);
        stack.pop_string(object.p());
        let _object = rt::guard(object.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result_name.p())).0));
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.decls(), c"  ".p()), {
                            rt::ok!(instruction.type_.get_generated_type_name(t.p()));
                            t.live()
                        }),
                        c" ".p(),
                    ),
                    result_name.p(),
                ),
                c";\n".p(),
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
                                        print_string(print_str(self.out(), c"    ".p()), result_name.p()),
                                        c" = CodeStubAssembler(state_).LoadReference<".p(),
                                    ),
                                    {
                                        rt::ok!(instruction.type_.get_generated_t_node_type_name(t.p()));
                                        t.live()
                                    },
                                ),
                                c">(CodeStubAssembler::Reference{".p(),
                            ),
                            object.p(),
                        ),
                        c", ".p(),
                    ),
                    offset.p(),
                ),
                c"});\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_reference_instruction(
        &self,
        instruction: Ptr<StoreReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(!instruction.type_.is_builtin_pointer_type(), c"!instruction.type->IsBuiltinPointerType()");
        let mut value = rt::room!(string);
        stack.pop_string(value.p());
        let _value = rt::guard(value.p());
        let mut offset = rt::room!(string);
        stack.pop_string(offset.p());
        let _offset = rt::guard(offset.p());
        let mut object = rt::room!(string);
        stack.pop_string(object.p());
        let _object = rt::guard(object.p());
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
                                            print_str(self.out(), c"    CodeStubAssembler(state_).StoreReference<".p()),
                                            {
                                                rt::ok!(instruction.type_.get_generated_t_node_type_name(t.p()));
                                                t.live()
                                            },
                                        ),
                                        c">(CodeStubAssembler::Reference{".p(),
                                    ),
                                    object.p(),
                                ),
                                c", ".p(),
                            ),
                            offset.p(),
                        ),
                        c"}, ".p(),
                    ),
                    value.p(),
                ),
                c");\n".p(),
            );
        }
    }
}

pub unsafe fn get_bit_field_specialization(ret: Ptr<string>, container: Ptr<Type>, field: Ptr<BitField>) {
    let smi_tagged_type: optional_2<Ptr<Type>> =
        Type::match_unary_generic(container, rt::ok!(TypeOracle::get_smi_tagged_generic()));
    let mut container_type = rt::room!(string);
    if smi_tagged_type.to_bool() {
        container_type = string::with_value(c"uintptr_t".p(), rt::zeroed!(allocator<i8>));
    } else {
        rt::ok!(container.dyn_get_constexpr_generated_type_name(container_type.p()));
    }
    let _container_type = rt::guard(container_type.p());
    let offset: i32 = if smi_tagged_type.to_bool() {
        field.offset.wrapping_add(TargetArchitecture::smi_tag_and_shift_size())
    } else {
        field.offset
    };
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, string);
        print_str(
            print_string(
                print_str(
                    print_str(
                        print_str(
                            print_string(
                                print_str(
                                    stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c"base::BitField<".p(),
                                ),
                                {
                                    rt::ok!(field.name_and_type.type_.dyn_get_constexpr_generated_type_name(t.p()));
                                    t.live()
                                },
                            ),
                            c", ".p(),
                        )
                        .shl_i32(offset),
                        c", ".p(),
                    )
                    .shl_i32(field.num_bits),
                    c", ".p(),
                ),
                container_type.p(),
            ),
            c">".p(),
        );
    }
    stream.str(ret);
}

impl CSAGenerator {
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        &self,
        instruction: Ptr<LoadBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut result_name = rt::room!(string);
        self.definition_to_variable(result_name.p(), Ptr::to(&mut instruction.get_value_definition()));
        let _result_name = rt::guard(result_name.p());
        let mut bit_field_struct = rt::room!(string);
        stack.pop_string(bit_field_struct.p());
        let _bit_field_struct = rt::guard(bit_field_struct.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result_name.p())).0));
        let struct_type = instruction.bit_field_struct_type;
        let field_type = instruction.bit_field.name_and_type.type_;
        let smi_tagged_type: optional_2<Ptr<Type>> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        rt::dcheck!(!!struct_is_pointer_size || is32_bit_integral_type(struct_type));
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::dcheck!(!!field_is_pointer_size || is32_bit_integral_type(field_type));
        rt::scoped!(
            string,
            struct_word_type = string::with_value(
                if struct_is_pointer_size { c"WordT".p() } else { c"Word32T".p() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            decoder = string::with_value(
                if struct_is_pointer_size {
                    if field_is_pointer_size { c"DecodeWord".p() } else { c"DecodeWord32FromWord".p() }
                } else if field_is_pointer_size {
                    c"DecodeWordFromWord32".p()
                } else {
                    c"DecodeWord32".p()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.decls(), c"  ".p()), {
                            rt::ok!(field_type.get_generated_type_name(t.p()));
                            t.live()
                        }),
                        c" ".p(),
                    ),
                    result_name.p(),
                ),
                c";\n".p(),
            );
        }
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                bit_field_struct.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.BitcastTaggedToWordForTagAndSmiBits(".p(), bit_field_struct.p());
                            t.live()
                        },
                        c")".p(),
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
                                                            print_str(self.out(), c"    ".p()),
                                                            result_name.p(),
                                                        ),
                                                        c" = ca_.UncheckedCast<".p(),
                                                    ),
                                                    {
                                                        rt::ok!(field_type.get_generated_t_node_type_name(t.p()));
                                                        t.live()
                                                    },
                                                ),
                                                c">(CodeStubAssembler(state_).".p(),
                                            ),
                                            decoder.p(),
                                        ),
                                        c"<".p(),
                                    ),
                                    {
                                        rt::ok!(get_bit_field_specialization(
                                            t_2.p(),
                                            struct_type,
                                            instruction.bit_field.p()
                                        ));
                                        t_2.live()
                                    },
                                ),
                                c">(ca_.UncheckedCast<".p(),
                            ),
                            struct_word_type.p(),
                        ),
                        c">(".p(),
                    ),
                    bit_field_struct.p(),
                ),
                c")));\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        &self,
        instruction: Ptr<StoreBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut result_name = rt::room!(string);
        self.definition_to_variable(result_name.p(), Ptr::to(&mut instruction.get_value_definition()));
        let _result_name = rt::guard(result_name.p());
        let mut value = rt::room!(string);
        stack.pop_string(value.p());
        let _value = rt::guard(value.p());
        let mut bit_field_struct = rt::room!(string);
        stack.pop_string(bit_field_struct.p());
        let _bit_field_struct = rt::guard(bit_field_struct.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result_name.p())).0));
        let struct_type = instruction.bit_field_struct_type;
        let field_type = instruction.bit_field.name_and_type.type_;
        let smi_tagged_type: optional_2<Ptr<Type>> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        let struct_is_pointer_size = rt::ok!(is_pointer_size_integral_type(struct_type)) || smi_tagged_type.to_bool();
        rt::dcheck!(!!struct_is_pointer_size || is32_bit_integral_type(struct_type));
        let field_is_pointer_size: bool = rt::ok!(is_pointer_size_integral_type(field_type));
        rt::dcheck!(!!field_is_pointer_size || is32_bit_integral_type(field_type));
        rt::scoped!(
            string,
            struct_word_type = string::with_value(
                if struct_is_pointer_size { c"WordT".p() } else { c"Word32T".p() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            field_word_type = string::with_value(
                if field_is_pointer_size { c"UintPtrT".p() } else { c"Uint32T".p() },
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::scoped!(
            string,
            encoder = string::with_value(
                if struct_is_pointer_size {
                    if field_is_pointer_size { c"UpdateWord".p() } else { c"UpdateWord32InWord".p() }
                } else if field_is_pointer_size {
                    c"UpdateWordInWord32".p()
                } else {
                    c"UpdateWord32".p()
                },
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.decls(), c"  ".p()), {
                            rt::ok!(struct_type.get_generated_type_name(t.p()));
                            t.live()
                        }),
                        c" ".p(),
                    ),
                    result_name.p(),
                ),
                c";\n".p(),
            );
        }
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                bit_field_struct.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.BitcastTaggedToWordForTagAndSmiBits(".p(), bit_field_struct.p());
                            t.live()
                        },
                        c")".p(),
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
            add_string(
                result_expression.p(),
                {
                    add_string(
                        t_4.p(),
                        {
                            add_string(
                                t_5.p(),
                                {
                                    add_string_string_copy(
                                        t_6.p(),
                                        {
                                            add_string(
                                                t_7.p(),
                                                {
                                                    add_string_string_copy(
                                                        t_8.p(),
                                                        {
                                                            add_string(
                                                                t_9.p(),
                                                                {
                                                                    add_string_string_copy(
                                                                        t_10.p(),
                                                                        {
                                                                            add_string(
                                                                                t_11.p(),
                                                                                {
                                                                                    add_string_string_copy(
                                                                                        t_12.p(),
                                                                                        {
                                                                                            add_string(
                                                                                                t_13.p(),
                                                                                                {
                                                                                                    add_string_string(
                                                                                                        t_14.p(),
                                                                                                        {
                                                                                                            add_string(
                                                                                                                t_2.p(),
                                                                                                                {
                                                                                                                    add_str_copy(t.p(), c"CodeStubAssembler(state_).".p(), encoder.p());
                                                                                                                    t.live()
                                                                                                                },
                                                                                                                c"<".p(
                                                                                                                ),
                                                                                                            );
                                                                                                            t_2.live()
                                                                                                        },
                                                                                                        {
                                                                                                            rt::ok!(get_bit_field_specialization(t_3.p(), struct_type, instruction.bit_field.p()));
                                                                                                            t_3.live()
                                                                                                        },
                                                                                                    );
                                                                                                    t_14.live()
                                                                                                },
                                                                                                c">(ca_.UncheckedCast<"
                                                                                                    .p(),
                                                                                            );
                                                                                            t_13.live()
                                                                                        },
                                                                                        struct_word_type.p(),
                                                                                    );
                                                                                    t_12.live()
                                                                                },
                                                                                c">(".p(),
                                                                            );
                                                                            t_11.live()
                                                                        },
                                                                        bit_field_struct.p(),
                                                                    );
                                                                    t_10.live()
                                                                },
                                                                c"), ca_.UncheckedCast<".p(),
                                                            );
                                                            t_9.live()
                                                        },
                                                        field_word_type.p(),
                                                    );
                                                    t_8.live()
                                                },
                                                c">(".p(),
                                            );
                                            t_7.live()
                                        },
                                        value.p(),
                                    );
                                    t_6.live()
                                },
                                c")".p(),
                            );
                            t_5.live()
                        },
                        if instruction.starts_as_zero { c", true".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                    );
                    t_4.live()
                },
                c")".p(),
            );
        }
        let _result_expression = rt::guard(result_expression.p());
        if smi_tagged_type.to_bool() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                result_expression.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.BitcastWordToTaggedSigned(".p(), result_expression.p());
                            t.live()
                        },
                        c")".p(),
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
                                print_string(print_str(self.out(), c"    ".p()), result_name.p()),
                                c" = ca_.UncheckedCast<".p(),
                            ),
                            {
                                rt::ok!(struct_type.get_generated_t_node_type_name(t.p()));
                                t.live()
                            },
                        ),
                        c">(".p(),
                    ),
                    result_expression.p(),
                ),
                c");\n".p(),
            );
        }
    }

    pub unsafe fn emit_csa_value(result: Ptr<VisitResult>, values: Ptr<Stack<string>>, out: Ptr<ostream>) {
        if !result.is_on_stack() {
            print_string(out, result.constexpr_value());
        } else {
            let struct_type: optional_2<Ptr<StructType>> = result.type_().struct_supertype();
            if struct_type.to_bool() {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(out, {
                            rt::ok!((*struct_type.deref_mut()).get_generated_type_name(t.p()));
                            t.live()
                        }),
                        c"{".p(),
                    );
                }
                let mut first = true;
                let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
                for field in rt::each(range.begin().__i, range.end().__i) {
                    if !first {
                        print_str(out, c", ".p());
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
                                        t.p().construct_copy(result);
                                        t.live()
                                    },
                                    field.name_and_type.name.p()
                                ));
                                t_2.live()
                            },
                            values,
                            out
                        ));
                    }
                }
                print_str(out, c"}".p());
            } else {
                rt::dcheck!(1 == result.stack_range().size());
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(out, {
                                    rt::ok!(result.type_().get_generated_type_name(t.p()));
                                    t.live()
                                }),
                                c"{".p(),
                            ),
                            values.peek(result.stack_range().begin()),
                        ),
                        c"}".p(),
                    );
                }
            }
        }
    }
}
