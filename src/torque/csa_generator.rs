// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/csa-generator.cc, src/torque/csa-generator.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__algorithm::reverse::reverse___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_97f9, op_ne_a143, reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    reverse_iterator___wrap_iter_const_string_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_DefinitionLocation, optional_Kind, optional_Stack_string,
    optional_const_StructType_ptr,
};
use crate::src::torque::copies::lib::__vector::vector::{
    LabelDeclarationVector, vector_Block_ptr, vector_Field, vector_Instruction, vector_const_Type_ptr,
    vector_vector_string,
};
use crate::src::torque::copies::src::base::iterator::Reversed_const_vector_const_Type_ptr;
use crate::src::torque::declarable::{Builtin, Callable, Declarable, ExternMacro, NamespaceConstant, Value};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GotoExternalInstruction, GotoInstruction, LoadBitFieldInstruction,
    LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction, PrintErrorInstruction,
    PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction,
    StoreReferenceInstruction, UnsafeCastInstruction, abort_instruction_kind,
};
use crate::src::torque::source_positions::{SourceFileMap, SourcePosition};
use crate::src::torque::torque_code_generator::{TorqueCodeGenerator, TorqueCodeGenerator_TYPE_INFO};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, IsPointerSizeIntegralType, LowerType, LoweredSlotCount,
    ProjectStructField, Signature, Type, TypeBase, Type_vtable, VisitResult, op_shl,
};
use crate::src::torque::utils::{
    BottomOffset, PrintCommaSeparatedList_vector_string, ReportError_i8_array_ref_d404, ReportError_i8_array_ref_usize,
    ReportError_string, Stack_DefinitionLocation, Stack_const_Type_ptr, Stack_string, StringLiteralQuote,
    torque_ReportError_i8_array_ref_i8_array_ref_95_44917, torque_ReportError_i8_array_ref_i8_array_ref_95_57d06,
    torque_ReportError_i8_array_ref_i8_array_ref_95_6771a, torque_ReportError_i8_array_ref_i8_array_ref_95_8adac,
    torque_ReportError_i8_array_ref_i8_array_ref_95_8d569, torque_ReportError_i8_array_ref_i8_array_ref_95_99fc4,
    torque_ReportError_i8_array_ref_i8_array_ref_95_b411e, torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac,
    torque_ReportError_i8_array_ref_i8_array_ref_95_e97a0,
};

impl CSAGenerator {
    pub unsafe fn EmitGraph(ret: *mut optional_Stack_string, this: *mut Self, parameters: *mut Stack_string) {
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(parameters)) {
            TorqueCodeGenerator::SetDefinitionVariable(
                this as *mut TorqueCodeGenerator,
                &DefinitionLocation::Parameter(i.offset),
                Stack_string::Peek(parameters, i),
            );
            BottomOffset::op_inc(&raw mut i);
        }
        let range_1: *const vector_Block_ptr = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(vector_Block_ptr::begin_const(range_1).__i_, vector_Block_ptr::end_const(range_1).__i_)
        {
            if Block::IsDead(block) {
                continue;
            }
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"  compiler::CodeAssemblerParameterizedLabel<".as_ptr(),
            );
            let mut first: bool = true;
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack_DefinitionLocation::Peek(Block::InputDefinitions(block), i),
                    block,
                ) {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        );
                    }
                    {
                        rt::temp!(t_1, string);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            {
                                rt::ok!(Type::GetGeneratedTNodeTypeName(
                                    t_1.p(),
                                    *Stack_const_Type_ptr::Peek(Block::InputTypes(block), i)
                                ));
                                t_1.live()
                            },
                        )
                    };
                    first = false;
                }
                BottomOffset::op_inc(&raw mut i);
            }
            {
                rt::temp!(t_2, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"> ".as_ptr(),
                                ),
                                {
                                    TorqueCodeGenerator::BlockName(t_2.p(), this as *mut TorqueCodeGenerator, block);
                                    t_2.live()
                                },
                            ),
                            c"(&ca_, compiler::CodeAssemblerLabel::".as_ptr(),
                        ),
                        if Block::IsDeferred(block) { c"kDeferred".as_ptr() } else { c"kNonDeferred".as_ptr() },
                    ),
                    c");\n".as_ptr(),
                )
            };
        }
        Self::EmitInstruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg_))).0,
            parameters,
        );
        let range_2: *const vector_Block_ptr = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(vector_Block_ptr::begin_const(range_2).__i_, vector_Block_ptr::end_const(range_2).__i_)
        {
            if ControlFlowGraph::end((*this).base.cfg_).to_bool()
                && *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end((*this).base.cfg_)) == block
            {
                continue;
            }
            if Block::IsDead(block) {
                continue;
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            // Redirect the output of non-declarations into a buffer and only output
            // declarations right away.
            rt::large!(out_buffer, stringstream);
            stringstream::ctor(out_buffer);
            let _out_buffer = rt::guard(out_buffer);
            let old_out = (*this).base.out_;
            (*this).base.out_ = (out_buffer as *mut u8).add(16) as *mut ostream;
            {
                rt::temp!(t_3, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"  if (".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::BlockName(t_3.p(), this as *mut TorqueCodeGenerator, block);
                            t_3.live()
                        },
                    ),
                    c".is_used()) {\n".as_ptr(),
                )
            };
            {
                rt::temp!(t_4, Stack_string);
                rt::ok!(Self::EmitBlock(t_4.p(), this, block));
                t_4.live()
            };
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
            // All declarations have been printed now, so we can append the buffered
            // output and redirect back to the original output stream.
            (*this).base.out_ = old_out;
            {
                rt::temp!(t_5, string);
                op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    stringstream::str__const(t_5.p(), out_buffer);
                    t_5.live()
                })
            };
        }
        if ControlFlowGraph::end((*this).base.cfg_).to_bool() {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            *ret = {
                let mut t_7 = rt::room!(optional_Block_ptr);
                rt::temp!(t_6, Stack_string);
                optional_Stack_string::new_Stack_string_0({
                    rt::ok!(Self::EmitBlock(
                        t_6.p(),
                        this,
                        *optional_Block_ptr::__Cr_op_deref_b5300({
                            t_7 = ControlFlowGraph::end((*this).base.cfg_);
                            &raw mut t_7
                        })
                    ));
                    t_6.live()
                })
            };
            return;
        }
        *ret = optional_Stack_string::new_nullopt_t(nullopt);
    }

    pub unsafe fn EmitBlock(ret: *mut Stack_string, this: *mut Self, block: *const Block) {
        *ret = Stack_string::new();
        let _stack = rt::guard(ret);
        rt::large!(phi_names, stringstream);
        stringstream::ctor(phi_names);
        let _phi_names = rt::guard(phi_names);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))) {
            let def: *const DefinitionLocation = Stack_DefinitionLocation::Peek(Block::InputDefinitions(block), i);
            {
                rt::temp!(t_1, string);
                Stack_string::Push(ret, {
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, def);
                    t_1.live()
                });
            }
            if DefinitionLocation::IsPhiFromBlock(def, block) {
                {
                    rt::temp!(t_2, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(
                                            t_2.p(),
                                            *Stack_const_Type_ptr::Peek(Block::InputTypes(block), i)
                                        ));
                                        t_2.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            Stack_string::Top(ret),
                        ),
                        c";\n".as_ptr(),
                    )
                };
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((phi_names as *mut u8).add(16) as *mut ostream, c", &".as_ptr()),
                    Stack_string::Top(ret),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    ca_.Bind(&".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::BlockName(t_3.p(), this as *mut TorqueCodeGenerator, block);
                            t_3.live()
                        },
                    ),
                    {
                        stringstream::str__const(t_4.p(), phi_names);
                        t_4.live()
                    },
                ),
                c");\n".as_ptr(),
            )
        };
        let range_1: *const vector_Instruction = Block::instructions_const(block);
        for instruction in
            rt::each(vector_Instruction::begin_const(range_1).__i_, vector_Instruction::end_const(range_1).__i_)
        {
            rt::ok!(TorqueCodeGenerator::EmitInstruction(this as *mut TorqueCodeGenerator, instruction, ret));
        }
        _stack.forget();
    }

    pub unsafe fn EmitSourcePosition(this: *mut Self, pos: SourcePosition, always_emit: bool) {
        let mut file = rt::room!(string);
        SourceFileMap::AbsolutePath(&raw mut file, pos.source);
        let _file = rt::guard(&raw mut file);
        if always_emit
            || !SourcePosition::CompareStartIgnoreColumn(&raw const (*this).base.previous_position_, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.SetSourcePosition(\"".as_ptr(),
                            ),
                            &raw const file,
                        ),
                        c"\", ".as_ptr(),
                    ),
                    pos.start.line.wrapping_add(1),
                ),
                c");\n".as_ptr(),
            );
            (*this).base.previous_position_ = pos;
        }
    }

    pub unsafe fn EmitInstruction_PushUninitializedInstruction_ref(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack_string,
    ) {
        // TODO(turbofan): This can trigger an error in CSA if it is used. Instead, we
        // should prevent usage of uninitialized in the type system. This
        // requires "if constexpr" being evaluated at Torque time.
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut str_,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"ca_.Uninitialized<".as_ptr(), {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_2.p(), (*instruction).type_));
                        t_2.live()
                    });
                    t_1.live()
                },
                c">()".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t_3, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const str_);
                t_3.live()
            });
        }
        TorqueCodeGenerator::SetDefinitionVariable(
            this as *mut TorqueCodeGenerator,
            &PushUninitializedInstruction::GetValueDefinition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn EmitInstruction_PushBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut str_,
                {
                    op_add_i8_char_traits_i8_allocator_i8(
                        t_1.p(),
                        c"ca_.UncheckedCast<BuiltinPtr>(ca_.SmiConstant(Builtin::k".as_ptr(),
                        &raw const (*instruction).external_name,
                    );
                    t_1.live()
                },
                c"))".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t_2, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const str_);
                t_2.live()
            });
        }
        TorqueCodeGenerator::SetDefinitionVariable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::GetValueDefinition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn EmitInstruction_NamespaceConstantInstruction_ref(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack_string,
    ) {
        let type_ = Value::type_((*instruction).constant as *const Value);
        let mut results = vector_string::__Cr_new_47bef();
        let _results = rt::guard(&raw mut results);
        let mut lowered = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(&raw mut lowered, type_));
        let _lowered = rt::guard(&raw mut lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(&raw const lowered) {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                        t_2 = NamespaceConstantInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
            {
                rt::temp!(t_3, string);
                Stack_string::Push(stack, {
                    string::__Cr_ctor_string_ref_366d5(t_3.p(), vector_string::__Cr_back_1f0c5(&raw mut results));
                    t_3.live()
                });
            }
            {
                rt::temp!(t_4, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTNodeTypeName(
                                        t_4.p(),
                                        *vector_const_Type_ptr::op_index_const(&raw const lowered, i)
                                    ));
                                    t_4.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack_string::Top(stack),
                    ),
                    c";\n".as_ptr(),
                )
            };
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::StructSupertype(type_).to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if vector_string::__Cr_size_const_63bba(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::__Cr_op_index_usize_17402(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                NamespaceConstant::external_name((*instruction).constant),
            ),
            c"(state_)".as_ptr(),
        );
        if Type::StructSupertype(type_).to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c".Flatten();\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c";\n".as_ptr());
        }
    }

    pub unsafe fn ProcessArgumentsCommon(
        ret: *mut vector_string,
        this: *mut Self,
        parameter_types: *const vector_const_Type_ptr,
        constexpr_arguments: *mut vector_string,
        stack: *mut Stack_string,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _args = rt::guard(ret);
        let range_1 = Reversed_const_vector_const_Type_ptr(parameter_types);
        let mut begin_1: reverse_iterator___wrap_iter_const_Type_ptr_ptr = range_1.begin();
        let end_1: reverse_iterator___wrap_iter_const_Type_ptr_ptr = range_1.end();
        while op_ne_a143(begin_1, end_1) {
            let type_ = *begin_1.op_deref();
            if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                vector_string::__Cr_push_back_string_ref_dcb97(
                    ret,
                    vector_string::__Cr_back_1f0c5(constexpr_arguments),
                );
                vector_string::__Cr_pop_back_2b21e(constexpr_arguments);
            } else {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                let slot_count = rt::ok!(LoweredSlotCount(type_));
                let mut arg = rt::room!(VisitResult);
                VisitResult::ctor_Type_ptr_StackRange(&raw mut arg, type_, Stack_string::TopRange(stack, slot_count));
                let _arg = rt::guard(&raw mut arg);
                {
                    rt::temp!(t_1, VisitResult);
                    rt::ok!(Self::EmitCSAValue(
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_1.p(), &raw const arg);
                            t_1.live()
                        },
                        stack,
                        (s as *mut u8).add(16) as *mut ostream
                    ));
                }
                {
                    rt::temp!(t_2, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                        stringstream::str__const(t_2.p(), s);
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t_3, vector_string);
                    Stack_string::PopMany(t_3.p(), stack, slot_count);
                    t_3.live()
                };
            }
            reverse_iterator___wrap_iter_const_Type_ptr_ptr::op_inc(&raw mut begin_1);
        }
        reverse___wrap_iter_string_ptr(vector_string::__Cr_begin_723fd(ret), vector_string::__Cr_end_98c2f(ret));
        _args.forget();
    }

    pub unsafe fn EmitInstruction_CallIntrinsicInstruction_ref(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack_string,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*instruction).intrinsic as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                &raw mut args,
                this,
                &raw const parameter_types,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*instruction).constexpr_arguments,
                    );
                    t_1.live()
                },
                stack
            ));
        }
        let _args = rt::guard(&raw mut args);
        let mut pre_call_stack = rt::room!(Stack_string);
        Stack_string::ctor(&raw mut pre_call_stack, stack);
        let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
        let return_type = (*Callable::signature((*instruction).intrinsic as *const Callable)).return_type;
        let mut results = vector_string::__Cr_new_47bef();
        let _results = rt::guard(&raw mut results);
        let mut lowered = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(&raw mut lowered, return_type));
        let _lowered = rt::guard(&raw mut lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(&raw const lowered) {
            {
                let mut t_3 = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallIntrinsicInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t_4, string);
                Stack_string::Push(stack, {
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), vector_string::__Cr_back_1f0c5(&raw mut results));
                    t_4.live()
                });
            }
            {
                rt::temp!(t_5, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTNodeTypeName(
                                        t_5.p(),
                                        *vector_const_Type_ptr::op_index_const(&raw const lowered, i)
                                    ));
                                    t_5.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack_string::Top(stack),
                    ),
                    c";\n".as_ptr(),
                )
            };
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::StructSupertype(return_type).to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if vector_string::__Cr_size_const_63bba(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::__Cr_op_index_usize_17402(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%RawDownCast".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(&raw const parameter_types) != 1 {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                        c"%RawDownCast must take a single parameter".as_ptr() as *const [i8; 42],
                    );
                    return rt::nothing();
                };
            }
            let original_type = *vector_const_Type_ptr::op_index(&raw mut parameter_types, 0);
            let is_subtype: bool =
                ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(return_type, original_type)
                    || (original_type == rt::ok!(TypeOracle::GetUninitializedHeapObjectType())
                        && ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                            return_type,
                            rt::ok!(TypeOracle::GetHeapObjectType()),
                        ));
            if !is_subtype {
                {
                    ReportError_i8_array_ref_d404(
                        c"%RawDownCast error: ".as_ptr() as *const [i8; 21],
                        return_type,
                        c" is not a subtype of ".as_ptr() as *const [i8; 22],
                        original_type,
                    );
                    return rt::nothing();
                };
            }
            if {
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                !Type::StructSupertype(original_type).to_bool()
                    && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                        {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_6.p(), return_type));
                            t_6.live()
                        },
                        {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(t_7.p(), original_type));
                            t_7.live()
                        },
                    )
            } {
                if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                    return_type,
                    rt::ok!(TypeOracle::GetTaggedType()),
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"TORQUE_CAST".as_ptr(),
                    );
                } else {
                    {
                        rt::temp!(t_8, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"ca_.UncheckedCast<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTNodeTypeName(t_8.p(), return_type));
                                    t_8.live()
                                },
                            ),
                            c">".as_ptr(),
                        )
                    };
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            if !vector_const_Type_ptr::empty(&raw const parameter_types) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_8adac(
                        c"%GetClassMapConstant must not take parameters".as_ptr() as *const [i8; 46],
                    );
                    return rt::nothing();
                };
            }
            if vector_const_Type_ptr::size(&raw const (*instruction).specialization_types) != 1 {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_57d06(
                        c"%GetClassMapConstant must take a single class as specialization parameter".as_ptr()
                            as *const [i8; 74],
                    );
                    return rt::nothing();
                };
            }
            let class_type = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(*vector_const_Type_ptr::op_index_const(
                &raw const (*instruction).specialization_types,
                0,
            ) as *const TypeBase);
            if class_type.is_null() {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_6771a(
                        c"%GetClassMapConstant must take a class type parameter".as_ptr() as *const [i8; 54],
                    );
                    return rt::nothing();
                };
            }
            // If the class isn't actually used as the parameter to a TNode,
            // then we can't rely on the class existing in C++ or being of the same
            // type (e.g. it could be a template), so don't use the template CSA
            // machinery for accessing the class' map.
            let mut class_name = rt::room!(string);
            {
                rt::temp!(t_9, string);
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    AggregateType::name(class_type as *const AggregateType),
                    {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_9.p(), class_type as *const Type));
                        t_9.live()
                    },
                ) {
                    string::ctor_0(&raw mut class_name, c"void".as_ptr(), rt::zeroed!(allocator_i8));
                } else {
                    string::__Cr_ctor_string_ref_366d5(
                        &raw mut class_name,
                        AggregateType::name(class_type as *const AggregateType),
                    );
                }
            }
            let _class_name = rt::guard(&raw mut class_name);
            {
                rt::temp!(t_12, string);
                rt::temp!(t_11, string);
                rt::temp!(t_10, string);
                op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_10.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_11.p(),
                                {
                                    string::ctor_0(
                                        t_12.p(),
                                        c"CodeStubAssembler(state_).GetClassMapConstant<".as_ptr(),
                                        rt::zeroed!(allocator_i8),
                                    );
                                    t_12.live()
                                },
                                &raw const class_name,
                            );
                            t_11.live()
                        },
                        c">".as_ptr(),
                    );
                    t_10.live()
                })
            };
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(&raw const parameter_types) != 1
                || !{
                    let this_13 = *vector_const_Type_ptr::op_index(&raw mut parameter_types, 0);
                    ((**(this_13 as *const *const Type_vtable)).IsConstexpr)(this_13)
                }
            {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_99fc4(
                        c"%FromConstexpr must take a single parameter with constexpr type".as_ptr() as *const [i8; 64],
                    );
                    return rt::nothing();
                };
            }
            if ((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_44917(
                        c"%FromConstexpr must return a non-constexpr type".as_ptr() as *const [i8; 48],
                    );
                    return rt::nothing();
                };
            }
            if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetSmiType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.SmiConstant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetNumberType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.NumberConstant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetStringType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.StringConstant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetObjectType()),
            ) {
                {
                    torque_ReportError_i8_array_ref_i8_array_ref_95_e97a0(
                        c"%FromConstexpr cannot cast to subclass of HeapObject unless it's a String or Number".as_ptr()
                            as *const [i8; 84],
                    );
                    return rt::nothing();
                };
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetIntPtrType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.IntPtrConstant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetUIntPtrType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.UintPtrConstant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetInt32Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.Int32Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetUint8Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"TNode<Uint8T>::UncheckedCast(ca_.Uint32Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetUint32Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.Uint32Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetInt64Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.Int64Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetUint64Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.Uint64Constant".as_ptr(),
                );
            } else if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetBoolType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"ca_.BoolConstant".as_ptr(),
                );
            } else {
                rt::large!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                rt::ok!(op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        (s as *mut u8).add(16) as *mut ostream,
                        c"%FromConstexpr does not support return type ".as_ptr()
                    ),
                    return_type
                ));
                {
                    rt::temp!(t_14, string);
                    {
                        ReportError_string({
                            stringstream::str__const(t_14.p(), s);
                            t_14.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            // Wrap the raw constexpr value in a static_cast to ensure that
            // enums get properly casted to their backing integral value.
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"(CastToUnderlyingTypeIfEnum".as_ptr(),
            );
        } else {
            {
                rt::temp!(t_15, string);
                {
                    ReportError_string({
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_15.p(),
                            c"no built in intrinsic with name ".as_ptr(),
                            Callable::ExternalName((*instruction).intrinsic as *const Callable),
                        );
                        t_15.live()
                    });
                    return rt::nothing();
                }
            }
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"(".as_ptr());
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const args,
        );
        if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
            if ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                return_type,
                rt::ok!(TypeOracle::GetUint8Type()),
            ) {
                op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
            }
        }
        if Type::StructSupertype(return_type).to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c").Flatten();\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
    }

    pub unsafe fn EmitInstruction_CallCsaMacroInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        stack: *mut Stack_string,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                &raw mut args,
                this,
                &raw const parameter_types,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*instruction).constexpr_arguments,
                    );
                    t_1.live()
                },
                stack
            ));
        }
        let _args = rt::guard(&raw mut args);
        let mut pre_call_stack = rt::room!(Stack_string);
        Stack_string::ctor(&raw mut pre_call_stack, stack);
        let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        let mut results = vector_string::__Cr_new_47bef();
        let _results = rt::guard(&raw mut results);
        let mut lowered = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(&raw mut lowered, return_type));
        let _lowered = rt::guard(&raw mut lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(&raw const lowered) {
            {
                let mut t_3 = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallCsaMacroInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t_4, string);
                Stack_string::Push(stack, {
                    string::__Cr_ctor_string_ref_366d5(t_4.p(), vector_string::__Cr_back_1f0c5(&raw mut results));
                    t_4.live()
                });
            }
            {
                rt::temp!(t_5, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                    c"  TNode<".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTNodeTypeName(
                                        t_5.p(),
                                        *vector_const_Type_ptr::op_index_const(&raw const lowered, i)
                                    ));
                                    t_5.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack_string::Top(stack),
                    ),
                    c";\n".as_ptr(),
                )
            };
            i = i.wrapping_add(1);
        }
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        let needs_flattening: bool = Type::StructSupertype(return_type).base.base.base.base.base.has_value();
        if needs_flattening {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if vector_string::__Cr_size_const_63bba(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::__Cr_op_index_usize_17402(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        let extern_macro =
            ExternMacro::torque_DynamicCast_Declarable_ptr_cf544((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            {
                rt::temp!(t_6, string);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    &raw mut args,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_begin_723fd(&raw mut args),
                    ),
                    {
                        string::ctor_0(t_6.p(), c"state_".as_ptr(), rt::zeroed!(allocator_i8));
                        t_6.live()
                    },
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::ExternalName((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const args,
        );
        if needs_flattening {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c").Flatten();\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            return_type,
            (*instruction).catch_block,
            &raw mut pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::GetExceptionObjectDefinition(instruction)),
        );
    }

    pub unsafe fn EmitInstruction_CallCsaMacroAndBranchInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack_string,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                &raw mut args,
                this,
                &raw const parameter_types,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*instruction).constexpr_arguments,
                    );
                    t_1.live()
                },
                stack
            ));
        }
        let _args = rt::guard(&raw mut args);
        let mut pre_call_stack = rt::room!(Stack_string);
        Stack_string::ctor(&raw mut pre_call_stack, stack);
        let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
        let mut results = vector_string::__Cr_new_47bef();
        let _results = rt::guard(&raw mut results);
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            let mut lowered = rt::room!(vector_const_Type_ptr);
            rt::ok!(LowerType(&raw mut lowered, return_type));
            let _lowered = rt::guard(&raw mut lowered);
            let mut i: usize = 0;
            while i < vector_const_Type_ptr::size(&raw const lowered) {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                        TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t_3 = CallCsaMacroAndBranchInstruction::GetValueDefinition(instruction, i);
                            &raw const t_3
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t_4, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(
                                            t_4.p(),
                                            *vector_const_Type_ptr::op_index_const(&raw const lowered, i)
                                        ));
                                        t_4.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector_string::__Cr_back_1f0c5(&raw mut results),
                        ),
                        c";\n".as_ptr(),
                    )
                };
                i = i.wrapping_add(1);
            }
        }
        let mut label_names = vector_string::__Cr_new_47bef();
        let _label_names = rt::guard(&raw mut label_names);
        let mut var_names = vector_vector_string::new();
        let _var_names = rt::guard(&raw mut var_names);
        let labels: *const LabelDeclarationVector =
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).labels;
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(labels) {
            {
                let mut label_parameters = rt::room!(vector_const_Type_ptr);
                vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
                    &raw mut label_parameters,
                    &raw const (*LabelDeclarationVector::op_index(labels, i)).types,
                );
                let _label_parameters = rt::guard(&raw mut label_parameters);
                {
                    rt::temp!(t_5, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut label_names, {
                        TorqueCodeGenerator::FreshLabelName(t_5.p(), this as *mut TorqueCodeGenerator);
                        t_5.live()
                    });
                }
                vector_vector_string::push_back(&raw mut var_names, &mut rt::scoped(vector_string::__Cr_new_47bef()).0);
                let mut j: usize = 0;
                while j < vector_const_Type_ptr::size(&raw const label_parameters) {
                    {
                        rt::temp!(t_6, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(
                            vector_vector_string::op_index(&raw mut var_names, i),
                            {
                                TorqueCodeGenerator::FreshNodeName(t_6.p(), this as *mut TorqueCodeGenerator);
                                t_6.live()
                            },
                        );
                    }
                    let def = rt::ok!(CallCsaMacroAndBranchInstruction::GetLabelValueDefinition(instruction, i, j));
                    {
                        rt::temp!(t_7, string);
                        TorqueCodeGenerator::SetDefinitionVariable(this as *mut TorqueCodeGenerator, &raw const def, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_7.p(),
                                vector_string::__Cr_back_1f0c5(vector_vector_string::op_index(&raw mut var_names, i)),
                                c".value()".as_ptr(),
                            );
                            t_7.live()
                        });
                    }
                    {
                        rt::temp!(t_8, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"    compiler::TypedCodeAssemblerVariable<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                t_8.p(),
                                                *vector_const_Type_ptr::op_index(&raw mut label_parameters, j)
                                            ));
                                            t_8.live()
                                        },
                                    ),
                                    c"> ".as_ptr(),
                                ),
                                vector_string::__Cr_op_index_usize_17402(
                                    vector_vector_string::op_index(&raw mut var_names, i),
                                    j,
                                ),
                            ),
                            c"(&ca_);\n".as_ptr(),
                        )
                    };
                    j = j.wrapping_add(1);
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    compiler::CodeAssemblerLabel ".as_ptr(),
                        ),
                        vector_string::__Cr_op_index_usize_17402(&raw mut label_names, i),
                    ),
                    c"(&ca_);\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if vector_string::__Cr_size_const_63bba(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::__Cr_op_index_usize_17402(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        } else if vector_string::__Cr_size_const_63bba(&raw const results) > 1 {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        }
        let extern_macro =
            ExternMacro::torque_DynamicCast_Declarable_ptr_cf544((*instruction).macro_ as *mut Declarable);
        if !extern_macro.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    ExternMacro::external_assembler_name(extern_macro),
                ),
                c"(state_).".as_ptr(),
            );
        } else {
            {
                rt::temp!(t_9, string);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    &raw mut args,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_begin_723fd(&raw mut args),
                    ),
                    {
                        string::ctor_0(t_9.p(), c"state_".as_ptr(), rt::zeroed!(allocator_i8));
                        t_9.live()
                    },
                )
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::ExternalName((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const args,
        );
        let mut first = vector_string::__Cr_empty_const_5d452(&raw const args);
        let mut i: usize = 0;
        while i < vector_string::__Cr_size_const_63bba(&raw const label_names) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"&".as_ptr()),
                vector_string::__Cr_op_index_usize_17402(&raw mut label_names, i),
            );
            first = false;
            let mut j: usize = 0;
            while j < vector_string::__Cr_size_const_63bba(vector_vector_string::op_index(&raw mut var_names, i)) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", &".as_ptr(),
                    ),
                    vector_string::__Cr_op_index_usize_17402(vector_vector_string::op_index(&raw mut var_names, i), j),
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if Type::StructSupertype(return_type).to_bool() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c").Flatten();\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            return_type,
            (*instruction).catch_block,
            &raw mut pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::GetExceptionObjectDefinition(instruction)),
        );
        if (*instruction).return_continuation.to_bool() {
            {
                rt::temp!(t_10, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    ca_.Goto(&".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_10.p(),
                            this as *mut TorqueCodeGenerator,
                            *optional_Block_ptr::op_deref_const(&raw const (*instruction).return_continuation),
                        );
                        t_10.live()
                    },
                )
            };
            let input_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions(
                *optional_Block_ptr::op_deref_const(&raw const (*instruction).return_continuation),
            );
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack_DefinitionLocation::AboveTop(input_definitions)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack_DefinitionLocation::Peek(input_definitions, i),
                    *optional_Block_ptr::op_deref_const(&raw const (*instruction).return_continuation),
                ) {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        ),
                        if i.op_lt(Stack_string::AboveTop(stack)) {
                            Stack_string::Peek(stack, i)
                        } else {
                            vector_string::__Cr_op_index_usize_17402(&raw mut results, i.offset)
                        },
                    );
                }
                BottomOffset::op_inc(&raw mut i);
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        let mut l: usize = 0;
        while l < vector_string::__Cr_size_const_63bba(&raw const label_names) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    if (".as_ptr(),
                    ),
                    vector_string::__Cr_op_index_usize_17402(&raw mut label_names, l),
                ),
                c".is_used()) {\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      ca_.Bind(&".as_ptr(),
                    ),
                    vector_string::__Cr_op_index_usize_17402(&raw mut label_names, l),
                ),
                c");\n".as_ptr(),
            );
            {
                rt::temp!(t_11, string);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      ca_.Goto(&".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_11.p(),
                            this as *mut TorqueCodeGenerator,
                            *vector_Block_ptr::op_index_const(&raw const (*instruction).label_blocks, l),
                        );
                        t_11.live()
                    },
                )
            };
            let label_definitions: *const Stack_DefinitionLocation =
                Block::InputDefinitions(*vector_Block_ptr::op_index_const(&raw const (*instruction).label_blocks, l));
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack_string::AboveTop(stack)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack_DefinitionLocation::Peek(label_definitions, i),
                    *vector_Block_ptr::op_index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        ),
                        Stack_string::Peek(stack, i),
                    );
                }
                BottomOffset::op_inc(&raw mut i);
            }
            let mut k: usize = 0;
            while k < vector_string::__Cr_size_const_63bba(vector_vector_string::op_index(&raw mut var_names, l)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack_DefinitionLocation::Peek(label_definitions, i),
                    *vector_Block_ptr::op_index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c", ".as_ptr(),
                            ),
                            vector_string::__Cr_op_index_usize_17402(
                                vector_vector_string::op_index(&raw mut var_names, l),
                                k,
                            ),
                        ),
                        c".value()".as_ptr(),
                    );
                }
                k = k.wrapping_add(1);
                BottomOffset::op_inc(&raw mut i);
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"    }\n".as_ptr(),
            );
            l = l.wrapping_add(1);
        }
    }

    pub unsafe fn EmitInstruction_MakeLazyNodeInstruction_ref(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack_string,
    ) {
        let mut parameter_types = rt::room!(vector_const_Type_ptr);
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(&raw mut parameter_types);
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                &raw mut args,
                this,
                &raw const parameter_types,
                {
                    vector_string::__Cr_ctor_vector_string_ref_d842b(
                        t_1.p(),
                        &raw const (*instruction).constexpr_arguments,
                    );
                    t_1.live()
                },
                stack
            ));
        }
        let _args = rt::guard(&raw mut args);
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        {
            rt::temp!(t_2, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const result_name);
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                c"  ".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(t_3.p(), (*instruction).result_type));
                                t_3.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            )
        };
        // We assume here that the CodeAssemblerState will outlive any usage of
        // the generated std::function that binds it. Likewise, copies of TNode values
        // are only valid during generation of the current builtin.
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    ".as_ptr(),
                ),
                &raw const result_name,
            ),
            c" = [=] () { return ".as_ptr(),
        );
        let mut first: bool = true;
        let extern_macro =
            ExternMacro::torque_DynamicCast_Declarable_ptr_cf544((*instruction).macro_ as *mut Declarable)
                as *const ExternMacro;
        if !extern_macro.is_null() {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            ExternMacro::external_assembler_name(extern_macro),
                        ),
                        c"(state_).".as_ptr(),
                    ),
                    Callable::ExternalName(extern_macro as *const Callable),
                ),
                c"(".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Callable::ExternalName((*instruction).macro_ as *const Callable),
                ),
                c"(state_".as_ptr(),
            );
            first = false;
        }
        if !vector_string::__Cr_empty_const_5d452(&raw const args) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const args,
            );
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"); };\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_CallBuiltinInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack_string,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack_string::PopMany(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let mut result_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(
            &raw mut result_types,
            (*Callable::signature((*instruction).builtin as *const Callable)).return_type
        ));
        let _result_types = rt::guard(&raw mut result_types);
        if (*instruction).is_tailcall {
            if Builtin::IsJavaScript((*instruction).builtin) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"   CodeStubAssembler(state_).TailCallJSBuiltin(Builtin::k".as_ptr(),
                    ),
                    Callable::ExternalName((*instruction).builtin as *const Callable),
                );
            } else {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"   CodeStubAssembler(state_).TailCallBuiltin(Builtin::k".as_ptr(),
                    ),
                    Callable::ExternalName((*instruction).builtin as *const Callable),
                );
            }
            if !rt::ok!(Signature::HasContextParameter(Callable::signature((*instruction).builtin as *const Callable)))
            {
                // Add dummy context parameter to satisfy the TailCallBuiltin signature.
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", TNode<Object>()".as_ptr(),
                );
            }
            for argument in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut arguments).__i_,
                vector_string::__Cr_end_98c2f(&raw mut arguments).__i_,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    argument,
                );
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        } else {
            let mut result_names = rt::room!(vector_string);
            vector_string::__Cr_ctor_usize_18c1d(
                &raw mut result_names,
                vector_const_Type_ptr::size(&raw const result_types),
            );
            let _result_names = rt::guard(&raw mut result_names);
            let mut i: usize = 0;
            while i < vector_const_Type_ptr::size(&raw const result_types) {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_1, string);
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallBuiltinInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    let a_2 = t_1.live();
                    string::__Cr_op_assign_string_ref_7549b(
                        vector_string::__Cr_op_index_usize_17402(&raw mut result_names, i),
                        a_2,
                    )
                };
                {
                    rt::temp!(t_4, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(
                                            t_4.p(),
                                            *vector_const_Type_ptr::op_index(&raw mut result_types, i)
                                        ));
                                        t_4.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector_string::__Cr_op_index_usize_17402(&raw mut result_names, i),
                        ),
                        c";\n".as_ptr(),
                    )
                };
                i = i.wrapping_add(1);
            }
            let mut lhs_name = rt::room!(string);
            string::ctor(&raw mut lhs_name);
            let _lhs_name = rt::guard(&raw mut lhs_name);
            let mut lhs_type = rt::room!(string);
            string::ctor(&raw mut lhs_type);
            let _lhs_type = rt::guard(&raw mut lhs_type);
            match vector_const_Type_ptr::size(&raw const result_types) {
                0 => {
                    // If a builtin call is annotated to never return, it has 0 return
                    // types (defining true void builtins is not allowed).
                }
                1 => {
                    string::__Cr_op_assign_string_ref_d0e05(
                        &raw mut lhs_name,
                        vector_string::__Cr_op_index_usize_17402(&raw mut result_names, 0),
                    );
                    {
                        rt::temp!(t_5, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut lhs_type, {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                t_5.p(),
                                *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
                            ));
                            t_5.live()
                        })
                    };
                }
                2 => {
                    // If a builtin returns two values, the return type is represented as a
                    // TNode containing a pair. We need a temporary place to store that
                    // result so we can unpack it into separate TNodes.
                    {
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut lhs_name, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_7.p(),
                                        vector_string::__Cr_op_index_usize_17402(&raw mut result_names, 0),
                                        c"_and_".as_ptr(),
                                    );
                                    t_7.live()
                                },
                                vector_string::__Cr_op_index_usize_17402(&raw mut result_names, 1),
                            );
                            t_6.live()
                        })
                    };
                    {
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, string);
                        rt::temp!(t_13, string);
                        rt::temp!(t_9, string);
                        rt::temp!(t_8, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut lhs_type, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_8.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                        t_9.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_10.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                                        t_11.p(),
                                                        c"PairT<".as_ptr(),
                                                        {
                                                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                                t_12.p(),
                                                                *vector_const_Type_ptr::op_index(
                                                                    &raw mut result_types,
                                                                    0
                                                                )
                                                            ));
                                                            t_12.live()
                                                        },
                                                    );
                                                    t_11.live()
                                                },
                                                c", ".as_ptr(),
                                            );
                                            t_10.live()
                                        },
                                        {
                                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                t_13.p(),
                                                *vector_const_Type_ptr::op_index(&raw mut result_types, 1)
                                            ));
                                            t_13.live()
                                        },
                                    );
                                    t_9.live()
                                },
                                c">".as_ptr(),
                            );
                            t_8.live()
                        })
                    };
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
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
                        ReportError_i8_array_ref_usize(
                            c"Torque can only call builtins that return one or two values, not ".as_ptr()
                                as *const [i8; 66],
                            &mut vector_const_Type_ptr::size(&raw const result_types),
                        );
                        return rt::nothing();
                    };
                }
            }
            let mut catch_name = rt::room!(string);
            Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(&raw mut catch_name);
            let mut pre_call_stack = rt::room!(Stack_string);
            Stack_string::ctor(&raw mut pre_call_stack, stack);
            let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
            for name in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut result_names).__i_,
                vector_string::__Cr_end_98c2f(&raw mut result_names).__i_,
            ) {
                {
                    rt::temp!(t_14, string);
                    Stack_string::Push(stack, {
                        string::__Cr_ctor_string_ref_366d5(t_14.p(), name);
                        t_14.live()
                    });
                }
            }
            if vector_const_Type_ptr::empty(&raw const result_types) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"ca_.CallBuiltinVoid(Builtin::k".as_ptr(),
                    ),
                    Callable::ExternalName((*instruction).builtin as *const Callable),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    ".as_ptr(),
                        ),
                        &raw const lhs_name,
                    ),
                    c" = ".as_ptr(),
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"ca_.CallBuiltin<".as_ptr(),
                            ),
                            &raw const lhs_type,
                        ),
                        c">(Builtin::k".as_ptr(),
                    ),
                    Callable::ExternalName((*instruction).builtin as *const Callable),
                );
            }
            if !rt::ok!(Signature::HasContextParameter(Callable::signature((*instruction).builtin as *const Callable)))
            {
                // Add dummy context parameter to satisfy the CallBuiltin signature.
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", TNode<Object>()".as_ptr(),
                );
            }
            for argument in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut arguments).__i_,
                vector_string::__Cr_end_98c2f(&raw mut arguments).__i_,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    argument,
                );
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if vector_const_Type_ptr::size(&raw const result_types) > 1 {
                let mut i: usize = 0;
                while i < vector_const_Type_ptr::size(&raw const result_types) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    ".as_ptr(),
                                            ),
                                            vector_string::__Cr_op_index_usize_17402(&raw mut result_names, i),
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
                    i = i.wrapping_add(1);
                }
            }
            Self::PostCallableExceptionPreparation(
                this,
                &raw const catch_name,
                if vector_const_Type_ptr::empty(&raw const result_types) {
                    rt::ok!(TypeOracle::GetVoidType())
                } else {
                    *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
                },
                (*instruction).catch_block,
                &raw mut pre_call_stack,
                &rt::ok!(CallBuiltinInstruction::GetExceptionObjectDefinition(instruction)),
            );
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack_string::PopMany(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let mut function = rt::room!(string);
        Stack_string::Pop(&raw mut function, stack);
        let _function = rt::guard(&raw mut function);
        let mut result_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(&raw mut result_types, BuiltinPointerType::return_type((*instruction).type_)));
        let _result_types = rt::guard(&raw mut result_types);
        if vector_const_Type_ptr::size(&raw const result_types) != 1 {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_b411e(
                    c"builtins must have exactly one result".as_ptr() as *const [i8; 38],
                );
                return rt::nothing();
            };
        }
        if (*instruction).is_tailcall {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_dd1ac(
                    c"tail-calls to builtin pointers are not supported".as_ptr() as *const [i8; 49],
                );
                return rt::nothing();
            };
        }
        {
            let mut t_2 = rt::room!(DefinitionLocation);
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                    t_2 = CallBuiltinPointerInstruction::GetValueDefinition(instruction, 0);
                    &raw const t_2
                });
                t_1.live()
            });
        }
        let mut generated_type = rt::room!(string);
        rt::ok!(Type::GetGeneratedTNodeTypeName(
            &raw mut generated_type,
            *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
        ));
        let _generated_type = rt::guard(&raw mut generated_type);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                            c"  TNode<".as_ptr(),
                        ),
                        &raw const generated_type,
                    ),
                    c"> ".as_ptr(),
                ),
                Stack_string::Top(stack),
            ),
            c";\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Stack_string::Top(stack),
            ),
            c" = ".as_ptr(),
        );
        if !op_eq_i8_char_traits_i8_allocator_i8(&raw const generated_type, c"Object".as_ptr()) {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"TORQUE_CAST(".as_ptr(),
            );
        }
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"CodeStubAssembler(state_).CallBuiltinPointer(Builtins::CallInterfaceDescriptorFor(ExampleBuiltinForTorqueFunctionPointerType(".as_ptr()), BuiltinPointerType::function_pointer_type_id((*instruction).type_)), c")), ".as_ptr()), &raw const function);
        if !rt::ok!(BuiltinPointerType::HasContextParameter((*instruction).type_)) {
            // Add dummy context parameter to satisfy the CallBuiltinPointer signature.
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c", TNode<Object>()".as_ptr(),
            );
        }
        for argument in rt::each(
            vector_string::__Cr_begin_723fd(&raw mut arguments).__i_,
            vector_string::__Cr_end_98c2f(&raw mut arguments).__i_,
        ) {
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                ),
                argument,
            );
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        if !op_eq_i8_char_traits_i8_allocator_i8(&raw const generated_type, c"Object".as_ptr()) {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c";\n".as_ptr());
    }

    pub unsafe fn PreCallableExceptionPreparation(ret: *mut string, this: *mut Self, catch_block: optional_Block_ptr) {
        string::ctor(ret);
        let _catch_name = rt::guard(ret);
        if catch_block.to_bool() {
            {
                rt::temp!(t_1, string);
                string::__Cr_op_assign_string_ref_7549b(ret, {
                    TorqueCodeGenerator::FreshCatchName(t_1.p(), this as *mut TorqueCodeGenerator);
                    t_1.live()
                })
            };
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    compiler::CodeAssemblerExceptionHandlerLabel ".as_ptr(),
                    ),
                    ret,
                ),
                c"__label(&ca_, compiler::CodeAssemblerLabel::kDeferred);\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    { compiler::ScopedExceptionHandler s(&ca_, &".as_ptr(),
                    ),
                    ret,
                ),
                c"__label);\n".as_ptr(),
            );
        }
        _catch_name.forget();
    }

    pub unsafe fn PostCallableExceptionPreparation(
        this: *mut Self,
        catch_name: *const string,
        return_type: *const Type,
        mut catch_block: optional_Block_ptr,
        stack: *mut Stack_string,
        exception_object_definition: *const optional_DefinitionLocation,
    ) {
        if catch_block.to_bool() {
            let mut block_name = rt::room!(string);
            TorqueCodeGenerator::BlockName(
                &raw mut block_name,
                this as *mut TorqueCodeGenerator,
                *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block),
            );
            let _block_name = rt::guard(&raw mut block_name);
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"    }\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    if (".as_ptr(),
                    ),
                    catch_name,
                ),
                c"__label.is_used()) {\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      compiler::CodeAssemblerLabel ".as_ptr(),
                    ),
                    catch_name,
                ),
                c"_skip(&ca_);\n".as_ptr(),
            );
            if !Type::IsNever(return_type) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"      ca_.Goto(&".as_ptr(),
                        ),
                        catch_name,
                    ),
                    c"_skip);\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                            c"      TNode<JSAny> ".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::DefinitionToVariable(
                                t_1.p(),
                                this as *mut TorqueCodeGenerator,
                                optional_DefinitionLocation::op_deref_const(exception_object_definition),
                            );
                            t_1.live()
                        },
                    ),
                    c";\n".as_ptr(),
                )
            };
            {
                rt::temp!(t_2, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"      ca_.Bind(&".as_ptr(),
                                ),
                                catch_name,
                            ),
                            c"__label, &".as_ptr(),
                        ),
                        {
                            TorqueCodeGenerator::DefinitionToVariable(
                                t_2.p(),
                                this as *mut TorqueCodeGenerator,
                                optional_DefinitionLocation::op_deref_const(exception_object_definition),
                            );
                            t_2.live()
                        },
                    ),
                    c");\n".as_ptr(),
                )
            };
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                &raw const block_name,
            );
            let input_definitions: *const Stack_DefinitionLocation =
                Block::InputDefinitions(*optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block));
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack_DefinitionLocation::AboveTop(input_definitions)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack_DefinitionLocation::Peek(input_definitions, i),
                    *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block),
                ) {
                    if i.op_lt(Stack_string::AboveTop(stack)) {
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c", ".as_ptr(),
                            ),
                            Stack_string::Peek(stack, i),
                        );
                    } else {
                        {
                            rt::temp!(t_3, string);
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c", ".as_ptr(),
                                ),
                                {
                                    TorqueCodeGenerator::DefinitionToVariable(
                                        t_3.p(),
                                        this as *mut TorqueCodeGenerator,
                                        optional_DefinitionLocation::op_deref_const(exception_object_definition),
                                    );
                                    t_3.live()
                                },
                            )
                        };
                    }
                }
                BottomOffset::op_inc(&raw mut i);
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if !Type::IsNever(return_type) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"      ca_.Bind(&".as_ptr(),
                        ),
                        catch_name,
                    ),
                    c"_skip);\n".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"    }\n".as_ptr(),
            );
        }
    }

    pub unsafe fn EmitInstruction_CallRuntimeInstruction_ref(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack_string,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack_string::PopMany(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let return_type = (*Callable::signature((*instruction).runtime_function as *const Callable)).return_type;
        let mut result_types = vector_const_Type_ptr::new();
        let _result_types = rt::guard(&raw mut result_types);
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_vector_const_Type_ptr_ref_72ad9(&raw mut result_types, {
                    rt::ok!(LowerType(t_1.p(), return_type));
                    t_1.live()
                })
            };
        }
        if vector_const_Type_ptr::size(&raw const result_types) > 1 {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_8adac(
                    c"runtime function must have at most one result".as_ptr() as *const [i8; 46],
                );
                return rt::nothing();
            };
        }
        if (*instruction).is_tailcall {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).TailCallRuntime(Runtime::k".as_ptr(),
                    ),
                    Callable::ExternalName((*instruction).runtime_function as *const Callable),
                ),
                c", ".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const arguments,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        } else {
            let mut result_name = rt::room!(string);
            string::ctor(&raw mut result_name);
            let _result_name = rt::guard(&raw mut result_name);
            if vector_const_Type_ptr::size(&raw const result_types) == 1 {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut result_name, {
                        TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t_3 = CallRuntimeInstruction::GetValueDefinition(instruction, 0);
                            &raw const t_3
                        });
                        t_2.live()
                    })
                };
                {
                    rt::temp!(t_4, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  TNode<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(
                                            t_4.p(),
                                            *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
                                        ));
                                        t_4.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            &raw const result_name,
                        ),
                        c";\n".as_ptr(),
                    )
                };
            }
            let mut catch_name = rt::room!(string);
            Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(&raw mut catch_name);
            let mut pre_call_stack = rt::room!(Stack_string);
            Stack_string::ctor(&raw mut pre_call_stack, stack);
            let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
            if vector_const_Type_ptr::size(&raw const result_types) == 1 {
                let mut generated_type = rt::room!(string);
                rt::ok!(Type::GetGeneratedTNodeTypeName(
                    &raw mut generated_type,
                    *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
                ));
                let _generated_type = rt::guard(&raw mut generated_type);
                {
                    rt::temp!(t_5, string);
                    Stack_string::Push(stack, {
                        string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const result_name);
                        t_5.live()
                    });
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    ".as_ptr(),
                        ),
                        &raw const result_name,
                    ),
                    c" = ".as_ptr(),
                );
                if !op_eq_i8_char_traits_i8_allocator_i8(&raw const generated_type, c"Object".as_ptr()) {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"TORQUE_CAST(".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"CodeStubAssembler(state_).CallRuntime(Runtime::k".as_ptr(),
                        ),
                        Callable::ExternalName((*instruction).runtime_function as *const Callable),
                    ),
                    c", ".as_ptr(),
                );
                PrintCommaSeparatedList_vector_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    &raw const arguments,
                );
                op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
                if !op_eq_i8_char_traits_i8_allocator_i8(&raw const generated_type, c"Object".as_ptr()) {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c")".as_ptr(),
                    );
                }
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"; \n".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    CodeStubAssembler(state_).CallRuntime(Runtime::k".as_ptr(),
                        ),
                        Callable::ExternalName((*instruction).runtime_function as *const Callable),
                    ),
                    c", ".as_ptr(),
                );
                PrintCommaSeparatedList_vector_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    &raw const arguments,
                );
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c");\n".as_ptr(),
                );
                if return_type == rt::ok!(TypeOracle::GetNeverType()) {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).Unreachable();\n".as_ptr(),
                    );
                }
            }
            Self::PostCallableExceptionPreparation(
                this,
                &raw const catch_name,
                return_type,
                (*instruction).catch_block,
                &raw mut pre_call_stack,
                &rt::ok!(CallRuntimeInstruction::GetExceptionObjectDefinition(instruction)),
            );
        }
    }

    pub unsafe fn EmitInstruction_BranchInstruction_ref(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.Branch(".as_ptr(),
                            ),
                            {
                                Stack_string::Pop(t_1.p(), stack);
                                t_1.live()
                            },
                        ),
                        c", &".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_2.p(),
                            this as *mut TorqueCodeGenerator,
                            (*instruction).if_true,
                        );
                        t_2.live()
                    },
                ),
                c", std::vector<compiler::Node*>{".as_ptr(),
            )
        };
        let true_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions((*instruction).if_true);
        let mut first: bool = true;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack_DefinitionLocation::Peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    );
                }
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack_string::Peek(stack, i),
                );
                first = false;
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_3, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"}, &".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_3.p(),
                            this as *mut TorqueCodeGenerator,
                            (*instruction).if_false,
                        );
                        t_3.live()
                    },
                ),
                c", std::vector<compiler::Node*>{".as_ptr(),
            )
        };
        let false_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions((*instruction).if_false);
        first = true;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack_DefinitionLocation::Peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                if !first {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    );
                }
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    Stack_string::Peek(stack, i),
                );
                first = false;
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"});\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_ConstexprBranchInstruction_ref(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    if ((".as_ptr(),
                ),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                {
                    TorqueCodeGenerator::BlockName(t_1.p(), this as *mut TorqueCodeGenerator, (*instruction).if_true);
                    t_1.live()
                },
            )
        };
        let true_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions((*instruction).if_true);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack_DefinitionLocation::Peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack_string::Peek(stack, i),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            c"    } else {\n".as_ptr(),
        );
        {
            rt::temp!(t_2, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                {
                    TorqueCodeGenerator::BlockName(t_2.p(), this as *mut TorqueCodeGenerator, (*instruction).if_false);
                    t_2.live()
                },
            )
        };
        let false_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions((*instruction).if_false);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack_DefinitionLocation::Peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack_string::Peek(stack, i),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
    }

    pub unsafe fn EmitInstruction(this: *mut Self, instruction: *const GotoInstruction, stack: *mut Stack_string) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    ca_.Goto(&".as_ptr(),
                ),
                {
                    TorqueCodeGenerator::BlockName(
                        t_1.p(),
                        this as *mut TorqueCodeGenerator,
                        (*instruction).destination,
                    );
                    t_1.live()
                },
            )
        };
        let destination_definitions: *const Stack_DefinitionLocation =
            Block::InputDefinitions((*instruction).destination);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack_DefinitionLocation::Peek(destination_definitions, i),
                (*instruction).destination,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack_string::Peek(stack, i),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_GotoExternalInstruction_ref(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack_string,
    ) {
        let mut it = vector_string::rbegin_const(&raw const (*instruction).variable_names);
        while {
            let a_2 = vector_string::rend_const(&raw const (*instruction).variable_names);
            op_ne_97f9(it, a_2)
        } {
            {
                rt::temp!(t_3, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"    *".as_ptr(),
                                ),
                                it.op_deref(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        {
                            Stack_string::Pop(t_3.p(), stack);
                            t_3.live()
                        },
                    ),
                    c";\n".as_ptr(),
                )
            };
            reverse_iterator___wrap_iter_const_string_ptr::op_inc(&raw mut it);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    ca_.Goto(".as_ptr(),
                ),
                &raw const (*instruction).destination,
            ),
            c");\n".as_ptr(),
        );
    }

    pub unsafe fn EmitInstruction_ReturnInstruction_ref(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack_string,
    ) {
        if *optional_Kind::op_deref(&raw mut (*this).linkage_) as i32 == Builtin::kVarArgsJavaScript as i32 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    ".as_ptr(),
                    ),
                    *CSAGenerator_ARGUMENTS_VARIABLE_STRING.p(),
                ),
                c".PopAndReturn(".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"    CodeStubAssembler(state_).Return(".as_ptr(),
            );
        }
        let mut values = rt::room!(vector_string);
        Stack_string::PopMany(&raw mut values, stack, (*instruction).count);
        let _values = rt::guard(&raw mut values);
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const values,
        );
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_PrintErrorInstruction_ref(
        this: *mut Self,
        instruction: *const PrintErrorInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    CodeStubAssembler(state_).PrintErr(".as_ptr(),
                    ),
                    {
                        StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
                        t_1.live()
                    },
                ),
                c");\n".as_ptr(),
            )
        };
    }

    pub unsafe fn EmitInstruction_AbortInstruction_ref(
        this: *mut Self,
        instruction: *const AbortInstruction,
        stack: *mut Stack_string,
    ) {
        match (*instruction).kind {
            abort_instruction_kind::kUnreachable => {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    CodeStubAssembler(state_).Unreachable();\n".as_ptr(),
                );
            }
            abort_instruction_kind::kDebugBreak => {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    CodeStubAssembler(state_).DebugBreak();\n".as_ptr(),
                );
            }
            abort_instruction_kind::kAssertionFailure => {
                let mut file = rt::room!(string);
                StringLiteralQuote(&raw mut file, SourceFileMap::PathFromV8Root((*instruction).pos.source));
                let _file = rt::guard(&raw mut file);
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    {\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      auto pos_stack = ca_.GetMacroSourcePositionStack();\n".as_ptr(),
                );
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"      pos_stack.push_back({".as_ptr(),
                                ),
                                &raw const file,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*instruction).pos.start.line.wrapping_add(1),
                    ),
                    c"});\n".as_ptr(),
                );
                {
                    rt::temp!(t_1, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"      CodeStubAssembler(state_).FailAssert(".as_ptr(),
                            ),
                            {
                                StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
                                t_1.live()
                            },
                        ),
                        c", pos_stack);\n".as_ptr(),
                    )
                };
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"    }\n".as_ptr(),
                );
            }
            _ => {}
        }
    }

    pub unsafe fn EmitInstruction_UnsafeCastInstruction_ref(
        this: *mut Self,
        instruction: *const UnsafeCastInstruction,
        stack: *mut Stack_string,
    ) {
        let mut str_ = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut str_,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_3.p(),
                                        c"ca_.UncheckedCast<".as_ptr(),
                                        {
                                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                t_4.p(),
                                                (*instruction).destination_type
                                            ));
                                            t_4.live()
                                        },
                                    );
                                    t_3.live()
                                },
                                c">(".as_ptr(),
                            );
                            t_2.live()
                        },
                        Stack_string::Top(stack),
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t_5, string);
            Stack_string::Poke(stack, Stack_string::AboveTop(stack).op_sub(1), {
                string::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const str_);
                t_5.live()
            });
        }
        TorqueCodeGenerator::SetDefinitionVariable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::GetValueDefinition(instruction),
            &raw const str_,
        );
    }

    pub unsafe fn EmitInstruction_LoadReferenceInstruction_ref(
        this: *mut Self,
        instruction: *const LoadReferenceInstruction,
        stack: *mut Stack_string,
    ) {
        rt::check!(
            !TypeBase::IsBuiltinPointerType((*instruction).type_ as *const TypeBase),
            V8_Fatal,
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadReferenceInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut offset = rt::room!(string);
        Stack_string::Pop(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack_string::Pop(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                c"  ".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(t_2.p(), (*instruction).type_));
                                t_2.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            )
        };
        {
            rt::temp!(t_3, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    ".as_ptr(),
                                            ),
                                            &raw const result_name,
                                        ),
                                        c" = CodeStubAssembler(state_).LoadReference<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_3.p(), (*instruction).type_));
                                        t_3.live()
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
            )
        };
    }

    pub unsafe fn EmitInstruction_StoreReferenceInstruction_ref(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack_string,
    ) {
        rt::check!(
            !TypeBase::IsBuiltinPointerType((*instruction).type_ as *const TypeBase),
            V8_Fatal,
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut value = rt::room!(string);
        Stack_string::Pop(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut offset = rt::room!(string);
        Stack_string::Pop(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack_string::Pop(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"    CodeStubAssembler(state_).StoreReference<".as_ptr(),
                                            ),
                                            {
                                                rt::ok!(Type::GetGeneratedTNodeTypeName(t_1.p(), (*instruction).type_));
                                                t_1.live()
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
            )
        };
    }
}

pub unsafe fn GetBitFieldSpecialization(ret: *mut string, container: *const Type, field: *const BitField) {
    let smi_tagged_type = Type::MatchUnaryGeneric(container, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
    let mut container_type = rt::room!(string);
    if smi_tagged_type.to_bool() {
        string::ctor_0(&raw mut container_type, c"uintptr_t".as_ptr(), rt::zeroed!(allocator_i8));
    } else {
        rt::ok!(((**(container as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(
            &raw mut container_type,
            container
        ));
    }
    let _container_type = rt::guard(&raw mut container_type);
    let offset: i32 = if smi_tagged_type.to_bool() {
        (*field).offset.wrapping_add(TargetArchitecture::SmiTagAndShiftSize())
    } else {
        (*field).offset
    };
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_1, string);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            (stream as *mut u8).add(16) as *mut ostream,
                                            c"base::BitField<".as_ptr(),
                                        ),
                                        {
                                            rt::ok!(((**((*field).name_and_type.type_ as *const *const Type_vtable))
                                                .GetConstexprGeneratedTypeName)(
                                                t_1.p(), (*field).name_and_type.type_
                                            ));
                                            t_1.live()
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
        )
    };
    stringstream::str__const(ret, stream);
}

impl CSAGenerator {
    pub unsafe fn EmitInstruction_LoadBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadBitFieldInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut bit_field_struct = rt::room!(string);
        Stack_string::Pop(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type = Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        let struct_is_pointer_size: bool = rt::ok!(IsPointerSizeIntegralType(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size = rt::ok!(IsPointerSizeIntegralType(field_type));
        let mut struct_word_type = rt::room!(string);
        string::ctor_0(
            &raw mut struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        let _struct_word_type = rt::guard(&raw mut struct_word_type);
        let mut decoder = rt::room!(string);
        string::ctor_0(
            &raw mut decoder,
            if struct_is_pointer_size {
                if field_is_pointer_size { c"DecodeWord".as_ptr() } else { c"DecodeWord32FromWord".as_ptr() }
            } else if field_is_pointer_size {
                c"DecodeWordFromWord32".as_ptr()
            } else {
                c"DecodeWord32".as_ptr()
            },
            rt::zeroed!(allocator_i8),
        );
        let _decoder = rt::guard(&raw mut decoder);
        {
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                c"  ".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(t_2.p(), field_type));
                                t_2.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            )
        };
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_4.p(),
                                c"ca_.BitcastTaggedToWordForTagAndSmiBits(".as_ptr(),
                                &raw const bit_field_struct,
                            );
                            t_4.live()
                        },
                        c")".as_ptr(),
                    );
                    t_3.live()
                })
            };
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_i8_char_traits_i8_allocator_i8(
                                                            op_shl_char_traits_i8_i8_ptr(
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
                                                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_5.p(), field_type));
                                                        t_5.live()
                                                    },
                                                ),
                                                c">(CodeStubAssembler(state_).".as_ptr(),
                                            ),
                                            &raw const decoder,
                                        ),
                                        c"<".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(GetBitFieldSpecialization(
                                            t_6.p(),
                                            struct_type,
                                            &raw const (*instruction).bit_field
                                        ));
                                        t_6.live()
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
            )
        };
    }

    pub unsafe fn EmitInstruction_StoreBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        let mut result_name = rt::room!(string);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &StoreBitFieldInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut value = rt::room!(string);
        Stack_string::Pop(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut bit_field_struct = rt::room!(string);
        Stack_string::Pop(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type = Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        let struct_is_pointer_size: bool = rt::ok!(IsPointerSizeIntegralType(struct_type)) || smi_tagged_type.to_bool();
        let field_is_pointer_size = rt::ok!(IsPointerSizeIntegralType(field_type));
        let mut struct_word_type = rt::room!(string);
        string::ctor_0(
            &raw mut struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        let _struct_word_type = rt::guard(&raw mut struct_word_type);
        let mut field_word_type = rt::room!(string);
        string::ctor_0(
            &raw mut field_word_type,
            if field_is_pointer_size { c"UintPtrT".as_ptr() } else { c"Uint32T".as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        let _field_word_type = rt::guard(&raw mut field_word_type);
        let mut encoder = rt::room!(string);
        string::ctor_0(
            &raw mut encoder,
            if struct_is_pointer_size {
                if field_is_pointer_size { c"UpdateWord".as_ptr() } else { c"UpdateWord32InWord".as_ptr() }
            } else if field_is_pointer_size {
                c"UpdateWordInWord32".as_ptr()
            } else {
                c"UpdateWord32".as_ptr()
            },
            rt::zeroed!(allocator_i8),
        );
        let _encoder = rt::guard(&raw mut encoder);
        {
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                c"  ".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(t_2.p(), struct_type));
                                t_2.live()
                            },
                        ),
                        c" ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c";\n".as_ptr(),
            )
        };
        if smi_tagged_type.to_bool() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_4.p(),
                                c"ca_.BitcastTaggedToWordForTagAndSmiBits(".as_ptr(),
                                &raw const bit_field_struct,
                            );
                            t_4.live()
                        },
                        c")".as_ptr(),
                    );
                    t_3.live()
                })
            };
        }
        let mut result_expression = rt::room!(string);
        {
            rt::temp!(t_17, string);
            rt::temp!(t_16, string);
            rt::temp!(t_18, string);
            rt::temp!(t_15, string);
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut result_expression,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_7.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_8.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_9.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_10.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_11.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_12.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_13.p(), {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_14.p(), {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(t_15.p(), {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_16.p(), {
                                                                op_add_i8_char_traits_i8_allocator_i8(t_17.p(), c"CodeStubAssembler(state_).".as_ptr(), &raw const encoder);
                                                                t_17.live()
                                                            }, c"<".as_ptr());
                                                            t_16.live()
                                                        }, {
                                                            rt::ok!(GetBitFieldSpecialization(t_18.p(), struct_type, &raw const (*instruction).bit_field));
                                                            t_18.live()
                                                        });
                                                        t_15.live()
                                                    }, c">(ca_.UncheckedCast<".as_ptr());
                                                    t_14.live()
                                                }, &raw const struct_word_type);
                                                t_13.live()
                                            }, c">(".as_ptr());
                                            t_12.live()
                                        }, &raw const bit_field_struct);
                                        t_11.live()
                                    }, c"), ca_.UncheckedCast<".as_ptr());
                                                            t_10.live()
                                                        },
                                                        &raw const field_word_type,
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
                rt::temp!(t_20, string);
                rt::temp!(t_19, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut result_expression, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_19.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_20.p(),
                                c"ca_.BitcastWordToTaggedSigned(".as_ptr(),
                                &raw const result_expression,
                            );
                            t_20.live()
                        },
                        c")".as_ptr(),
                    );
                    t_19.live()
                })
            };
        }
        {
            rt::temp!(t_21, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        c"    ".as_ptr(),
                                    ),
                                    &raw const result_name,
                                ),
                                c" = ca_.UncheckedCast<".as_ptr(),
                            ),
                            {
                                rt::ok!(Type::GetGeneratedTNodeTypeName(t_21.p(), struct_type));
                                t_21.live()
                            },
                        ),
                        c">(".as_ptr(),
                    ),
                    &raw const result_expression,
                ),
                c");\n".as_ptr(),
            )
        };
    }

    // static
    pub unsafe fn EmitCSAValue(result: *mut VisitResult, values: *const Stack_string, out: *mut ostream) {
        if !VisitResult::IsOnStack(result) {
            op_shl_i8_char_traits_i8_allocator_i8(out, VisitResult::constexpr_value(result));
        } else {
            let mut struct_type = Type::StructSupertype(VisitResult::type_(result));
            if struct_type.to_bool() {
                {
                    rt::temp!(t_1, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(out, {
                            rt::ok!(Type::GetGeneratedTypeName(
                                t_1.p(),
                                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                                    as *const Type
                            ));
                            t_1.live()
                        }),
                        c"{".as_ptr(),
                    )
                };
                let mut first: bool = true;
                let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                    *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
                ));
                for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
                    }
                    first = false;
                    {
                        rt::temp!(t_3, VisitResult);
                        rt::temp!(t_2, VisitResult);
                        rt::ok!(Self::EmitCSAValue(
                            {
                                rt::ok!(ProjectStructField(
                                    t_2.p(),
                                    {
                                        VisitResult::torque_ctor_VisitResult_ref_dcf38(t_3.p(), result);
                                        t_3.live()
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
                op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
            } else {
                {
                    rt::temp!(t_4, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(out, {
                                    rt::ok!(Type::GetGeneratedTypeName(t_4.p(), VisitResult::type_(result)));
                                    t_4.live()
                                }),
                                c"{".as_ptr(),
                            ),
                            Stack_string::Peek(values, (*VisitResult::stack_range(result)).begin()),
                        ),
                        c"}".as_ptr(),
                    )
                };
            }
        }
    }
}

pub static CSAGenerator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque12CSAGeneratorE", TorqueCodeGenerator_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGenerator_vtable {
    pub EmitSourcePosition: unsafe fn(*mut CSAGenerator, SourcePosition, bool),
    pub EmitInstruction: unsafe fn(*mut CSAGenerator, *const PushUninitializedInstruction, *mut Stack_string),
    pub EmitInstruction_2: unsafe fn(*mut CSAGenerator, *const PushBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_3: unsafe fn(*mut CSAGenerator, *const LoadReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_4: unsafe fn(*mut CSAGenerator, *const StoreReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_5: unsafe fn(*mut CSAGenerator, *const LoadBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_6: unsafe fn(*mut CSAGenerator, *const StoreBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_7: unsafe fn(*mut CSAGenerator, *const CallCsaMacroInstruction, *mut Stack_string),
    pub EmitInstruction_8: unsafe fn(*mut CSAGenerator, *const CallIntrinsicInstruction, *mut Stack_string),
    pub EmitInstruction_9: unsafe fn(*mut CSAGenerator, *const NamespaceConstantInstruction, *mut Stack_string),
    pub EmitInstruction_10: unsafe fn(*mut CSAGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack_string),
    pub EmitInstruction_11: unsafe fn(*mut CSAGenerator, *const CallBuiltinInstruction, *mut Stack_string),
    pub EmitInstruction_12: unsafe fn(*mut CSAGenerator, *const CallRuntimeInstruction, *mut Stack_string),
    pub EmitInstruction_13: unsafe fn(*mut CSAGenerator, *const CallBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_14: unsafe fn(*mut CSAGenerator, *const BranchInstruction, *mut Stack_string),
    pub EmitInstruction_15: unsafe fn(*mut CSAGenerator, *const ConstexprBranchInstruction, *mut Stack_string),
    pub EmitInstruction_16: unsafe fn(*mut CSAGenerator, *const GotoInstruction, *mut Stack_string),
    pub EmitInstruction_17: unsafe fn(*mut CSAGenerator, *const GotoExternalInstruction, *mut Stack_string),
    pub EmitInstruction_18: unsafe fn(*mut CSAGenerator, *const MakeLazyNodeInstruction, *mut Stack_string),
    pub EmitInstruction_19: unsafe fn(*mut CSAGenerator, *const ReturnInstruction, *mut Stack_string),
    pub EmitInstruction_20: unsafe fn(*mut CSAGenerator, *const PrintErrorInstruction, *mut Stack_string),
    pub EmitInstruction_21: unsafe fn(*mut CSAGenerator, *const AbortInstruction, *mut Stack_string),
    pub EmitInstruction_22: unsafe fn(*mut CSAGenerator, *const UnsafeCastInstruction, *mut Stack_string),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage_: optional_Kind,
}

impl rt::Destroy for CSAGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CSAGenerator) { CSAGenerator::dtor(this) }
}

pub static CSAGenerator_VTABLE: rt::Const<(rt::VTable<CSAGenerator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CSAGenerator_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CSAGenerator_vtable {
        EmitSourcePosition: CSAGenerator::EmitSourcePosition,
        EmitInstruction: CSAGenerator::EmitInstruction_PushUninitializedInstruction_ref,
        EmitInstruction_2: CSAGenerator::EmitInstruction_PushBuiltinPointerInstruction_ref,
        EmitInstruction_3: CSAGenerator::EmitInstruction_LoadReferenceInstruction_ref,
        EmitInstruction_4: CSAGenerator::EmitInstruction_StoreReferenceInstruction_ref,
        EmitInstruction_5: CSAGenerator::EmitInstruction_LoadBitFieldInstruction_ref,
        EmitInstruction_6: CSAGenerator::EmitInstruction_StoreBitFieldInstruction_ref,
        EmitInstruction_7: CSAGenerator::EmitInstruction_CallCsaMacroInstruction_ref,
        EmitInstruction_8: CSAGenerator::EmitInstruction_CallIntrinsicInstruction_ref,
        EmitInstruction_9: CSAGenerator::EmitInstruction_NamespaceConstantInstruction_ref,
        EmitInstruction_10: CSAGenerator::EmitInstruction_CallCsaMacroAndBranchInstruction_ref,
        EmitInstruction_11: CSAGenerator::EmitInstruction_CallBuiltinInstruction_ref,
        EmitInstruction_12: CSAGenerator::EmitInstruction_CallRuntimeInstruction_ref,
        EmitInstruction_13: CSAGenerator::EmitInstruction_CallBuiltinPointerInstruction_ref,
        EmitInstruction_14: CSAGenerator::EmitInstruction_BranchInstruction_ref,
        EmitInstruction_15: CSAGenerator::EmitInstruction_ConstexprBranchInstruction_ref,
        EmitInstruction_16: CSAGenerator::EmitInstruction,
        EmitInstruction_17: CSAGenerator::EmitInstruction_GotoExternalInstruction_ref,
        EmitInstruction_18: CSAGenerator::EmitInstruction_MakeLazyNodeInstruction_ref,
        EmitInstruction_19: CSAGenerator::EmitInstruction_ReturnInstruction_ref,
        EmitInstruction_20: CSAGenerator::EmitInstruction_PrintErrorInstruction_ref,
        EmitInstruction_21: CSAGenerator::EmitInstruction_AbortInstruction_ref,
        EmitInstruction_22: CSAGenerator::EmitInstruction_UnsafeCastInstruction_ref,
    },
},));

impl CSAGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TorqueCodeGenerator::dtor(this as *mut TorqueCodeGenerator); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut ostream, linkage: optional_Kind) {
        TorqueCodeGenerator::ctor(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const CSAGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).linkage_ = linkage;
    }
}

pub static CSAGenerator_ARGUMENTS_VARIABLE_STRING: rt::Const<*const i8> = rt::Const::new(c"arguments".as_ptr());
