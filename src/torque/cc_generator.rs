// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cc-generator.cc, src/torque/cc-generator.h

use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseStringStack, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, add_string_copy, add_string_string_copy, eq, eq_str, string};
use crate::lib::vector::{TypeVector, vector};
use crate::src::base::iterator::{iterator_range, reversed_vector};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::FieldSynchronization;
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
    BitField, Field, StructType, Type, VisitResult, lower_type, lowered_slot_count, project_struct_field,
};
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, Stack, error_with_arg, print_comma_separated_list_string, report_error_type,
    report_error_with_arg, string_literal_quote,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGenerator {
    pub base: TorqueCodeGenerator,
    pub is_cc_debug: bool,
}

rt::derives!(CCGenerator, base: TorqueCodeGenerator);

impl CCGenerator {
    #[inline]
    pub unsafe fn destroy(&self) { TorqueCodeGenerator::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, cfg: Ptr<ControlFlowGraph>, out: Ptr<ostream>, is_cc_debug: bool) {
        TorqueCodeGenerator::construct(self, cfg, out);
        self.m().vptr = Ptr::new(rt::table!(CC_GENERATOR_VTABLE));
        self.m().is_cc_debug = is_cc_debug;
    }
}

pub static CC_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque11CCGeneratorE",
        TORQUE_CODE_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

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
    unsafe fn destroy(this: *mut CCGenerator) { CCGenerator::destroy(&*this) }
}

pub static CC_GENERATOR_VTABLE: rt::Const<(rt::VTable<CCGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CC_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: CCGeneratorVtable {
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

impl CCGenerator {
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
        // Redirect the output of non-declarations into a buffer and only output
        // declarations right away.
        rt::local!(out_buffer, stringstream);
        out_buffer.construct();
        let _out_buffer = rt::guard(out_buffer);
        let old_out = self.out;
        self.m().out = out_buffer.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
        self.emit_instruction_goto_instruction(
            Ptr::to(&mut rt::scoped(GotoInstruction::new(self.cfg.start())).0),
            parameters,
        );
        let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        for block in rt::values(range.begin().__i, range.end().__i) {
            if self.cfg.end().to_bool() && *(*Ptr::to(&mut self.cfg.end())).deref_move() == block {
                continue;
            }
            if block.is_dead() {
                continue;
            }
            {
                rt::temp!(t, Stack<string>);
                rt::ok!(self.emit_block(t.p(), block));
                t.live();
            }
        }
        *ret.m() = optional::new();
        let _result = rt::guard(ret);
        if self.cfg.end().to_bool() {
            {
                let mut t = rt::room!(optional_2<Ptr<Block>>);
                rt::temp!(t_2, Stack<string>);
                ret.assign_value_string_stack({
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
                });
            }
        }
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
        core::mem::forget(_result);
    }

    pub unsafe fn emit_block(&self, ret: Ptr<Stack<string>>, block: Ptr<Block>) {
        print_str(self.out(), c"\n".p());
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(self.out(), c"  ".p()), {
                    self.block_name(t.p(), block);
                    t.live()
                }),
                c":\n".p(),
            );
        }
        *ret.m() = Stack::new();
        let _stack = rt::guard(ret);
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
                                print_string(
                                    print_str(
                                        print_string(print_str(self.decls(), c"  ".p()), {
                                            if self.is_cc_debug {
                                                rt::ok!((*block.input_types().peek(i)).dyn_get_debug_type(t.p()));
                                            } else {
                                                rt::ok!((*block.input_types().peek(i)).dyn_get_runtime_type(t.p()));
                                            }
                                            t.live()
                                        }),
                                        c" ".p(),
                                    ),
                                    ret.top(),
                                ),
                                c"{}; USE(".p(),
                            ),
                            ret.top(),
                        ),
                        c");\n".p(),
                    );
                }
            }
            i.inc();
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
                print_str(print_string(print_str(self.out(), c"  // ".p()), file), c":".p())
                    .shl_i32(pos.start.line.wrapping_add(1)),
                c"\n".p(),
            );
            self.m().previous_position = pos;
        }
    }

    pub unsafe fn emit_instruction(&self, instruction: Ptr<PushUninitializedInstruction>, stack: Ptr<Stack<string>>) {
        {
            report_error_with_arg::<Ptr<[i8; 47]>, [i8; 47]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: PushUninitialized\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        &self,
        instruction: Ptr<PushBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 48]>, [i8; 48]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: PushBuiltinPointer\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        &self,
        instruction: Ptr<NamespaceConstantInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 58]>, [i8; 58]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: NamespaceConstantInstruction\0",
            )));
            return rt::nothing();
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
                    rt::ok!(Self::emit_cc_value(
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
                            print_string(
                                print_str(
                                    print_string(print_str(self.decls(), c"  ".p()), {
                                        if self.is_cc_debug {
                                            rt::ok!((*lowered.index(i)).dyn_get_debug_type(t.p()));
                                        } else {
                                            rt::ok!((*lowered.index(i)).dyn_get_runtime_type(t.p()));
                                        }
                                        t.live()
                                    }),
                                    c" ".p(),
                                ),
                                stack.top(),
                            ),
                            c"{}; USE(".p(),
                        ),
                        stack.top(),
                    ),
                    c");\n".p(),
                );
            }
            i += 1;
        }
        print_str(self.out(), c"  ".p());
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
                            rt::ok!(return_type.dyn_get_runtime_type(t.p()));
                            t.live()
                        },
                        {
                            rt::ok!(original_type.dyn_get_runtime_type(t_2.p()));
                            t_2.live()
                        },
                    )
            } {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(print_str(self.out(), c"static_cast<".p()), {
                            rt::ok!(return_type.dyn_get_runtime_type(t.p()));
                            t.live()
                        }),
                        c">".p(),
                    );
                }
            }
        } else if eq_str(instruction.intrinsic.external_name(), c"%GetClassMapConstant".p()) {
            {
                report_error_with_arg::<Ptr<[i8; 55]>, [i8; 55]>(Ptr::new(rt::literal(
                    b"C++ generator doesn't yet support %GetClassMapConstant\0",
                )));
                return rt::nothing();
            };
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
                if self.is_cc_debug {
                    print_str(self.out(), c"Internals::IntToSmi".p());
                } else {
                    print_str(self.out(), c"Smi::FromInt".p());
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
        }
        print_str(self.out(), c");\n".p());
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
        let _pre_call_stack = rt::scoped(Stack::<string>::new_copy_string(stack));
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
                            print_string(
                                print_str(
                                    print_string(print_str(self.decls(), c"  ".p()), {
                                        if self.is_cc_debug {
                                            rt::ok!((*lowered.index(i)).dyn_get_debug_type(t.p()));
                                        } else {
                                            rt::ok!((*lowered.index(i)).dyn_get_runtime_type(t.p()));
                                        }
                                        t.live()
                                    }),
                                    c" ".p(),
                                ),
                                stack.top(),
                            ),
                            c"{}; USE(".p(),
                        ),
                        stack.top(),
                    ),
                    c");\n".p(),
                );
            }
            i += 1;
        }
        // We should have inlined any calls requiring complex control flow.
        check!(!instruction.catch_block.to_bool(), c"!instruction.catch_block");
        print_str(self.out(), if self.is_cc_debug { c"  ASSIGN_OR_RETURN(".p() } else { c"  ".p() });
        if return_type.struct_supertype().has_value() {
            print_str(self.out(), c"std::tie(".p());
            print_comma_separated_list_string(self.out(), results.p());
            print_str(self.out(), if self.is_cc_debug { c"), ".p() } else { c") = ".p() });
        } else if results.size() == 1 {
            print_str(
                print_string(self.out(), results.index_mut(0)),
                if self.is_cc_debug { c", ".p() } else { c" = ".p() },
            );
            // DCHECK_EQ(0, results.size());
        }
        if self.is_cc_debug {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(self.out(), {
                        instruction.macro_.dyn_cc_debug_name(t.p());
                        t.live()
                    }),
                    c"(accessor".p(),
                );
            }
            if !args.empty() {
                print_str(self.out(), c", ".p());
            }
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(self.out(), {
                        instruction.macro_.dyn_cc_name(t.p());
                        t.live()
                    }),
                    c"(".p(),
                );
            }
        }
        print_comma_separated_list_string(self.out(), args);
        if self.is_cc_debug {
            print_str(self.out(), c"));\n".p());
        } else {
            print_str(self.out(), c");\n".p());
        }
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        &self,
        instruction: Ptr<CallCsaMacroAndBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 51]>, [i8; 51]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: CallCsaMacroAndBranch\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        &self,
        instruction: Ptr<MakeLazyNodeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: MakeLazyNode\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        &self,
        instruction: Ptr<CallBuiltinInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 41]>, [i8; 41]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: CallBuiltin\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_builtin_pointer_instruction(
        &self,
        instruction: Ptr<CallBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 48]>, [i8; 48]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: CallBuiltinPointer\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_call_runtime_instruction(
        &self,
        instruction: Ptr<CallRuntimeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 41]>, [i8; 41]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: CallRuntime\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_branch_instruction(
        &self,
        instruction: Ptr<BranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(self.out(), c"  if (".p()), {
                    stack.pop_string(t.p());
                    t.live()
                }),
                c") {\n".p(),
            );
        }
        self.emit_goto(
            instruction.if_true,
            stack,
            Ptr::to(&mut rt::scoped(string::with_value(c"    ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(self.out(), c"  } else {\n".p());
        self.emit_goto(
            instruction.if_false,
            stack,
            Ptr::to(&mut rt::scoped(string::with_value(c"    ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(self.out(), c"  }\n".p());
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        &self,
        instruction: Ptr<ConstexprBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        print_str(print_string(print_str(self.out(), c"  if ((".p()), instruction.condition.p()), c")) {\n".p());
        self.emit_goto(
            instruction.if_true,
            stack,
            Ptr::to(&mut rt::scoped(string::with_value(c"    ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(self.out(), c"  } else {\n".p());
        self.emit_goto(
            instruction.if_false,
            stack,
            Ptr::to(&mut rt::scoped(string::with_value(c"    ".p(), rt::zeroed!(allocator<i8>))).0),
        );
        print_str(self.out(), c"  }\n".p());
    }

    pub unsafe fn emit_goto(&self, destination: Ptr<Block>, stack: Ptr<Stack<string>>, indentation: Ptr<string>) {
        let destination_definitions: Ptr<Stack<DefinitionLocation>> = destination.input_definitions();
        // DCHECK_EQ(stack->Size(), destination_definitions.Size());
        let i = BottomOffset { offset: 0 };
        while i.lt(stack.above_top()) {
            let def = *destination_definitions.peek(i);
            if def.is_phi_from_block(destination) {
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_string(self.out(), indentation), {
                                    self.definition_to_variable(t.p(), def.p());
                                    t.live()
                                }),
                                c" = ".p(),
                            ),
                            stack.peek(i),
                        ),
                        c";\n".p(),
                    );
                }
            }
            i.inc();
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(print_string(self.out(), indentation), c"goto ".p()), {
                    self.block_name(t.p(), destination);
                    t.live()
                }),
                c";\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_goto_instruction(
        &self,
        instruction: Ptr<GotoInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        self.emit_goto(
            instruction.destination,
            stack,
            Ptr::to(&mut rt::scoped(string::with_value(c"  ".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        &self,
        instruction: Ptr<GotoExternalInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 42]>, [i8; 42]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: GotoExternal\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_return_instruction(
        &self,
        instruction: Ptr<ReturnInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 36]>, [i8; 36]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: Return\0",
            )));
            return rt::nothing();
        }
    }

    pub unsafe fn emit_instruction_print_error_instruction(
        &self,
        instruction: Ptr<PrintErrorInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(self.out(), c"  std::cerr << ".p()), {
                    string_literal_quote(t.p(), instruction.message.p());
                    t.live()
                }),
                c";\n".p(),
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
                print_str(self.out(), c"  UNREACHABLE();\n".p());
            }
            AbortInstructionKind::DebugBreak => {
                // DCHECK(instruction.message.empty());
                print_str(self.out(), c"  base::OS::DebugBreak();\n".p());
            }
            AbortInstructionKind::AssertionFailure => {
                rt::local!(file, string);
                string_literal_quote(file, SourceFileMap::path_from_v8_root(instruction.pos.source));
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
                                            print_str(self.out(), c"  CHECK(false, \"Failed Torque assertion: '\"".p()),
                                            {
                                                string_literal_quote(t.p(), instruction.message.p());
                                                t.live()
                                            },
                                        ),
                                        c"\"' at \"".p(),
                                    ),
                                    file,
                                ),
                                c"\":\"".p(),
                            ),
                            {
                                string_literal_quote(t_2.p(), {
                                    to_string(t_3.p().raw(), instruction.pos.start.line.wrapping_add(1));
                                    t_3.live()
                                });
                                t_2.live()
                            },
                        ),
                        c");\n".p(),
                    );
                }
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
                                    add_str(t_3.p(), c"static_cast<".p(), {
                                        rt::ok!(instruction.destination_type.dyn_get_runtime_type(t.p()));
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
        if !self.is_cc_debug {
            rt::local!(result_type, string);
            rt::ok!(instruction.type_.dyn_get_runtime_type(result_type));
            let _result_type = rt::guard(result_type);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(print_string(print_str(self.decls(), c"  ".p()), result_type), c" ".p()),
                            result_name.p(),
                        ),
                        c"{}; USE(".p(),
                    ),
                    result_name.p(),
                ),
                c");\n".p(),
            );
            print_str(print_string(print_str(self.out(), c"  ".p()), result_name.p()), c" = ".p());
            if instruction.type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                // Currently, all of the tagged loads we emit are for smi values, so there
                // is no point in providing an PtrComprCageBase. If at some point we start
                // emitting loads for tagged fields which might be HeapObjects, then we
                // should plumb an PtrComprCageBase through the generated functions that
                // need it.
                if !instruction.type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
                    {
                        rt::temp!(t, MessageBuilder);
                        error_with_arg::<Ptr<[i8; 67]>, [i8; 67]>(
                            t.p(),
                            Ptr::new(rt::literal(
                                b"Not supported in C++ output: LoadReference on non-smi tagged value\0",
                            )),
                        );
                        t.live();
                    }
                }
                if !matches!(instruction.synchronization, FieldSynchronization::None) {
                    // TODO(ishell): generate proper TaggedField<..>::load() call once
                    // there's a real use case.
                    {
                        report_error_with_arg::<Ptr<[i8; 70]>, [i8; 70]>(Ptr::new(rt::literal(
                            b"Torque doesn't support @cppRelaxedLoad/@cppAcquireLoad on tagged data\0",
                        )));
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
                                    print_string(print_str(self.out(), c"TaggedField<".p()), result_type),
                                    c">::load(UncheckedCast<HeapObject>(".p(),
                                ),
                                object.p(),
                            ),
                            c"), static_cast<int>(".p(),
                        ),
                        offset.p(),
                    ),
                    c"));\n".p(),
                );
            } else {
                // This code replicates the way we load the field in accessors, see
                // CppClassGenerator::EmitLoadFieldStatement().
                let load: Ptr<i8> = match instruction.synchronization {
                    FieldSynchronization::None => c"ReadField".p(),
                    FieldSynchronization::Relaxed => c"Relaxed_ReadField".p(),
                    FieldSynchronization::AcquireRelease => {
                        report_error_with_arg::<Ptr<[i8; 56]>, [i8; 56]>(Ptr::new(rt::literal(
                            b"Torque doesn't support @cppAcquireLoad on untagged data\0",
                        )));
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
                                            print_string(print_str(self.out(), c"(".p()), object.p()),
                                            c")->".p(),
                                        ),
                                        load,
                                    ),
                                    c"<".p(),
                                ),
                                result_type,
                            ),
                            c">(".p(),
                        ),
                        offset.p(),
                    ),
                    c");\n".p(),
                );
            }
        } else {
            rt::local!(result_type, string);
            rt::ok!(instruction.type_.dyn_get_debug_type(result_type));
            let _result_type = rt::guard(result_type);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(print_string(print_str(self.decls(), c"  ".p()), result_type), c" ".p()),
                            result_name.p(),
                        ),
                        c"{}; USE(".p(),
                    ),
                    result_name.p(),
                ),
                c");\n".p(),
            );
            if instruction.type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(self.out(), c"  READ_TAGGED_FIELD_OR_FAIL(".p()),
                                        result_name.p(),
                                    ),
                                    c", accessor, ".p(),
                                ),
                                object.p(),
                            ),
                            c", static_cast<int>(".p(),
                        ),
                        offset.p(),
                    ),
                    c"));\n".p(),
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
                                                print_str(self.out(), c"  READ_FIELD_OR_FAIL(".p()),
                                                result_type,
                                            ),
                                            c", ".p(),
                                        ),
                                        result_name.p(),
                                    ),
                                    c", accessor, ".p(),
                                ),
                                object.p(),
                            ),
                            c", ".p(),
                        ),
                        offset.p(),
                    ),
                    c");\n".p(),
                );
            }
        }
    }

    pub unsafe fn emit_instruction_store_reference_instruction(
        &self,
        instruction: Ptr<StoreReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 44]>, [i8; 44]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: StoreReference\0",
            )));
            return rt::nothing();
        }
    }
}

pub unsafe fn get_bit_field_specialization(ret: Ptr<string>, container: Ptr<Type>, field: Ptr<BitField>) {
    rt::local!(stream, stringstream);
    stream.construct();
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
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
                        .shl_i32(field.offset),
                        c", ".p(),
                    )
                    .shl_i32(field.num_bits),
                    c", ".p(),
                ),
                {
                    rt::ok!(container.dyn_get_constexpr_generated_type_name(t_2.p()));
                    t_2.live()
                },
            ),
            c">".p(),
        );
    }
    stream.str(ret);
}

impl CCGenerator {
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
        let mut struct_type = instruction.bit_field_struct_type;
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.decls(), c"  ".p()), {
                                    rt::ok!(instruction.bit_field.name_and_type.type_.dyn_get_runtime_type(t.p()));
                                    t.live()
                                }),
                                c" ".p(),
                            ),
                            result_name.p(),
                        ),
                        c"{}; USE(".p(),
                    ),
                    result_name.p(),
                ),
                c");\n".p(),
            );
        }
        let smi_tagged_type: optional_2<Ptr<Type>> =
            Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()));
        if smi_tagged_type.to_bool() {
            // Get the untagged value and its type.
            if self.is_cc_debug {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    bit_field_struct.assign_move({
                        add_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"Internals::SmiValue(".p(), bit_field_struct.p());
                                t.live()
                            },
                            c")".p(),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, string);
                    bit_field_struct.assign_move({
                        add_string_copy(t.p(), bit_field_struct.p(), c".value()".p());
                        t.live()
                    });
                }
            }
            struct_type = *smi_tagged_type.deref_mut();
        }
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.out(), c"  ".p()), result_name.p()),
                                c" = CastToUnderlyingTypeIfEnum(".p(),
                            ),
                            {
                                rt::ok!(get_bit_field_specialization(t.p(), struct_type, instruction.bit_field.p()));
                                t.live()
                            },
                        ),
                        c"::decode(".p(),
                    ),
                    bit_field_struct.p(),
                ),
                c"));\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        &self,
        instruction: Ptr<StoreBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            report_error_with_arg::<Ptr<[i8; 43]>, [i8; 43]>(Ptr::new(rt::literal(
                b"Not supported in C++ output: StoreBitField\0",
            )));
            return rt::nothing();
        }
    }
}

pub unsafe fn collect_all_fields(
    result: Ptr<VisitResult>,
    values: Ptr<Stack<string>>,
    all_fields: Ptr<vector<string, allocator<string>>>,
) {
    if !result.is_on_stack() {
        all_fields.push_back_copy_5(result.constexpr_value());
    } else {
        let struct_type: optional_2<Ptr<StructType>> = result.type_().struct_supertype();
        if struct_type.to_bool() {
            let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
            for field in rt::each(range.begin().__i, range.end().__i) {
                {
                    rt::temp!(t, VisitResult);
                    rt::temp!(t_2, VisitResult);
                    rt::ok!(collect_all_fields(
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
                        all_fields
                    ));
                }
            }
        } else {
            rt::dcheck!(1 == result.stack_range().size());
            all_fields.push_back_copy_5(values.peek(result.stack_range().begin()));
        }
    }
}

impl CCGenerator {
    pub unsafe fn emit_cc_value(result: Ptr<VisitResult>, values: Ptr<Stack<string>>, out: Ptr<ostream>) {
        rt::scoped!(vector<string, allocator<string>>, all_fields = vector::<string, allocator<string>>::new());
        rt::ok!(collect_all_fields(result, values, all_fields.p()));
        if all_fields.size() == 1 {
            print_string(out, all_fields.index_mut(0));
        } else {
            print_str(out, c"std::make_tuple(".p());
            print_comma_separated_list_string(out, all_fields.p());
            print_str(out, c")".p());
        }
    }
}
