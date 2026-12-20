// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cc-generator.cc, src/torque/cc-generator.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_92fb3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Stack_string};
use crate::lib::__vector::vector::{
    __Cr_vector_Block_ptr_27b0a, vector_Field, vector_Instruction, vector_const_Type_ptr, vector_string,
};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::base::iterator::{base_Reversed_T_104_62a3b, iterator_range_6e64};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::field_synchronization;
use crate::src::torque::copies::lib::__algorithm::reverse::reverse___wrap_iter_string_ptr;
use crate::src::torque::declarable::{Callable, Callable_vtable};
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
    AggregateType, BitField, LowerType, LoweredSlotCount, ProjectStructField, StructType, Type, Type_vtable,
    VisitResult,
};
use crate::src::torque::utils::{
    BottomOffset, Error_i8_array_ref_80, MessageBuilder, PrintCommaSeparatedList_vector_string, ReportError,
    ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95, ReportError_string, Stack, StringLiteralQuote,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

impl CCGenerator {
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
        // Redirect the output of non-declarations into a buffer and only output
        // declarations right away.
        rt::local!(out_buffer, stringstream);
        stringstream::ctor(out_buffer);
        let _out_buffer = rt::guard(out_buffer);
        let old_out = (*this).base.out_;
        (*this).base.out_ = (out_buffer as *mut u8).add(16) as *mut ostream;
        Self::EmitInstruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg_))).0,
            parameters,
        );
        let range_1: *const __Cr_vector_Block_ptr_27b0a = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(
            __Cr_vector_Block_ptr_27b0a::begin_const(range_1).__i_,
            __Cr_vector_Block_ptr_27b0a::end_const(range_1).__i_,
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
            {
                rt::temp!(t_1, Stack<basic_string<i8>>);
                rt::ok!(Self::EmitBlock(t_1.p(), this, block));
                t_1.live();
            }
        }
        *ret = optional_Stack_string::__Cr_new_5e35f();
        let _result = rt::guard(ret);
        if ControlFlowGraph::end((*this).base.cfg_).__Cr_to_bool_const_b2e93() {
            {
                let mut t_3 = rt::room!(__Cr_optional_15d95<*mut Block>);
                rt::temp!(t_2, Stack<basic_string<i8>>);
                optional_Stack_string::op_assign_Stack_string_0(ret, {
                    rt::ok!(Self::EmitBlock(
                        t_2.p(),
                        this,
                        *__Cr_optional_15d95::<*mut Block>::__Cr_op_deref_cb595({
                            t_3 = ControlFlowGraph::end((*this).base.cfg_);
                            &raw mut t_3
                        })
                    ));
                    t_2.live()
                });
            }
        }
        // All declarations have been printed now, so we can append the buffered
        // output and redirect back to the original output stream.
        (*this).base.out_ = old_out;
        {
            rt::temp!(t_4, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                stringstream::str__const(t_4.p(), out_buffer);
                t_4.live()
            });
        }
        core::mem::forget(_result);
    }

    pub unsafe fn EmitBlock(ret: *mut Stack<basic_string<i8>>, this: *mut Self, block: *const Block) {
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"  ".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(t_1.p(), this as *mut TorqueCodeGenerator, block);
                        t_1.live()
                    },
                ),
                c":\n".as_ptr(),
            );
        }
        *ret = Stack::<basic_string<i8>>::new();
        let _stack = rt::guard(ret);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<*const Type>::AboveTop(Block::InputTypes(block))) {
            let def: *const DefinitionLocation = Stack::<DefinitionLocation>::Peek(Block::InputDefinitions(block), i);
            {
                rt::temp!(t_2, basic_string<i8>);
                Stack::<basic_string<i8>>::Push(ret, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, def);
                    t_2.live()
                });
            }
            if DefinitionLocation::IsPhiFromBlock(def, block) {
                {
                    rt::temp!(t_3, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                                c"  ".as_ptr(),
                                            ),
                                            {
                                                if (*this).is_cc_debug_ {
                                                    let this_4 =
                                                        *Stack::<*const Type>::Peek(Block::InputTypes(block), i);
                                                    rt::ok!(((**(this_4 as *const *const Type_vtable)).GetDebugType)(
                                                        t_3.p(),
                                                        this_4
                                                    ));
                                                } else {
                                                    let this_5 =
                                                        *Stack::<*const Type>::Peek(Block::InputTypes(block), i);
                                                    rt::ok!(
                                                        ((**(this_5 as *const *const Type_vtable)).GetRuntimeType)(
                                                            t_3.p(),
                                                            this_5
                                                        )
                                                    );
                                                }
                                                t_3.live()
                                            },
                                        ),
                                        c" ".as_ptr(),
                                    ),
                                    Stack::<basic_string<i8>>::Top(ret),
                                ),
                                c"{}; USE(".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::Top(ret),
                        ),
                        c");\n".as_ptr(),
                    );
                }
            }
            BottomOffset::op_inc(&raw mut i);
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
                                c"  // ".as_ptr(),
                            ),
                            file,
                        ),
                        c":".as_ptr(),
                    ),
                    pos.start.line.wrapping_add(1),
                ),
                c"\n".as_ptr(),
            );
            (*this).base.previous_position_ = pos;
        }
    }

    pub unsafe fn EmitInstruction_PushUninitializedInstruction_ref(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<47>(c"Not supported in C++ output: PushUninitialized".as_ptr() as *const [i8; 47]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_PushBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<48>(c"Not supported in C++ output: PushBuiltinPointer".as_ptr() as *const [i8; 48]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_NamespaceConstantInstruction_ref(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<58>(c"Not supported in C++ output: NamespaceConstantInstruction".as_ptr() as *const [i8; 58]);
            return rt::nothing();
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
                    rt::ok!(Self::EmitCCValue(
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
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug_ {
                                                let this_6 = *vector_const_Type_ptr::op_index_const(lowered, i);
                                                rt::ok!(((**(this_6 as *const *const Type_vtable)).GetDebugType)(
                                                    t_5.p(),
                                                    this_6
                                                ));
                                            } else {
                                                let this_7 = *vector_const_Type_ptr::op_index_const(lowered, i);
                                                rt::ok!(((**(this_7 as *const *const Type_vtable)).GetRuntimeType)(
                                                    t_5.p(),
                                                    this_7
                                                ));
                                            }
                                            t_5.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<basic_string<i8>>::Top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Top(stack),
                    ),
                    c");\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr());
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
                rt::temp!(t_8, basic_string<i8>);
                rt::temp!(t_9, basic_string<i8>);
                !Type::StructSupertype(original_type).__Cr_to_bool_const_b2e93()
                    && !op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                        {
                            rt::ok!(((**(return_type as *const *const Type_vtable)).GetRuntimeType)(
                                t_8.p(),
                                return_type
                            ));
                            t_8.live()
                        },
                        {
                            rt::ok!(((**(original_type as *const *const Type_vtable)).GetRuntimeType)(
                                t_9.p(),
                                original_type
                            ));
                            t_9.live()
                        },
                    )
            } {
                {
                    rt::temp!(t_10, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"static_cast<".as_ptr(),
                            ),
                            {
                                rt::ok!(((**(return_type as *const *const Type_vtable)).GetRuntimeType)(
                                    t_10.p(),
                                    return_type
                                ));
                                t_10.live()
                            },
                        ),
                        c">".as_ptr(),
                    );
                }
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            {
                ReportError::<55>(c"C++ generator doesn't yet support %GetClassMapConstant".as_ptr() as *const [i8; 55]);
                return rt::nothing();
            };
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(parameter_types) != 1
                || !{
                    let this_11 = *vector_const_Type_ptr::op_index(parameter_types, 0);
                    ((**(this_11 as *const *const Type_vtable)).IsConstexpr)(this_11)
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
                if (*this).is_cc_debug_ {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"Internals::IntToSmi".as_ptr(),
                    );
                } else {
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"Smi::FromInt".as_ptr(),
                    );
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
                rt::temp!(t_12, basic_string<i8>);
                {
                    ReportError_string({
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_12.p(),
                            c"no built in intrinsic with name ".as_ptr(),
                            Callable::ExternalName((*instruction).intrinsic as *const Callable),
                        );
                        t_12.live()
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
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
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
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug_ {
                                                let this_6 = *vector_const_Type_ptr::op_index_const(lowered, i);
                                                rt::ok!(((**(this_6 as *const *const Type_vtable)).GetDebugType)(
                                                    t_5.p(),
                                                    this_6
                                                ));
                                            } else {
                                                let this_7 = *vector_const_Type_ptr::op_index_const(lowered, i);
                                                rt::ok!(((**(this_7 as *const *const Type_vtable)).GetRuntimeType)(
                                                    t_5.p(),
                                                    this_7
                                                ));
                                            }
                                            t_5.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<basic_string<i8>>::Top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::Top(stack),
                    ),
                    c");\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        // We should have inlined any calls requiring complex control flow.
        rt::check!(!(*instruction).catch_block.__Cr_to_bool_const_b2e93(), V8_Fatal, c"!instruction.catch_block");
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            if (*this).is_cc_debug_ { c"  ASSIGN_OR_RETURN(".as_ptr() } else { c"  ".as_ptr() },
        );
        if Type::StructSupertype(return_type).base.base.base.base.base.__Cr_has_value_const_bef97() {
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                c"std::tie(".as_ptr(),
            );
            PrintCommaSeparatedList_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const results,
            );
            op_shl_char_traits_i8_i8_ptr(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                if (*this).is_cc_debug_ { c"), ".as_ptr() } else { c") = ".as_ptr() },
            );
        } else if vector_string::size(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::op_index(&raw mut results, 0),
                ),
                if (*this).is_cc_debug_ { c", ".as_ptr() } else { c" = ".as_ptr() },
            );
        }
        if (*this).is_cc_debug_ {
            {
                rt::temp!(t_8, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        {
                            ((**((*instruction).macro_ as *const *const Callable_vtable)).CCDebugName)(
                                t_8.p(),
                                (*instruction).macro_ as *const Callable,
                            );
                            t_8.live()
                        },
                    ),
                    c"(accessor".as_ptr(),
                );
            }
            if !vector_string::empty(args) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
        } else {
            {
                rt::temp!(t_9, basic_string<i8>);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        {
                            ((**((*instruction).macro_ as *const *const Callable_vtable)).CCName)(
                                t_9.p(),
                                (*instruction).macro_ as *const Callable,
                            );
                            t_9.live()
                        },
                    ),
                    c"(".as_ptr(),
                );
            }
        }
        PrintCommaSeparatedList_vector_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), args);
        if (*this).is_cc_debug_ {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"));\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
    }

    pub unsafe fn EmitInstruction_CallCsaMacroAndBranchInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<51>(c"Not supported in C++ output: CallCsaMacroAndBranch".as_ptr() as *const [i8; 51]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_MakeLazyNodeInstruction_ref(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<42>(c"Not supported in C++ output: MakeLazyNode".as_ptr() as *const [i8; 42]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<41>(c"Not supported in C++ output: CallBuiltin".as_ptr() as *const [i8; 41]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<48>(c"Not supported in C++ output: CallBuiltinPointer".as_ptr() as *const [i8; 48]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallRuntimeInstruction_ref(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<41>(c"Not supported in C++ output: CallRuntime".as_ptr() as *const [i8; 41]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_BranchInstruction_ref(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"  if (".as_ptr(),
                    ),
                    {
                        Stack::<basic_string<i8>>::torque_Pop_20c30(t_1.p(), stack);
                        t_1.live()
                    },
                ),
                c") {\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            Self::EmitGoto(this, (*instruction).if_true, stack, {
                <basic_string<i8>>::ctor_0(t_2.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            c"  } else {\n".as_ptr(),
        );
        {
            rt::temp!(t_3, basic_string<i8>);
            Self::EmitGoto(this, (*instruction).if_false, stack, {
                <basic_string<i8>>::ctor_0(t_3.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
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
                    c"  if ((".as_ptr(),
                ),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::EmitGoto(this, (*instruction).if_true, stack, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            c"  } else {\n".as_ptr(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            Self::EmitGoto(this, (*instruction).if_false, stack, {
                <basic_string<i8>>::ctor_0(t_2.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn EmitGoto(
        this: *mut Self,
        destination: *const Block,
        stack: *mut Stack<basic_string<i8>>,
        indentation: *mut basic_string<i8>,
    ) {
        let destination_definitions: *const Stack<DefinitionLocation> = Block::InputDefinitions(destination);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack::<basic_string<i8>>::AboveTop(stack)) {
            let def = *Stack::<DefinitionLocation>::Peek(destination_definitions, i);
            if DefinitionLocation::IsPhiFromBlock(&raw const def, destination) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        indentation,
                                    ),
                                    {
                                        TorqueCodeGenerator::DefinitionToVariable(
                                            t_1.p(),
                                            this as *mut TorqueCodeGenerator,
                                            &raw const def,
                                        );
                                        t_1.live()
                                    },
                                ),
                                c" = ".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::Peek(stack, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            indentation,
                        ),
                        c"goto ".as_ptr(),
                    ),
                    {
                        TorqueCodeGenerator::BlockName(t_2.p(), this as *mut TorqueCodeGenerator, destination);
                        t_2.live()
                    },
                ),
                c";\n".as_ptr(),
            );
        }
    }

    pub unsafe fn EmitInstruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            Self::EmitGoto(this, (*instruction).destination, stack, {
                <basic_string<i8>>::ctor_0(t_1.p(), c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            });
        }
    }

    pub unsafe fn EmitInstruction_GotoExternalInstruction_ref(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<42>(c"Not supported in C++ output: GotoExternal".as_ptr() as *const [i8; 42]);
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_ReturnInstruction_ref(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<36>(c"Not supported in C++ output: Return".as_ptr() as *const [i8; 36]);
            return rt::nothing();
        }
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
                        c"  std::cerr << ".as_ptr(),
                    ),
                    {
                        StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
                        t_1.live()
                    },
                ),
                c";\n".as_ptr(),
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
                    c"  UNREACHABLE();\n".as_ptr(),
                );
            }
            abort_instruction_kind::kDebugBreak => {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c"  base::OS::DebugBreak();\n".as_ptr(),
                );
            }
            abort_instruction_kind::kAssertionFailure => {
                rt::local!(file, basic_string<i8>);
                StringLiteralQuote(file, SourceFileMap::PathFromV8Root((*instruction).pos.source));
                let _file = rt::guard(file);
                {
                    rt::temp!(t_1, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                                c"  CHECK(false, \"Failed Torque assertion: '\"".as_ptr(),
                                            ),
                                            {
                                                StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
                                                t_1.live()
                                            },
                                        ),
                                        c"\"' at \"".as_ptr(),
                                    ),
                                    file,
                                ),
                                c"\":\"".as_ptr(),
                            ),
                            {
                                StringLiteralQuote(t_2.p(), {
                                    to_string_i32(t_3.p(), (*instruction).pos.start.line.wrapping_add(1));
                                    t_3.live()
                                });
                                t_2.live()
                            },
                        ),
                        c");\n".as_ptr(),
                    );
                }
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
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"static_cast<".as_ptr(), {
                                        rt::ok!(((**((*instruction).destination_type as *const *const Type_vtable))
                                            .GetRuntimeType)(
                                            t_4.p(), (*instruction).destination_type
                                        ));
                                        t_4.live()
                                    });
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
        if !(*this).is_cc_debug_ {
            rt::local!(result_type, basic_string<i8>);
            rt::ok!(((**((*instruction).type_ as *const *const Type_vtable)).GetRuntimeType)(
                result_type,
                (*instruction).type_
            ));
            let _result_type = rt::guard(result_type);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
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
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"  ".as_ptr(),
                    ),
                    &raw const result_name,
                ),
                c" = ".as_ptr(),
            );
            if ((**((*instruction).type_ as *const *const Type_vtable)).IsSubtypeOf)(
                (*instruction).type_,
                rt::ok!(TypeOracle::GetTaggedType()),
            ) {
                // Currently, all of the tagged loads we emit are for smi values, so there
                // is no point in providing an PtrComprCageBase. If at some point we start
                // emitting loads for tagged fields which might be HeapObjects, then we
                // should plumb an PtrComprCageBase through the generated functions that
                // need it.
                if !((**((*instruction).type_ as *const *const Type_vtable)).IsSubtypeOf)(
                    (*instruction).type_,
                    rt::ok!(TypeOracle::GetSmiType()),
                ) {
                    {
                        rt::temp!(t_2, MessageBuilder);
                        Error_i8_array_ref_80::<67>(
                            t_2.p(),
                            c"Not supported in C++ output: LoadReference on non-smi tagged value".as_ptr()
                                as *const [i8; 67],
                        );
                        t_2.live();
                    }
                }
                if (*instruction).synchronization != field_synchronization::kNone {
                    // TODO(ishell): generate proper TaggedField<..>::load() call once
                    // there's a real use case.
                    {
                        ReportError::<70>(
                            c"Torque doesn't support @cppRelaxedLoad/@cppAcquireLoad on tagged data".as_ptr()
                                as *const [i8; 70],
                        );
                        return rt::nothing();
                    };
                }
                // References and slices can cause some values to have the Torque type
                // HeapObject|TaggedZeroPattern, which is output as "Object". TaggedField
                // requires HeapObject, so we need a cast.
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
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
                let mut load = std::ptr::null::<i8>();
                match (*instruction).synchronization {
                    field_synchronization::kNone => {
                        load = c"ReadField".as_ptr();
                    }
                    field_synchronization::kRelaxed => {
                        load = c"Relaxed_ReadField".as_ptr();
                    }
                    field_synchronization::kAcquireRelease => {
                        {
                            ReportError::<56>(
                                c"Torque doesn't support @cppAcquireLoad on untagged data".as_ptr() as *const [i8; 56]
                            );
                            return rt::nothing();
                        };
                    }
                    _ => {}
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                op_shl_char_traits_i8_i8_ptr(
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
            rt::local!(result_type, basic_string<i8>);
            rt::ok!(((**((*instruction).type_ as *const *const Type_vtable)).GetDebugType)(
                result_type,
                (*instruction).type_
            ));
            let _result_type_2 = rt::guard(result_type);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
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
            if ((**((*instruction).type_ as *const *const Type_vtable)).IsSubtypeOf)(
                (*instruction).type_,
                rt::ok!(TypeOracle::GetTaggedType()),
            ) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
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

    pub unsafe fn EmitInstruction_StoreReferenceInstruction_ref(
        this: *mut Self,
        instruction: *const StoreReferenceInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<44>(c"Not supported in C++ output: StoreReference".as_ptr() as *const [i8; 44]);
            return rt::nothing();
        }
    }
}

pub unsafe fn GetBitFieldSpecialization(ret: *mut basic_string<i8>, container: *const Type, field: *const BitField) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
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
                                (*field).offset,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*field).num_bits,
                    ),
                    c", ".as_ptr(),
                ),
                {
                    rt::ok!(((**(container as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(
                        t_2.p(),
                        container
                    ));
                    t_2.live()
                },
            ),
            c">".as_ptr(),
        );
    }
    stringstream::str__const(ret, stream);
}

impl CCGenerator {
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
        let mut struct_type = (*instruction).bit_field_struct_type;
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                        c"  ".as_ptr(),
                                    ),
                                    {
                                        rt::ok!(((**((*instruction).bit_field.name_and_type.type_
                                            as *const *const Type_vtable))
                                            .GetRuntimeType)(
                                            t_2.p(), (*instruction).bit_field.name_and_type.type_
                                        ));
                                        t_2.live()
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
        let mut smi_tagged_type: __Cr_optional_15d95<*const Type> =
            Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        if smi_tagged_type.__Cr_to_bool_const_b2e93() {
            // Get the untagged value and its type.
            if (*this).is_cc_debug_ {
                {
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_4.p(),
                                    c"Internals::SmiValue(".as_ptr(),
                                    &raw const bit_field_struct,
                                );
                                t_4.live()
                            },
                            c")".as_ptr(),
                        );
                        t_3.live()
                    });
                }
            } else {
                {
                    rt::temp!(t_5, basic_string<i8>);
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_5.p(),
                            &raw const bit_field_struct,
                            c".value()".as_ptr(),
                        );
                        t_5.live()
                    });
                }
            }
            struct_type = *__Cr_optional_15d95::<*const Type>::__Cr_op_deref_67575(&raw mut smi_tagged_type);
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        c"  ".as_ptr(),
                                    ),
                                    &raw const result_name,
                                ),
                                c" = CastToUnderlyingTypeIfEnum(".as_ptr(),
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
                        c"::decode(".as_ptr(),
                    ),
                    &raw const bit_field_struct,
                ),
                c"));\n".as_ptr(),
            );
        }
    }

    pub unsafe fn EmitInstruction_StoreBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            ReportError::<43>(c"Not supported in C++ output: StoreBitField".as_ptr() as *const [i8; 43]);
            return rt::nothing();
        }
    }
}

pub unsafe fn CollectAllFields(
    result: *const VisitResult,
    values: *const Stack<basic_string<i8>>,
    all_fields: *mut vector_string,
) {
    if !VisitResult::IsOnStack(result) {
        vector_string::__Cr_push_back_string_ref_4b0a3(all_fields, VisitResult::constexpr_value(result));
    } else {
        let mut struct_type: __Cr_optional_15d95<*const StructType> = Type::StructSupertype(VisitResult::type_(result));
        if struct_type.__Cr_to_bool_const_b2e93() {
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *__Cr_optional_15d95::<*const StructType>::__Cr_op_deref_67575(&raw mut struct_type)
                    as *const AggregateType
            ));
            for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                {
                    rt::temp!(t_2, VisitResult);
                    rt::temp!(t_1, VisitResult);
                    rt::ok!(CollectAllFields(
                        {
                            rt::ok!(ProjectStructField(
                                t_1.p(),
                                {
                                    VisitResult::torque_ctor_VisitResult_ref_dcf38(t_2.p(), result);
                                    t_2.live()
                                },
                                &raw const (*field).name_and_type.name
                            ));
                            t_1.live()
                        },
                        values,
                        all_fields
                    ));
                }
            }
        } else {
            vector_string::__Cr_push_back_string_ref_4b0a3(
                all_fields,
                Stack::<basic_string<i8>>::Peek(values, (*VisitResult::stack_range(result)).begin()),
            );
        }
    }
}

impl CCGenerator {
    pub unsafe fn EmitCCValue(result: *mut VisitResult, values: *const Stack<basic_string<i8>>, out: *mut ostream) {
        let mut all_fields: vector_string = vector_string::new();
        let _all_fields = rt::guard(&raw mut all_fields);
        rt::ok!(CollectAllFields(result, values, &raw mut all_fields));
        if vector_string::size(&raw const all_fields) == 1 {
            op_shl_i8_char_traits_i8_allocator_i8(out, vector_string::op_index(&raw mut all_fields, 0));
        } else {
            op_shl_char_traits_i8_i8_ptr(out, c"std::make_tuple(".as_ptr());
            PrintCommaSeparatedList_vector_string(out, &raw const all_fields);
            op_shl_char_traits_i8_i8_ptr(out, c")".as_ptr());
        }
    }
}

pub static CCGenerator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque11CCGeneratorE", TorqueCodeGenerator_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGenerator_vtable {
    pub EmitSourcePosition: unsafe fn(*mut CCGenerator, SourcePosition, bool),
    pub EmitInstruction: unsafe fn(*mut CCGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_2:
        unsafe fn(*mut CCGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_3: unsafe fn(*mut CCGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_4: unsafe fn(*mut CCGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_5: unsafe fn(*mut CCGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_6: unsafe fn(*mut CCGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_7: unsafe fn(*mut CCGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_8: unsafe fn(*mut CCGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_9:
        unsafe fn(*mut CCGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_10:
        unsafe fn(*mut CCGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_11: unsafe fn(*mut CCGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_12: unsafe fn(*mut CCGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_13:
        unsafe fn(*mut CCGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_14: unsafe fn(*mut CCGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_15:
        unsafe fn(*mut CCGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_16: unsafe fn(*mut CCGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_17: unsafe fn(*mut CCGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_18: unsafe fn(*mut CCGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_19: unsafe fn(*mut CCGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_20: unsafe fn(*mut CCGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_21: unsafe fn(*mut CCGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub EmitInstruction_22: unsafe fn(*mut CCGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGenerator {
    pub base: TorqueCodeGenerator,
    pub is_cc_debug_: bool,
}

impl rt::Destroy for CCGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut CCGenerator) { CCGenerator::dtor(this) }
}

pub static CCGenerator_VTABLE: rt::Const<(rt::VTable<CCGenerator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: CCGenerator_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: CCGenerator_vtable {
        EmitSourcePosition: CCGenerator::EmitSourcePosition,
        EmitInstruction: CCGenerator::EmitInstruction_PushUninitializedInstruction_ref,
        EmitInstruction_2: CCGenerator::EmitInstruction_PushBuiltinPointerInstruction_ref,
        EmitInstruction_3: CCGenerator::EmitInstruction_LoadReferenceInstruction_ref,
        EmitInstruction_4: CCGenerator::EmitInstruction_StoreReferenceInstruction_ref,
        EmitInstruction_5: CCGenerator::EmitInstruction_LoadBitFieldInstruction_ref,
        EmitInstruction_6: CCGenerator::EmitInstruction_StoreBitFieldInstruction_ref,
        EmitInstruction_7: CCGenerator::EmitInstruction_CallCsaMacroInstruction_ref,
        EmitInstruction_8: CCGenerator::EmitInstruction_CallIntrinsicInstruction_ref,
        EmitInstruction_9: CCGenerator::EmitInstruction_NamespaceConstantInstruction_ref,
        EmitInstruction_10: CCGenerator::EmitInstruction_CallCsaMacroAndBranchInstruction_ref,
        EmitInstruction_11: CCGenerator::EmitInstruction_CallBuiltinInstruction_ref,
        EmitInstruction_12: CCGenerator::EmitInstruction_CallRuntimeInstruction_ref,
        EmitInstruction_13: CCGenerator::EmitInstruction_CallBuiltinPointerInstruction_ref,
        EmitInstruction_14: CCGenerator::EmitInstruction_BranchInstruction_ref,
        EmitInstruction_15: CCGenerator::EmitInstruction_ConstexprBranchInstruction_ref,
        EmitInstruction_16: CCGenerator::EmitInstruction,
        EmitInstruction_17: CCGenerator::EmitInstruction_GotoExternalInstruction_ref,
        EmitInstruction_18: CCGenerator::EmitInstruction_MakeLazyNodeInstruction_ref,
        EmitInstruction_19: CCGenerator::EmitInstruction_ReturnInstruction_ref,
        EmitInstruction_20: CCGenerator::EmitInstruction_PrintErrorInstruction_ref,
        EmitInstruction_21: CCGenerator::EmitInstruction_AbortInstruction_ref,
        EmitInstruction_22: CCGenerator::EmitInstruction_UnsafeCastInstruction_ref,
    },
},));

impl CCGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TorqueCodeGenerator::dtor(this as *mut TorqueCodeGenerator); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut ostream, is_cc_debug: bool) {
        TorqueCodeGenerator::ctor(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const CCGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_cc_debug_ = is_cc_debug;
    }
}
