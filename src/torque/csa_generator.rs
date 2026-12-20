// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/csa-generator.cc, src/torque/csa-generator.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_92fb3, reverse_iterator, reverse_iterator___wrap_iter_const_string_ptr,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Stack_string};
use crate::lib::__vector::vector::{
    LabelDeclarationVector, __Cr_vector_Block_ptr_27b0a, vector_Field, vector_Instruction, vector_const_Type_ptr,
    vector_string, vector_vector_string,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::base::iterator::{base_Reversed_T_104_62a3b, iterator_range_6e64};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__algorithm::reverse::reverse___wrap_iter_string_ptr;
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
    ProjectStructField, Signature, StructType, Type, TypeBase, Type_vtable, VisitResult, op_shl,
};
use crate::src::torque::utils::{
    BottomOffset, PrintCommaSeparatedList_vector_string, ReportError,
    ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95, ReportError_i8_array_ref_usize_ref_95,
    ReportError_string, Stack, StringLiteralQuote,
};

impl CSAGenerator {
    pub unsafe fn EmitGraph(
        ret: *mut optional_Stack_string,
        this: *mut Self,
        parameters: *mut Stack<basic_string<i8>>,
    ) {
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(parameters)) {
            TorqueCodeGenerator::SetDefinitionVariable(
                this as *mut TorqueCodeGenerator,
                &DefinitionLocation::Parameter(i.offset),
                Stack::<basic_string<i8>>::Peek(parameters, i),
            );
            BottomOffset::op_inc(&raw mut i);
        }
        let range_1: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(
            __Cr_vector_Block_ptr_27b0a::begin_const(range_1).__i_,
            __Cr_vector_Block_ptr_27b0a::end_const(range_1).__i_,
        ) {
            if Block::IsDead(block) {
                continue;
            }
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"  compiler::CodeAssemblerParameterizedLabel<".as_ptr(),
            );
            let mut first = true;
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack::<*const Type>::AboveTop(Block::InputTypes(block))) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack::<DefinitionLocation>::Peek(Block::InputDefinitions(block), i),
                    block,
                ) {
                    if !first {
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        );
                    }
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            {
                                rt::ok!(Type::GetGeneratedTNodeTypeName(
                                    t_1.p(),
                                    *Stack::<*const Type>::Peek(Block::InputTypes(block), i)
                                ));
                                t_1.live()
                            },
                        );
                    }
                    first = false;
                }
                BottomOffset::op_inc(&raw mut i);
            }
            {
                rt::temp!(t_2, basic_string<i8>);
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
                );
            }
        }
        Self::EmitInstruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg_))).0,
            parameters,
        );
        let range_2: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(
            __Cr_vector_Block_ptr_27b0a::begin_const(range_2).__i_,
            __Cr_vector_Block_ptr_27b0a::end_const(range_2).__i_,
        ) {
            if ControlFlowGraph::end((*this).base.cfg_).__Cr_to_bool_const_b2e93()
                && *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_cb595(&mut ControlFlowGraph::end(
                    (*this).base.cfg_,
                )) == block
            {
                continue;
            }
            if Block::IsDead(block) {
                continue;
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            // Redirect the output of non-declarations into a buffer and only output
            // declarations right away.
            rt::local!(out_buffer, stringstream);
            stringstream::ctor(out_buffer);
            let _out_buffer = rt::guard(out_buffer);
            let old_out = (*this).base.out_;
            (*this).base.out_ = (out_buffer as *mut u8).add(16) as *mut ostream;
            {
                rt::temp!(t_3, basic_string<i8>);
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
                );
            }
            {
                rt::temp!(t_4, Stack<basic_string<i8>>);
                rt::ok!(Self::EmitBlock(t_4.p(), this, block));
                t_4.live();
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
            // All declarations have been printed now, so we can append the buffered
            // output and redirect back to the original output stream.
            (*this).base.out_ = old_out;
            {
                rt::temp!(t_5, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    stringstream::str__const(t_5.p(), out_buffer);
                    t_5.live()
                });
            }
        }
        if ControlFlowGraph::end((*this).base.cfg_).__Cr_to_bool_const_b2e93() {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
            *ret = {
                let mut t_7 = rt::room!(__Cr_optional_15d95<*mut Block>);
                rt::temp!(t_6, Stack<basic_string<i8>>);
                optional_Stack_string::__Cr_new_T_389_860bb({
                    rt::ok!(Self::EmitBlock(
                        t_6.p(),
                        this,
                        *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_cb595({
                            t_7 = ControlFlowGraph::end((*this).base.cfg_);
                            &raw mut t_7
                        })
                    ));
                    t_6.live()
                })
            };
            return;
        }
        *ret = optional_Stack_string::__Cr_new_nullopt_t_77985(nullopt);
    }

    pub unsafe fn EmitBlock(ret: *mut Stack<basic_string<i8>>, this: *mut Self, block: *const Block) {
        *ret = Stack::<basic_string<i8>>::new();
        let _stack = rt::guard(ret);
        rt::local!(phi_names, stringstream);
        stringstream::ctor(phi_names);
        let _phi_names = rt::guard(phi_names);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<*const Type>::AboveTop(Block::InputTypes(block))) {
            let def: *const DefinitionLocation = Stack::<DefinitionLocation>::Peek(Block::InputDefinitions(block), i);
            {
                rt::temp!(t_1, basic_string<i8>);
                Stack::<basic_string<i8>>::Push(ret, {
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, def);
                    t_1.live()
                });
            }
            if DefinitionLocation::IsPhiFromBlock(def, block) {
                {
                    rt::temp!(t_2, basic_string<i8>);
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
                                            *Stack::<*const Type>::Peek(Block::InputTypes(block), i)
                                        ));
                                        t_2.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::Top(ret),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((phi_names as *mut u8).add(16) as *mut ostream, c", &".as_ptr()),
                    Stack::<basic_string<i8>>::Top(ret),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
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
            );
        }
        let range_1: *const vector_Instruction = Block::instructions_const(block);
        for instruction in
            rt::each(vector_Instruction::begin_const(range_1).__i_, vector_Instruction::end_const(range_1).__i_)
        {
            rt::ok!(TorqueCodeGenerator::EmitInstruction(this as *mut TorqueCodeGenerator, instruction, ret));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn EmitSourcePosition(this: *mut Self, pos: SourcePosition, always_emit: bool) {
        rt::local!(file, basic_string<i8>);
        SourceFileMap::AbsolutePath(file, pos.source);
        let _file = rt::guard(file);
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
                            file,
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // TODO(turbofan): This can trigger an error in CSA if it is used. Instead, we
        // should prevent usage of uninitialized in the type system. This
        // requires "if constexpr" being evaluated at Torque time.
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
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
            rt::temp!(t_3, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const str_);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_1, basic_string<i8>);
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
            rt::temp!(t_2, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const str_);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let type_: *const Type = Value::type_((*instruction).constant as *const Value);
        let mut results: vector_string = vector_string::new();
        let _results = rt::guard(&raw mut results);
        rt::local!(lowered, vector_const_Type_ptr);
        rt::ok!(LowerType(lowered, type_));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(lowered) {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                        t_2 = NamespaceConstantInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
            {
                rt::temp!(t_3, basic_string<i8>);
                Stack::<basic_string<i8>>::Push(stack, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), vector_string::back(&raw mut results));
                    t_3.live()
                });
            }
            {
                rt::temp!(t_4, basic_string<i8>);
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
                                        *vector_const_Type_ptr::op_index_const(lowered, i)
                                    ));
                                    t_4.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::StructSupertype(type_).__Cr_to_bool_const_b2e93() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if vector_string::size(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::op_index(&raw mut results, 0),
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
        if Type::StructSupertype(type_).__Cr_to_bool_const_b2e93() {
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        *ret = vector_string::new();
        let _args = rt::guard(ret);
        let range_1: iterator_range_6e64 = base_Reversed_T_104_62a3b::<*const Type>(parameter_types);
        let mut begin_1: reverse_iterator<__wrap_iter<*const *const Type>> = range_1.base_begin_const_9c209();
        let end_1: reverse_iterator<__wrap_iter<*const *const Type>> = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_92fb3::<*const Type>(begin_1, end_1) {
            let type_ = *begin_1.__Cr_op_deref_const_74643();
            if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                vector_string::__Cr_push_back_string_ref_dcb97(ret, vector_string::back(constexpr_arguments));
                vector_string::__Cr_pop_back_d0901(constexpr_arguments);
            } else {
                rt::local!(s, stringstream);
                stringstream::ctor(s);
                let _s = rt::guard(s);
                let slot_count: usize = rt::ok!(LoweredSlotCount(type_));
                rt::local!(arg, VisitResult);
                VisitResult::ctor_Type_ptr_StackRange(
                    arg,
                    type_,
                    Stack::<basic_string<i8>>::TopRange(stack, slot_count),
                );
                let _arg = rt::guard(arg);
                {
                    rt::temp!(t_1, VisitResult);
                    rt::ok!(Self::EmitCSAValue(
                        {
                            VisitResult::torque_ctor_VisitResult_ref_dcf38(t_1.p(), arg);
                            t_1.live()
                        },
                        stack,
                        (s as *mut u8).add(16) as *mut ostream
                    ));
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                        stringstream::str__const(t_2.p(), s);
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t_3, vector_string);
                    Stack::<basic_string<i8>>::torque_PopMany_usize_92dbf(t_3.p(), stack, slot_count);
                    t_3.live();
                }
            }
            reverse_iterator::<__wrap_iter<*const *const Type>>::__Cr_op_inc_51e05(&raw mut begin_1);
        }
        reverse___wrap_iter_string_ptr(vector_string::begin(ret), vector_string::end(ret));
        core::mem::forget(_args);
    }

    pub unsafe fn EmitInstruction_CallIntrinsicInstruction_ref(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            parameter_types,
            &raw const (*Callable::signature((*instruction).intrinsic as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                args,
                this,
                parameter_types,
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
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::ctor_Stack_string_ref(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        let return_type = (*Callable::signature((*instruction).intrinsic as *const Callable)).return_type;
        let mut results: vector_string = vector_string::new();
        let _results = rt::guard(&raw mut results);
        rt::local!(lowered, vector_const_Type_ptr);
        rt::ok!(LowerType(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(lowered) {
            {
                let mut t_3 = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallIntrinsicInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                Stack::<basic_string<i8>>::Push(stack, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_4.p(), vector_string::back(&raw mut results));
                    t_4.live()
                });
            }
            {
                rt::temp!(t_5, basic_string<i8>);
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
                                        *vector_const_Type_ptr::op_index_const(lowered, i)
                                    ));
                                    t_5.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if Type::StructSupertype(return_type).__Cr_to_bool_const_b2e93() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c") = ".as_ptr());
        } else if vector_string::size(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::op_index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%RawDownCast".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(parameter_types) != 1 {
                {
                    ReportError::<42>(c"%RawDownCast must take a single parameter".as_ptr() as *const [i8; 42]);
                    return rt::nothing();
                };
            }
            let original_type = *vector_const_Type_ptr::op_index(parameter_types, 0);
            let is_subtype = ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(return_type, original_type)
                || (original_type == rt::ok!(TypeOracle::GetUninitializedHeapObjectType())
                    && ((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(
                        return_type,
                        rt::ok!(TypeOracle::GetHeapObjectType()),
                    ));
            if !is_subtype {
                {
                    ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95::<21, 22>(
                        c"%RawDownCast error: ".as_ptr() as *const [i8; 21],
                        return_type,
                        c" is not a subtype of ".as_ptr() as *const [i8; 22],
                        original_type,
                    );
                    return rt::nothing();
                };
            }
            if {
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                !Type::StructSupertype(original_type).__Cr_to_bool_const_b2e93()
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
                        rt::temp!(t_8, basic_string<i8>);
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
                        );
                    }
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            if !vector_const_Type_ptr::empty(parameter_types) {
                {
                    ReportError::<46>(c"%GetClassMapConstant must not take parameters".as_ptr() as *const [i8; 46]);
                    return rt::nothing();
                };
            }
            if vector_const_Type_ptr::size(&raw const (*instruction).specialization_types) != 1 {
                {
                    ReportError::<74>(
                        c"%GetClassMapConstant must take a single class as specialization parameter".as_ptr()
                            as *const [i8; 74],
                    );
                    return rt::nothing();
                };
            }
            let class_type: *const ClassType = ClassType::torque_DynamicCast_TypeBase_ptr_1698a(
                *vector_const_Type_ptr::op_index_const(&raw const (*instruction).specialization_types, 0)
                    as *const TypeBase,
            );
            if class_type.is_null() {
                {
                    ReportError::<54>(
                        c"%GetClassMapConstant must take a class type parameter".as_ptr() as *const [i8; 54]
                    );
                    return rt::nothing();
                };
            }
            // If the class isn't actually used as the parameter to a TNode,
            // then we can't rely on the class existing in C++ or being of the same
            // type (e.g. it could be a template), so don't use the template CSA
            // machinery for accessing the class' map.
            let mut class_name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t_9, basic_string<i8>);
                if !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    AggregateType::name(class_type as *const AggregateType),
                    {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_9.p(), class_type as *const Type));
                        t_9.live()
                    },
                ) {
                    <basic_string<i8>>::ctor_0(&raw mut class_name, c"void".as_ptr(), rt::zeroed!(allocator<i8>));
                } else {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                        &raw mut class_name,
                        AggregateType::name(class_type as *const AggregateType),
                    );
                }
            }
            let _class_name = rt::guard(&raw mut class_name);
            {
                rt::temp!(t_12, basic_string<i8>);
                rt::temp!(t_11, basic_string<i8>);
                rt::temp!(t_10, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_10.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_11.p(),
                                {
                                    <basic_string<i8>>::ctor_0(
                                        t_12.p(),
                                        c"CodeStubAssembler(state_).GetClassMapConstant<".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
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
                });
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(parameter_types) != 1
                || !{
                    let this_13 = *vector_const_Type_ptr::op_index(parameter_types, 0);
                    ((**(this_13 as *const *const Type_vtable)).IsConstexpr)(this_13)
                }
            {
                {
                    ReportError::<64>(
                        c"%FromConstexpr must take a single parameter with constexpr type".as_ptr() as *const [i8; 64]
                    );
                    return rt::nothing();
                };
            }
            if ((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) {
                {
                    ReportError::<48>(c"%FromConstexpr must return a non-constexpr type".as_ptr() as *const [i8; 48]);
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
                    ReportError::<84>(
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
                rt::local!(s, stringstream);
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
                    rt::temp!(t_14, basic_string<i8>);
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
                rt::temp!(t_15, basic_string<i8>);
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
        PrintCommaSeparatedList_vector_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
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
        if Type::StructSupertype(return_type).__Cr_to_bool_const_b2e93() {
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                args,
                this,
                parameter_types,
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
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::ctor_Stack_string_ref(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        let mut results: vector_string = vector_string::new();
        let _results = rt::guard(&raw mut results);
        rt::local!(lowered, vector_const_Type_ptr);
        rt::ok!(LowerType(lowered, return_type));
        let _lowered = rt::guard(lowered);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(lowered) {
            {
                let mut t_3 = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallCsaMacroInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    t_2.live()
                });
            }
            {
                rt::temp!(t_4, basic_string<i8>);
                Stack::<basic_string<i8>>::Push(stack, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_4.p(), vector_string::back(&raw mut results));
                    t_4.live()
                });
            }
            {
                rt::temp!(t_5, basic_string<i8>);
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
                                        *vector_const_Type_ptr::op_index_const(lowered, i)
                                    ));
                                    t_5.live()
                                },
                            ),
                            c"> ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Top(stack),
                    ),
                    c";\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        rt::local!(catch_name, basic_string<i8>);
        Self::PreCallableExceptionPreparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        let needs_flattening: bool =
            Type::StructSupertype(return_type).base.base.base.base.base.__Cr_has_value_const_bef97();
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
        } else if vector_string::size(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::op_index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        }
        let extern_macro: *mut ExternMacro =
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
                rt::temp!(t_6, basic_string<i8>);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    args,
                    __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::begin(args)),
                    {
                        <basic_string<i8>>::ctor_0(t_6.p(), c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::ExternalName((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        PrintCommaSeparatedList_vector_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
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
            catch_name,
            return_type,
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::GetExceptionObjectDefinition(instruction)),
        );
    }

    pub unsafe fn EmitInstruction_CallCsaMacroAndBranchInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                args,
                this,
                parameter_types,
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
        let _args = rt::guard(args);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::ctor_Stack_string_ref(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        let mut results: vector_string = vector_string::new();
        let _results = rt::guard(&raw mut results);
        let return_type = (*Callable::signature((*instruction).macro_ as *const Callable)).return_type;
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            rt::local!(lowered, vector_const_Type_ptr);
            rt::ok!(LowerType(lowered, return_type));
            let _lowered = rt::guard(lowered);
            let mut i: usize = 0;
            while i < vector_const_Type_ptr::size(lowered) {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, basic_string<i8>);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut results, {
                        TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t_3 = CallCsaMacroAndBranchInstruction::GetValueDefinition(instruction, i);
                            &raw const t_3
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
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
                                            *vector_const_Type_ptr::op_index_const(lowered, i)
                                        ));
                                        t_4.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector_string::back(&raw mut results),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        let mut label_names: vector_string = vector_string::new();
        let _label_names = rt::guard(&raw mut label_names);
        let mut var_names: vector_vector_string = vector_vector_string::new();
        let _var_names = rt::guard(&raw mut var_names);
        let labels = &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).labels;
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(labels) {
            {
                rt::local!(label_parameters, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
                    label_parameters,
                    &raw const (*LabelDeclarationVector::op_index_const(labels, i)).types,
                );
                let _label_parameters = rt::guard(label_parameters);
                {
                    rt::temp!(t_5, basic_string<i8>);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut label_names, {
                        TorqueCodeGenerator::FreshLabelName(t_5.p(), this as *mut TorqueCodeGenerator);
                        t_5.live()
                    });
                }
                vector_vector_string::__Cr_push_back_T_8c12b(
                    &raw mut var_names,
                    &mut rt::scoped(vector_string::new()).0,
                );
                let mut j: usize = 0;
                while j < vector_const_Type_ptr::size(label_parameters) {
                    {
                        rt::temp!(t_6, basic_string<i8>);
                        vector_string::__Cr_push_back_string_ref_dcb97(
                            vector_vector_string::op_index(&raw mut var_names, i),
                            {
                                TorqueCodeGenerator::FreshNodeName(t_6.p(), this as *mut TorqueCodeGenerator);
                                t_6.live()
                            },
                        );
                    }
                    let def: DefinitionLocation =
                        rt::ok!(CallCsaMacroAndBranchInstruction::GetLabelValueDefinition(instruction, i, j));
                    {
                        rt::temp!(t_7, basic_string<i8>);
                        TorqueCodeGenerator::SetDefinitionVariable(this as *mut TorqueCodeGenerator, &raw const def, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_7.p(),
                                vector_string::back(vector_vector_string::op_index(&raw mut var_names, i)),
                                c".value()".as_ptr(),
                            );
                            t_7.live()
                        });
                    }
                    {
                        rt::temp!(t_8, basic_string<i8>);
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
                                                *vector_const_Type_ptr::op_index(label_parameters, j)
                                            ));
                                            t_8.live()
                                        },
                                    ),
                                    c"> ".as_ptr(),
                                ),
                                vector_string::op_index(vector_vector_string::op_index(&raw mut var_names, i), j),
                            ),
                            c"(&ca_);\n".as_ptr(),
                        );
                    }
                    j = j.wrapping_add(1);
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    compiler::CodeAssemblerLabel ".as_ptr(),
                        ),
                        vector_string::op_index(&raw mut label_names, i),
                    ),
                    c"(&ca_);\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        rt::local!(catch_name, basic_string<i8>);
        Self::PreCallableExceptionPreparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    ".as_ptr());
        if vector_string::size(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::op_index(&raw mut results, 0),
                ),
                c" = ".as_ptr(),
            );
        } else if vector_string::size(&raw const results) > 1 {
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
        let extern_macro: *mut ExternMacro =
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
                rt::temp!(t_9, basic_string<i8>);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    args,
                    __wrap_iter::<*const basic_string<i8>>::new_T_56(vector_string::begin(args)),
                    {
                        <basic_string<i8>>::ctor_0(t_9.p(), c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_9.live()
                    },
                );
            }
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Callable::ExternalName((*instruction).macro_ as *const Callable),
            ),
            c"(".as_ptr(),
        );
        PrintCommaSeparatedList_vector_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        let mut first: bool = vector_string::empty(args);
        let mut i: usize = 0;
        while i < vector_string::size(&raw const label_names) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"&".as_ptr()),
                vector_string::op_index(&raw mut label_names, i),
            );
            first = false;
            let mut j: usize = 0;
            while j < vector_string::size(vector_vector_string::op_index(&raw mut var_names, i)) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", &".as_ptr(),
                    ),
                    vector_string::op_index(vector_vector_string::op_index(&raw mut var_names, i), j),
                );
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        if Type::StructSupertype(return_type).__Cr_to_bool_const_b2e93() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c").Flatten();\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        Self::PostCallableExceptionPreparation(
            this,
            catch_name,
            return_type,
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::GetExceptionObjectDefinition(instruction)),
        );
        if (*instruction).return_continuation.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_10, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    ca_.Goto(&".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_10.p(),
                            this as *mut TorqueCodeGenerator,
                            *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_const_d5249(
                                &raw const (*instruction).return_continuation,
                            ),
                        );
                        t_10.live()
                    },
                );
            }
            let input_definitions: *const Stack<DefinitionLocation> =
                Block::InputDefinitions(*__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_const_d5249(
                    &raw const (*instruction).return_continuation,
                ));
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack::<DefinitionLocation>::AboveTop(input_definitions)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack::<DefinitionLocation>::Peek(input_definitions, i),
                    *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_const_d5249(
                        &raw const (*instruction).return_continuation,
                    ),
                ) {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        ),
                        if i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
                            Stack::<basic_string<i8>>::Peek(stack, i)
                        } else {
                            vector_string::op_index(&raw mut results, i.offset)
                        },
                    );
                }
                BottomOffset::op_inc(&raw mut i);
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
        let mut l: usize = 0;
        while l < vector_string::size(&raw const label_names) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"    if (".as_ptr(),
                    ),
                    vector_string::op_index(&raw mut label_names, l),
                ),
                c".is_used()) {\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      ca_.Bind(&".as_ptr(),
                    ),
                    vector_string::op_index(&raw mut label_names, l),
                ),
                c");\n".as_ptr(),
            );
            {
                rt::temp!(t_11, basic_string<i8>);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"      ca_.Goto(&".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(
                            t_11.p(),
                            this as *mut TorqueCodeGenerator,
                            *__Cr_vector_Block_ptr_27b0a::op_index_const(&raw const (*instruction).label_blocks, l),
                        );
                        t_11.live()
                    },
                );
            }
            let label_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions(
                *__Cr_vector_Block_ptr_27b0a::op_index_const(&raw const (*instruction).label_blocks, l),
            );
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack::<DefinitionLocation>::Peek(label_definitions, i),
                    *__Cr_vector_Block_ptr_27b0a::op_index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c", ".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Peek(stack, i),
                    );
                }
                BottomOffset::op_inc(&raw mut i);
            }
            let mut k: usize = 0;
            while k < vector_string::size(vector_vector_string::op_index(&raw mut var_names, l)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack::<DefinitionLocation>::Peek(label_definitions, i),
                    *__Cr_vector_Block_ptr_27b0a::op_index_const(&raw const (*instruction).label_blocks, l),
                ) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c", ".as_ptr(),
                            ),
                            vector_string::op_index(vector_vector_string::op_index(&raw mut var_names, l), k),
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(parameter_types, vector_const_Type_ptr);
        vector_const_Type_ptr::__Cr_ctor_T_7b1d7(
            parameter_types,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
        );
        let _parameter_types = rt::guard(parameter_types);
        rt::local!(args, vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArgumentsCommon(
                args,
                this,
                parameter_types,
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
        let _args = rt::guard(args);
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        {
            rt::temp!(t_2, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const result_name);
                t_2.live()
            });
        }
        {
            rt::temp!(t_3, basic_string<i8>);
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
            );
        }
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
        let mut first = true;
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
        if !vector_string::empty(args) {
            if !first {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
            PrintCommaSeparatedList_vector_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"); };\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_CallBuiltinInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack::<basic_string<i8>>::torque_PopMany_usize_92dbf(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        rt::local!(result_types, vector_const_Type_ptr);
        rt::ok!(LowerType(result_types, (*Callable::signature((*instruction).builtin as *const Callable)).return_type));
        let _result_types = rt::guard(result_types);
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
            for argument in
                rt::each(vector_string::begin(&raw mut arguments).__i_, vector_string::end(&raw mut arguments).__i_)
            {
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
            rt::local!(result_names, vector_string);
            vector_string::__Cr_ctor_usize_18c1d(result_names, vector_const_Type_ptr::size(result_types));
            let _result_names = rt::guard(result_names);
            let mut i: usize = 0;
            while i < vector_const_Type_ptr::size(result_types) {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_1, basic_string<i8>);
                    TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                        t_3 = CallBuiltinInstruction::GetValueDefinition(instruction, i);
                        &raw const t_3
                    });
                    let a_2 = t_1.live();
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(vector_string::op_index(result_names, i), a_2);
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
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
                                            *vector_const_Type_ptr::op_index(result_types, i)
                                        ));
                                        t_4.live()
                                    },
                                ),
                                c"> ".as_ptr(),
                            ),
                            vector_string::op_index(result_names, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
                i = i.wrapping_add(1);
            }
            rt::local!(lhs_name, basic_string<i8>);
            <basic_string<i8>>::ctor(lhs_name);
            let _lhs_name = rt::guard(lhs_name);
            rt::local!(lhs_type, basic_string<i8>);
            <basic_string<i8>>::ctor(lhs_type);
            let _lhs_type = rt::guard(lhs_type);
            match vector_const_Type_ptr::size(result_types) {
                0 => {
                    // If a builtin call is annotated to never return, it has 0 return
                    // types (defining true void builtins is not allowed).
                }
                1 => {
                    <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                        lhs_name,
                        vector_string::op_index(result_names, 0),
                    );
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(lhs_type, {
                            rt::ok!(Type::GetGeneratedTNodeTypeName(
                                t_5.p(),
                                *vector_const_Type_ptr::op_index(result_types, 0)
                            ));
                            t_5.live()
                        });
                    }
                }
                2 => {
                    // If a builtin returns two values, the return type is represented as a
                    // TNode containing a pair. We need a temporary place to store that
                    // result so we can unpack it into separate TNodes.
                    {
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(lhs_name, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_6.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_7.p(),
                                        vector_string::op_index(result_names, 0),
                                        c"_and_".as_ptr(),
                                    );
                                    t_7.live()
                                },
                                vector_string::op_index(result_names, 1),
                            );
                            t_6.live()
                        });
                    }
                    {
                        rt::temp!(t_12, basic_string<i8>);
                        rt::temp!(t_11, basic_string<i8>);
                        rt::temp!(t_10, basic_string<i8>);
                        rt::temp!(t_13, basic_string<i8>);
                        rt::temp!(t_9, basic_string<i8>);
                        rt::temp!(t_8, basic_string<i8>);
                        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(lhs_type, {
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
                                                                *vector_const_Type_ptr::op_index(result_types, 0)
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
                                                *vector_const_Type_ptr::op_index(result_types, 1)
                                            ));
                                            t_13.live()
                                        },
                                    );
                                    t_9.live()
                                },
                                c">".as_ptr(),
                            );
                            t_8.live()
                        });
                    }
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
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
                        ReportError_i8_array_ref_usize_ref_95::<66>(
                            c"Torque can only call builtins that return one or two values, not ".as_ptr()
                                as *const [i8; 66],
                            &mut vector_const_Type_ptr::size(result_types),
                        );
                        return rt::nothing();
                    };
                }
            }
            rt::local!(catch_name, basic_string<i8>);
            Self::PreCallableExceptionPreparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::local!(pre_call_stack, Stack<basic_string<i8>>);
            Stack::<basic_string<i8>>::ctor_Stack_string_ref(pre_call_stack, stack);
            let _pre_call_stack = rt::guard(pre_call_stack);
            for name in rt::each(vector_string::begin(result_names).__i_, vector_string::end(result_names).__i_) {
                {
                    rt::temp!(t_14, basic_string<i8>);
                    Stack::<basic_string<i8>>::Push(stack, {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_14.p(), name);
                        t_14.live()
                    });
                }
            }
            // Currently we don't support calling javascript builtins directly. If ever
            // needed, supporting that should be as easy as generating a call to
            // CodeStubAssembler::CallJSBuiltin here though.
            if vector_const_Type_ptr::empty(result_types) {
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
                        lhs_name,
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
                            lhs_type,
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
            for argument in
                rt::each(vector_string::begin(&raw mut arguments).__i_, vector_string::end(&raw mut arguments).__i_)
            {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    argument,
                );
            }
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
            if vector_const_Type_ptr::size(result_types) > 1 {
                let mut i: usize = 0;
                while i < vector_const_Type_ptr::size(result_types) {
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
                                            vector_string::op_index(result_names, i),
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
                    i = i.wrapping_add(1);
                }
            }
            Self::PostCallableExceptionPreparation(
                this,
                catch_name,
                if vector_const_Type_ptr::empty(result_types) {
                    rt::ok!(TypeOracle::GetVoidType())
                } else {
                    *vector_const_Type_ptr::op_index(result_types, 0)
                },
                (*instruction).catch_block,
                pre_call_stack,
                &rt::ok!(CallBuiltinInstruction::GetExceptionObjectDefinition(instruction)),
            );
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack::<basic_string<i8>>::torque_PopMany_usize_92dbf(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let mut function = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut function, stack);
        let _function = rt::guard(&raw mut function);
        rt::local!(result_types, vector_const_Type_ptr);
        rt::ok!(LowerType(result_types, BuiltinPointerType::return_type((*instruction).type_)));
        let _result_types = rt::guard(result_types);
        if vector_const_Type_ptr::size(result_types) != 1 {
            {
                ReportError::<38>(c"builtins must have exactly one result".as_ptr() as *const [i8; 38]);
                return rt::nothing();
            };
        }
        if (*instruction).is_tailcall {
            {
                ReportError::<49>(c"tail-calls to builtin pointers are not supported".as_ptr() as *const [i8; 49]);
                return rt::nothing();
            };
        }
        {
            let mut t_2 = rt::room!(DefinitionLocation);
            rt::temp!(t_1, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, {
                    t_2 = CallBuiltinPointerInstruction::GetValueDefinition(instruction, 0);
                    &raw const t_2
                });
                t_1.live()
            });
        }
        rt::local!(generated_type, basic_string<i8>);
        rt::ok!(Type::GetGeneratedTNodeTypeName(generated_type, *vector_const_Type_ptr::op_index(result_types, 0)));
        let _generated_type = rt::guard(generated_type);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                            c"  TNode<".as_ptr(),
                        ),
                        generated_type,
                    ),
                    c"> ".as_ptr(),
                ),
                Stack::<basic_string<i8>>::Top(stack),
            ),
            c";\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                Stack::<basic_string<i8>>::Top(stack),
            ),
            c" = ".as_ptr(),
        );
        if !op_eq_i8_char_traits_i8_allocator_i8(generated_type, c"Object".as_ptr()) {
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
        for argument in
            rt::each(vector_string::begin(&raw mut arguments).__i_, vector_string::end(&raw mut arguments).__i_)
        {
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                ),
                argument,
            );
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        if !op_eq_i8_char_traits_i8_allocator_i8(generated_type, c"Object".as_ptr()) {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c")".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c";\n".as_ptr());
    }

    pub unsafe fn PreCallableExceptionPreparation(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        catch_block: __Cr_optional_15d95<*mut Block>,
    ) {
        <basic_string<i8>>::ctor(ret);
        let _catch_name = rt::guard(ret);
        if catch_block.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(ret, {
                    TorqueCodeGenerator::FreshCatchName(t_1.p(), this as *mut TorqueCodeGenerator);
                    t_1.live()
                });
            }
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
        core::mem::forget(_catch_name);
    }

    pub unsafe fn PostCallableExceptionPreparation(
        this: *mut Self,
        catch_name: *const basic_string<i8>,
        return_type: *const Type,
        mut catch_block: __Cr_optional_15d95<*mut Block>,
        stack: *mut Stack<basic_string<i8>>,
        exception_object_definition: *const __Cr_optional_15d95<DefinitionLocation>,
    ) {
        if catch_block.__Cr_to_bool_const_b2e93() {
            let mut block_name = rt::room!(basic_string<i8>);
            TorqueCodeGenerator::BlockName(
                &raw mut block_name,
                this as *mut TorqueCodeGenerator,
                *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_67575(&raw mut catch_block),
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
                rt::temp!(t_1, basic_string<i8>);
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
                                __Cr_optional_15d95::<DefinitionLocation>::__Cr_op_deref_const_b74bd(
                                    exception_object_definition,
                                ),
                            );
                            t_1.live()
                        },
                    ),
                    c";\n".as_ptr(),
                );
            }
            {
                rt::temp!(t_2, basic_string<i8>);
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
                                __Cr_optional_15d95::<DefinitionLocation>::__Cr_op_deref_const_b74bd(
                                    exception_object_definition,
                                ),
                            );
                            t_2.live()
                        },
                    ),
                    c");\n".as_ptr(),
                );
            }
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                &raw const block_name,
            );
            let input_definitions: *const Stack<DefinitionLocation> =
                Block::InputDefinitions(*__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_67575(&raw mut catch_block));
            let mut i = BottomOffset { offset: 0 };
            while i.op_lt(Stack::<DefinitionLocation>::AboveTop(input_definitions)) {
                if DefinitionLocation::IsPhiFromBlock(
                    Stack::<DefinitionLocation>::Peek(input_definitions, i),
                    *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_67575(&raw mut catch_block),
                ) {
                    if i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c", ".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::Peek(stack, i),
                        );
                    } else {
                        {
                            rt::temp!(t_3, basic_string<i8>);
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c", ".as_ptr(),
                                ),
                                {
                                    TorqueCodeGenerator::DefinitionToVariable(
                                        t_3.p(),
                                        this as *mut TorqueCodeGenerator,
                                        __Cr_optional_15d95::<DefinitionLocation>::__Cr_op_deref_const_b74bd(
                                            exception_object_definition,
                                        ),
                                    );
                                    t_3.live()
                                },
                            );
                        }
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack::<basic_string<i8>>::torque_PopMany_usize_92dbf(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let return_type = (*Callable::signature((*instruction).runtime_function as *const Callable)).return_type;
        let mut result_types: vector_const_Type_ptr = vector_const_Type_ptr::new();
        let _result_types = rt::guard(&raw mut result_types);
        if return_type != rt::ok!(TypeOracle::GetNeverType()) {
            {
                rt::temp!(t_1, vector_const_Type_ptr);
                vector_const_Type_ptr::__Cr_op_assign_T_b4737(&raw mut result_types, {
                    rt::ok!(LowerType(t_1.p(), return_type));
                    t_1.live()
                });
            }
        }
        if vector_const_Type_ptr::size(&raw const result_types) > 1 {
            {
                ReportError::<46>(c"runtime function must have at most one result".as_ptr() as *const [i8; 46]);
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
            rt::local!(result_name, basic_string<i8>);
            <basic_string<i8>>::ctor(result_name);
            let _result_name = rt::guard(result_name);
            if vector_const_Type_ptr::size(&raw const result_types) == 1 {
                {
                    let mut t_3 = rt::room!(DefinitionLocation);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(result_name, {
                        TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, {
                            t_3 = CallRuntimeInstruction::GetValueDefinition(instruction, 0);
                            &raw const t_3
                        });
                        t_2.live()
                    });
                }
                {
                    rt::temp!(t_4, basic_string<i8>);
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
                            result_name,
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            rt::local!(catch_name, basic_string<i8>);
            Self::PreCallableExceptionPreparation(catch_name, this, (*instruction).catch_block);
            let _catch_name = rt::guard(catch_name);
            rt::local!(pre_call_stack, Stack<basic_string<i8>>);
            Stack::<basic_string<i8>>::ctor_Stack_string_ref(pre_call_stack, stack);
            let _pre_call_stack = rt::guard(pre_call_stack);
            if vector_const_Type_ptr::size(&raw const result_types) == 1 {
                rt::local!(generated_type, basic_string<i8>);
                rt::ok!(Type::GetGeneratedTNodeTypeName(
                    generated_type,
                    *vector_const_Type_ptr::op_index(&raw mut result_types, 0)
                ));
                let _generated_type = rt::guard(generated_type);
                {
                    rt::temp!(t_5, basic_string<i8>);
                    Stack::<basic_string<i8>>::Push(stack, {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_5.p(), result_name);
                        t_5.live()
                    });
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"    ".as_ptr(),
                        ),
                        result_name,
                    ),
                    c" = ".as_ptr(),
                );
                if !op_eq_i8_char_traits_i8_allocator_i8(generated_type, c"Object".as_ptr()) {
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
                if !op_eq_i8_char_traits_i8_allocator_i8(generated_type, c"Object".as_ptr()) {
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
                catch_name,
                return_type,
                (*instruction).catch_block,
                pre_call_stack,
                &rt::ok!(CallRuntimeInstruction::GetExceptionObjectDefinition(instruction)),
            );
        }
    }

    pub unsafe fn EmitInstruction_BranchInstruction_ref(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"    ca_.Branch(".as_ptr(),
                            ),
                            {
                                Stack::<basic_string<i8>>::torque_Pop_20c30(t_1.p(), stack);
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
            );
        }
        let true_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions((*instruction).if_true);
        let mut first = true;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack::<DefinitionLocation>::Peek(true_definitions, i),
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
                    Stack::<basic_string<i8>>::Peek(stack, i),
                );
                first = false;
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_3, basic_string<i8>);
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
            );
        }
        let false_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions((*instruction).if_false);
        first = true;
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack::<DefinitionLocation>::Peek(false_definitions, i),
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
                    Stack::<basic_string<i8>>::Peek(stack, i),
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
        stack: *mut Stack<basic_string<i8>>,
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
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                {
                    TorqueCodeGenerator::BlockName(t_1.p(), this as *mut TorqueCodeGenerator, (*instruction).if_true);
                    t_1.live()
                },
            );
        }
        let true_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions((*instruction).if_true);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack::<DefinitionLocation>::Peek(true_definitions, i),
                (*instruction).if_true,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack::<basic_string<i8>>::Peek(stack, i),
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
            rt::temp!(t_2, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"      ca_.Goto(&".as_ptr(),
                ),
                {
                    TorqueCodeGenerator::BlockName(t_2.p(), this as *mut TorqueCodeGenerator, (*instruction).if_false);
                    t_2.live()
                },
            );
        }
        let false_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions((*instruction).if_false);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack::<DefinitionLocation>::Peek(false_definitions, i),
                (*instruction).if_false,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack::<basic_string<i8>>::Peek(stack, i),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"    }\n".as_ptr());
    }

    pub unsafe fn EmitInstruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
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
            );
        }
        let destination_definitions: *const Stack<DefinitionLocation> =
            Block::InputDefinitions((*instruction).destination);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            if DefinitionLocation::IsPhiFromBlock(
                Stack::<DefinitionLocation>::Peek(destination_definitions, i),
                (*instruction).destination,
            ) {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c", ".as_ptr(),
                    ),
                    Stack::<basic_string<i8>>::Peek(stack, i),
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_GotoExternalInstruction_ref(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut it: reverse_iterator___wrap_iter_const_string_ptr =
            vector_string::rbegin_const(&raw const (*instruction).variable_names);
        while __Cr_op_ne_T_T_222_92fb3::<basic_string<i8>>(
            it,
            vector_string::rend_const(&raw const (*instruction).variable_names),
        ) {
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                    c"    *".as_ptr(),
                                ),
                                it.__Cr_op_deref_const_74643(),
                            ),
                            c" = ".as_ptr(),
                        ),
                        {
                            Stack::<basic_string<i8>>::torque_Pop_20c30(t_1.p(), stack);
                            t_1.live()
                        },
                    ),
                    c";\n".as_ptr(),
                );
            }
            reverse_iterator___wrap_iter_const_string_ptr::__Cr_op_inc_51e05(&raw mut it);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        if *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut (*this).linkage_) == Builtin::kVarArgsJavaScript {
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
        Stack::<basic_string<i8>>::torque_PopMany_usize_92dbf(&raw mut values, stack, (*instruction).count);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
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
            );
        }
    }

    pub unsafe fn EmitInstruction_AbortInstruction_ref(
        this: *mut Self,
        instruction: *const AbortInstruction,
        stack: *mut Stack<basic_string<i8>>,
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
                rt::local!(file, basic_string<i8>);
                StringLiteralQuote(file, SourceFileMap::PathFromV8Root((*instruction).pos.source));
                let _file = rt::guard(file);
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
                                file,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*instruction).pos.start.line.wrapping_add(1),
                    ),
                    c"});\n".as_ptr(),
                );
                {
                    rt::temp!(t_1, basic_string<i8>);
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
                    );
                }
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut str_ = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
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
                        Stack::<basic_string<i8>>::Top(stack),
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
        let _str = rt::guard(&raw mut str_);
        {
            rt::temp!(t_5, basic_string<i8>);
            Stack::<basic_string<i8>>::Poke_string(stack, Stack::<basic_string<i8>>::AboveTop(stack).op_sub(1), {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_5.p(), &raw const str_);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        rt::check!(
            !TypeBase::IsBuiltinPointerType((*instruction).type_ as *const TypeBase),
            V8_Fatal,
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadReferenceInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut offset = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t_1, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, basic_string<i8>);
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
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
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
            );
        }
    }

    pub unsafe fn EmitInstruction_StoreReferenceInstruction_ref(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        rt::check!(
            !TypeBase::IsBuiltinPointerType((*instruction).type_ as *const TypeBase),
            V8_Fatal,
            c"!instruction.type->IsBuiltinPointerType()"
        );
        let mut value = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut offset = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t_1, basic_string<i8>);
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
            );
        }
    }
}

pub unsafe fn GetBitFieldSpecialization(ret: *mut basic_string<i8>, container: *const Type, field: *const BitField) {
    let smi_tagged_type: __Cr_optional_15d95<*const Type> =
        Type::MatchUnaryGeneric(container, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
    let mut container_type = rt::room!(basic_string<i8>);
    if smi_tagged_type.__Cr_to_bool_const_b2e93() {
        <basic_string<i8>>::ctor_0(&raw mut container_type, c"uintptr_t".as_ptr(), rt::zeroed!(allocator<i8>));
    } else {
        rt::ok!(((**(container as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(
            &raw mut container_type,
            container
        ));
    }
    let _container_type = rt::guard(&raw mut container_type);
    let offset: i32 = if smi_tagged_type.__Cr_to_bool_const_b2e93() {
        (*field).offset.wrapping_add(TargetArchitecture::SmiTagAndShiftSize())
    } else {
        (*field).offset
    };
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_1, basic_string<i8>);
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
        );
    }
    stringstream::str__const(ret, stream);
}

impl CSAGenerator {
    pub unsafe fn EmitInstruction_LoadBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &LoadBitFieldInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut bit_field_struct = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t_1, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        let struct_is_pointer_size =
            rt::ok!(IsPointerSizeIntegralType(struct_type)) || smi_tagged_type.__Cr_to_bool_const_b2e93();
        let field_is_pointer_size: bool = rt::ok!(IsPointerSizeIntegralType(field_type));
        rt::local!(struct_word_type, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _struct_word_type = rt::guard(struct_word_type);
        rt::local!(decoder, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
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
            rt::temp!(t_2, basic_string<i8>);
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
            );
        }
        if smi_tagged_type.__Cr_to_bool_const_b2e93() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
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
                });
            }
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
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
                                            decoder,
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

    pub unsafe fn EmitInstruction_StoreBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut result_name = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result_name,
            this as *mut TorqueCodeGenerator,
            &StoreBitFieldInstruction::GetValueDefinition(instruction),
        );
        let _result_name = rt::guard(&raw mut result_name);
        let mut value = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut bit_field_struct = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::torque_Pop_20c30(&raw mut bit_field_struct, stack);
        let _bit_field_struct = rt::guard(&raw mut bit_field_struct);
        {
            rt::temp!(t_1, basic_string<i8>);
            Stack::<basic_string<i8>>::Push(stack, {
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result_name);
                t_1.live()
            });
        }
        let struct_type = (*instruction).bit_field_struct_type;
        let field_type = (*instruction).bit_field.name_and_type.type_;
        let smi_tagged_type: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        let struct_is_pointer_size =
            rt::ok!(IsPointerSizeIntegralType(struct_type)) || smi_tagged_type.__Cr_to_bool_const_b2e93();
        let field_is_pointer_size: bool = rt::ok!(IsPointerSizeIntegralType(field_type));
        rt::local!(struct_word_type, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            struct_word_type,
            if struct_is_pointer_size { c"WordT".as_ptr() } else { c"Word32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _struct_word_type = rt::guard(struct_word_type);
        rt::local!(field_word_type, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
            field_word_type,
            if field_is_pointer_size { c"UintPtrT".as_ptr() } else { c"Uint32T".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        let _field_word_type = rt::guard(field_word_type);
        rt::local!(encoder, basic_string<i8>);
        <basic_string<i8>>::ctor_0(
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
            rt::temp!(t_2, basic_string<i8>);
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
            );
        }
        if smi_tagged_type.__Cr_to_bool_const_b2e93() {
            // If the container is a SMI, then UncheckedCast is insufficient and we must
            // use a bit cast.
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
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
                });
            }
        }
        let mut result_expression = rt::room!(basic_string<i8>);
        {
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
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
                                                                op_add_i8_char_traits_i8_allocator_i8(t_17.p(), c"CodeStubAssembler(state_).".as_ptr(), encoder);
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
                                                }, struct_word_type);
                                                t_13.live()
                                            }, c">(".as_ptr());
                                            t_12.live()
                                        }, &raw const bit_field_struct);
                                        t_11.live()
                                    }, c"), ca_.UncheckedCast<".as_ptr());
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
        if smi_tagged_type.__Cr_to_bool_const_b2e93() {
            {
                rt::temp!(t_20, basic_string<i8>);
                rt::temp!(t_19, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut result_expression, {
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
                });
            }
        }
        {
            rt::temp!(t_21, basic_string<i8>);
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
            );
        }
    }

    pub unsafe fn EmitCSAValue(result: *mut VisitResult, values: *const Stack<basic_string<i8>>, out: *mut ostream) {
        if !VisitResult::IsOnStack(result) {
            op_shl_i8_char_traits_i8_allocator_i8(out, VisitResult::constexpr_value(result));
        } else {
            let mut struct_type: __Cr_optional_15d95<*const StructType> =
                Type::StructSupertype(VisitResult::type_(result));
            if struct_type.__Cr_to_bool_const_b2e93() {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(out, {
                            rt::ok!(Type::GetGeneratedTypeName(
                                t_1.p(),
                                *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type)
                                    as *const Type
                            ));
                            t_1.live()
                        }),
                        c"{".as_ptr(),
                    );
                }
                let mut first = true;
                let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                    *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type)
                        as *const AggregateType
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
                    rt::temp!(t_4, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(out, {
                                    rt::ok!(Type::GetGeneratedTypeName(t_4.p(), VisitResult::type_(result)));
                                    t_4.live()
                                }),
                                c"{".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::Peek(values, (*VisitResult::stack_range(result)).begin()),
                        ),
                        c"}".as_ptr(),
                    );
                }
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
    pub EmitInstruction:
        unsafe fn(*mut CSAGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_2:
        unsafe fn(*mut CSAGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_3: unsafe fn(*mut CSAGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_4: unsafe fn(*mut CSAGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_5: unsafe fn(*mut CSAGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_6: unsafe fn(*mut CSAGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_7: unsafe fn(*mut CSAGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_8: unsafe fn(*mut CSAGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_9:
        unsafe fn(*mut CSAGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_10:
        unsafe fn(*mut CSAGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_11: unsafe fn(*mut CSAGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_12: unsafe fn(*mut CSAGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_13:
        unsafe fn(*mut CSAGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_14: unsafe fn(*mut CSAGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_15:
        unsafe fn(*mut CSAGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_16: unsafe fn(*mut CSAGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_17: unsafe fn(*mut CSAGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_18: unsafe fn(*mut CSAGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_19: unsafe fn(*mut CSAGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_20: unsafe fn(*mut CSAGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_21: unsafe fn(*mut CSAGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_22: unsafe fn(*mut CSAGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CSAGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage_: __Cr_optional_15d95<u32>,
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
    pub unsafe fn ctor(
        this: *mut Self,
        cfg: *const ControlFlowGraph,
        out: *mut ostream,
        linkage: __Cr_optional_15d95<u32>,
    ) {
        TorqueCodeGenerator::ctor(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const CSAGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).linkage_ = linkage;
    }
}

pub static CSAGenerator_ARGUMENTS_VARIABLE_STRING: rt::Const<*const i8> = rt::Const::new(c"arguments".as_ptr());
