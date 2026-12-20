// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cc-generator.cc, src/torque/cc-generator.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__vector::vector::vector_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::field_synchronization;
use crate::src::torque::copies::lib::__algorithm::reverse::reverse___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_a143, reverse_iterator___wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_Stack_string, optional_const_StructType_ptr, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__vector::vector::{
    vector_Block_ptr, vector_Field, vector_Instruction, vector_const_Type_ptr,
};
use crate::src::torque::copies::src::base::iterator::Reversed_const_vector_const_Type_ptr;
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
    AggregateType, BitField, LowerType, LoweredSlotCount, ProjectStructField, Type, Type_vtable, VisitResult,
};
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, PrintCommaSeparatedList_vector_string, ReportError_i8_array_ref_d404,
    ReportError_string, Stack_DefinitionLocation, Stack_const_Type_ptr, Stack_string, StringLiteralQuote,
    torque_Error_i8_array_ref_i8_array_ref_80_a46cd, torque_ReportError_i8_array_ref_i8_array_ref_95_0de66,
    torque_ReportError_i8_array_ref_i8_array_ref_95_44917, torque_ReportError_i8_array_ref_i8_array_ref_95_5c0d1,
    torque_ReportError_i8_array_ref_i8_array_ref_95_5fe0b, torque_ReportError_i8_array_ref_i8_array_ref_95_7c001,
    torque_ReportError_i8_array_ref_i8_array_ref_95_83fca, torque_ReportError_i8_array_ref_i8_array_ref_95_8d569,
    torque_ReportError_i8_array_ref_i8_array_ref_95_99fc4, torque_ReportError_i8_array_ref_i8_array_ref_95_afacd,
    torque_ReportError_i8_array_ref_i8_array_ref_95_b8671, torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae,
    torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d, torque_ReportError_i8_array_ref_i8_array_ref_95_db34d,
};
use crate::third_party::libc__::src::src::string::to_string_i32;

impl CCGenerator {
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
        // Redirect the output of non-declarations into a buffer and only output
        // declarations right away.
        rt::large!(out_buffer, stringstream);
        stringstream::ctor(out_buffer);
        let _out_buffer = rt::guard(out_buffer);
        let old_out = (*this).base.out_;
        (*this).base.out_ = (out_buffer as *mut u8).add(16) as *mut ostream;
        Self::EmitInstruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg_))).0,
            parameters,
        );
        let range_1: *const vector_Block_ptr = ControlFlowGraph::blocks((*this).base.cfg_);
        for block in rt::values(vector_Block_ptr::begin_const(range_1).__i_, vector_Block_ptr::end_const(range_1).__i_)
        {
            if ControlFlowGraph::end((*this).base.cfg_).to_bool()
                && *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end((*this).base.cfg_)) == block
            {
                continue;
            }
            if Block::IsDead(block) {
                continue;
            }
            {
                rt::temp!(t_1, Stack_string);
                rt::ok!(Self::EmitBlock(t_1.p(), this, block));
                t_1.live()
            };
        }
        *ret = optional_Stack_string::new();
        let _result = rt::guard(ret);
        if ControlFlowGraph::end((*this).base.cfg_).to_bool() {
            {
                let mut t_3 = rt::room!(optional_Block_ptr);
                rt::temp!(t_2, Stack_string);
                optional_Stack_string::op_assign_Stack_string_0(ret, {
                    rt::ok!(Self::EmitBlock(
                        t_2.p(),
                        this,
                        *optional_Block_ptr::__Cr_op_deref_b5300({
                            t_3 = ControlFlowGraph::end((*this).base.cfg_);
                            &raw mut t_3
                        })
                    ));
                    t_2.live()
                })
            };
        }
        // All declarations have been printed now, so we can append the buffered
        // output and redirect back to the original output stream.
        (*this).base.out_ = old_out;
        {
            rt::temp!(t_4, string);
            op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                stringstream::str__const(t_4.p(), out_buffer);
                t_4.live()
            })
        };
        _result.forget();
    }

    pub unsafe fn EmitBlock(ret: *mut Stack_string, this: *mut Self, block: *const Block) {
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        {
            rt::temp!(t_1, string);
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
            )
        };
        *ret = Stack_string::new();
        let _stack = rt::guard(ret);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))) {
            let def: *const DefinitionLocation = Stack_DefinitionLocation::Peek(Block::InputDefinitions(block), i);
            {
                rt::temp!(t_2, string);
                Stack_string::Push(ret, {
                    TorqueCodeGenerator::DefinitionToVariable(t_2.p(), this as *mut TorqueCodeGenerator, def);
                    t_2.live()
                });
            }
            if DefinitionLocation::IsPhiFromBlock(def, block) {
                {
                    rt::temp!(t_3, string);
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
                                                        *Stack_const_Type_ptr::Peek(Block::InputTypes(block), i);
                                                    rt::ok!(((**(this_4 as *const *const Type_vtable)).GetDebugType)(
                                                        t_3.p(),
                                                        this_4
                                                    ));
                                                } else {
                                                    let this_5 =
                                                        *Stack_const_Type_ptr::Peek(Block::InputTypes(block), i);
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
                                    Stack_string::Top(ret),
                                ),
                                c"{}; USE(".as_ptr(),
                            ),
                            Stack_string::Top(ret),
                        ),
                        c");\n".as_ptr(),
                    )
                };
            }
            BottomOffset::op_inc(&raw mut i);
        }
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
                                c"  // ".as_ptr(),
                            ),
                            &raw const file,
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
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_ca03d(
                c"Not supported in C++ output: PushUninitialized".as_ptr() as *const [i8; 47],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_PushBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_44917(
                c"Not supported in C++ output: PushBuiltinPointer".as_ptr() as *const [i8; 48],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_NamespaceConstantInstruction_ref(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_afacd(
                c"Not supported in C++ output: NamespaceConstantInstruction".as_ptr() as *const [i8; 58],
            );
            return rt::nothing();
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
                    rt::ok!(Self::EmitCCValue(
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
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug_ {
                                                let this_6 =
                                                    *vector_const_Type_ptr::op_index_const(&raw const lowered, i);
                                                rt::ok!(((**(this_6 as *const *const Type_vtable)).GetDebugType)(
                                                    t_5.p(),
                                                    this_6
                                                ));
                                            } else {
                                                let this_7 =
                                                    *vector_const_Type_ptr::op_index_const(&raw const lowered, i);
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
                                Stack_string::Top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack_string::Top(stack),
                    ),
                    c");\n".as_ptr(),
                )
            };
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr());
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
                rt::temp!(t_8, string);
                rt::temp!(t_9, string);
                !Type::StructSupertype(original_type).to_bool()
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
                    rt::temp!(t_10, string);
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
                    )
                };
            }
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%GetClassMapConstant".as_ptr(),
        ) {
            {
                torque_ReportError_i8_array_ref_i8_array_ref_95_83fca(
                    c"C++ generator doesn't yet support %GetClassMapConstant".as_ptr() as *const [i8; 55],
                );
                return rt::nothing();
            };
        } else if op_eq_i8_char_traits_i8_allocator_i8(
            Callable::ExternalName((*instruction).intrinsic as *const Callable),
            c"%FromConstexpr".as_ptr(),
        ) {
            if vector_const_Type_ptr::size(&raw const parameter_types) != 1
                || !{
                    let this_11 = *vector_const_Type_ptr::op_index(&raw mut parameter_types, 0);
                    ((**(this_11 as *const *const Type_vtable)).IsConstexpr)(this_11)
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
                rt::temp!(t_12, string);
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
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const args,
        );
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
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug_ {
                                                let this_6 =
                                                    *vector_const_Type_ptr::op_index_const(&raw const lowered, i);
                                                rt::ok!(((**(this_6 as *const *const Type_vtable)).GetDebugType)(
                                                    t_5.p(),
                                                    this_6
                                                ));
                                            } else {
                                                let this_7 =
                                                    *vector_const_Type_ptr::op_index_const(&raw const lowered, i);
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
                                Stack_string::Top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack_string::Top(stack),
                    ),
                    c");\n".as_ptr(),
                )
            };
            i = i.wrapping_add(1);
        }
        rt::check!(!(*instruction).catch_block.to_bool(), V8_Fatal, c"!instruction.catch_block");
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            if (*this).is_cc_debug_ { c"  ASSIGN_OR_RETURN(".as_ptr() } else { c"  ".as_ptr() },
        );
        if Type::StructSupertype(return_type).base.base.base.base.base.has_value() {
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
        } else if vector_string::__Cr_size_const_63bba(&raw const results) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    vector_string::__Cr_op_index_usize_17402(&raw mut results, 0),
                ),
                if (*this).is_cc_debug_ { c", ".as_ptr() } else { c" = ".as_ptr() },
            );
        }
        if (*this).is_cc_debug_ {
            {
                rt::temp!(t_8, string);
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
                )
            };
            if !vector_string::__Cr_empty_const_5d452(&raw const args) {
                op_shl_char_traits_i8_i8_ptr(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    c", ".as_ptr(),
                );
            }
        } else {
            {
                rt::temp!(t_9, string);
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
                )
            };
        }
        PrintCommaSeparatedList_vector_string(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const args,
        );
        if (*this).is_cc_debug_ {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"));\n".as_ptr());
        } else {
            op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
        }
    }

    pub unsafe fn EmitInstruction_CallCsaMacroAndBranchInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_c7aae(
                c"Not supported in C++ output: CallCsaMacroAndBranch".as_ptr() as *const [i8; 51],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_MakeLazyNodeInstruction_ref(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                c"Not supported in C++ output: MakeLazyNode".as_ptr() as *const [i8; 42],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_5fe0b(
                c"Not supported in C++ output: CallBuiltin".as_ptr() as *const [i8; 41]
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_44917(
                c"Not supported in C++ output: CallBuiltinPointer".as_ptr() as *const [i8; 48],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_CallRuntimeInstruction_ref(
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_5fe0b(
                c"Not supported in C++ output: CallRuntime".as_ptr() as *const [i8; 41]
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_BranchInstruction_ref(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"  if (".as_ptr(),
                    ),
                    {
                        Stack_string::Pop(t_1.p(), stack);
                        t_1.live()
                    },
                ),
                c") {\n".as_ptr(),
            )
        };
        {
            rt::temp!(t_2, string);
            Self::EmitGoto(this, (*instruction).if_true, stack, {
                string::ctor_0(t_2.p(), c"    ".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            c"  } else {\n".as_ptr(),
        );
        {
            rt::temp!(t_3, string);
            Self::EmitGoto(this, (*instruction).if_false, stack, {
                string::ctor_0(t_3.p(), c"    ".as_ptr(), rt::zeroed!(allocator_i8));
                t_3.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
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
                    c"  if ((".as_ptr(),
                ),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            Self::EmitGoto(this, (*instruction).if_true, stack, {
                string::ctor_0(t_1.p(), c"    ".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            c"  } else {\n".as_ptr(),
        );
        {
            rt::temp!(t_2, string);
            Self::EmitGoto(this, (*instruction).if_false, stack, {
                string::ctor_0(t_2.p(), c"    ".as_ptr(), rt::zeroed!(allocator_i8));
                t_2.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn EmitGoto(
        this: *mut Self,
        destination: *const Block,
        stack: *mut Stack_string,
        indentation: *mut string,
    ) {
        let destination_definitions: *const Stack_DefinitionLocation = Block::InputDefinitions(destination);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_string::AboveTop(stack)) {
            let def = *Stack_DefinitionLocation::Peek(destination_definitions, i);
            if DefinitionLocation::IsPhiFromBlock(&raw const def, destination) {
                {
                    rt::temp!(t_1, string);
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
                            Stack_string::Peek(stack, i),
                        ),
                        c";\n".as_ptr(),
                    )
                };
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_2, string);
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
            )
        };
    }

    pub unsafe fn EmitInstruction(this: *mut Self, instruction: *const GotoInstruction, stack: *mut Stack_string) {
        {
            rt::temp!(t_1, string);
            Self::EmitGoto(this, (*instruction).destination, stack, {
                string::ctor_0(t_1.p(), c"  ".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
    }

    pub unsafe fn EmitInstruction_GotoExternalInstruction_ref(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_8d569(
                c"Not supported in C++ output: GotoExternal".as_ptr() as *const [i8; 42],
            );
            return rt::nothing();
        }
    }

    pub unsafe fn EmitInstruction_ReturnInstruction_ref(
        this: *mut Self,
        instruction: *const ReturnInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_b8671(
                c"Not supported in C++ output: Return".as_ptr() as *const [i8; 36]
            );
            return rt::nothing();
        }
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
                        c"  std::cerr << ".as_ptr(),
                    ),
                    {
                        StringLiteralQuote(t_1.p(), &raw const (*instruction).message);
                        t_1.live()
                    },
                ),
                c";\n".as_ptr(),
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
                let mut file = rt::room!(string);
                StringLiteralQuote(&raw mut file, SourceFileMap::PathFromV8Root((*instruction).pos.source));
                let _file = rt::guard(&raw mut file);
                {
                    rt::temp!(t_1, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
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
                                    &raw const file,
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
                    )
                };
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
        if !(*this).is_cc_debug_ {
            let mut result_type = rt::room!(string);
            rt::ok!(((**((*instruction).type_ as *const *const Type_vtable)).GetRuntimeType)(
                &raw mut result_type,
                (*instruction).type_
            ));
            let _result_type = rt::guard(&raw mut result_type);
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
                                    &raw const result_type,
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
                        torque_Error_i8_array_ref_i8_array_ref_80_a46cd(
                            t_2.p(),
                            c"Not supported in C++ output: LoadReference on non-smi tagged value".as_ptr()
                                as *const [i8; 67],
                        );
                        t_2.live()
                    };
                }
                if (*instruction).synchronization != field_synchronization::kNone {
                    // TODO(ishell): generate proper TaggedField<..>::load() call once
                    // there's a real use case.
                    {
                        torque_ReportError_i8_array_ref_i8_array_ref_95_5c0d1(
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
                                        &raw const result_type,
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
                            torque_ReportError_i8_array_ref_i8_array_ref_95_7c001(
                                c"Torque doesn't support @cppAcquireLoad on untagged data".as_ptr() as *const [i8; 56],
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
                                &raw const result_type,
                            ),
                            c">(".as_ptr(),
                        ),
                        &raw const offset,
                    ),
                    c");\n".as_ptr(),
                );
            }
        } else {
            let mut result_type = rt::room!(string);
            rt::ok!(((**((*instruction).type_ as *const *const Type_vtable)).GetDebugType)(
                &raw mut result_type,
                (*instruction).type_
            ));
            let _result_type_2 = rt::guard(&raw mut result_type);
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
                                    &raw const result_type,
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
                                                &raw const result_type,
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
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_0de66(
                c"Not supported in C++ output: StoreReference".as_ptr() as *const [i8; 44],
            );
            return rt::nothing();
        }
    }
}

pub unsafe fn GetBitFieldSpecialization(ret: *mut string, container: *const Type, field: *const BitField) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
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
        )
    };
    stringstream::str__const(ret, stream);
}

impl CCGenerator {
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
        let mut struct_type = (*instruction).bit_field_struct_type;
        {
            rt::temp!(t_2, string);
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
            )
        };
        let mut smi_tagged_type = Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()));
        if smi_tagged_type.to_bool() {
            // Get the untagged value and its type.
            if (*this).is_cc_debug_ {
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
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
                    })
                };
            } else {
                {
                    rt::temp!(t_5, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut bit_field_struct, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_5.p(),
                            &raw const bit_field_struct,
                            c".value()".as_ptr(),
                        );
                        t_5.live()
                    })
                };
            }
            struct_type = *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut smi_tagged_type);
        }
        {
            rt::temp!(t_6, string);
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
            )
        };
    }

    pub unsafe fn EmitInstruction_StoreBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        {
            torque_ReportError_i8_array_ref_i8_array_ref_95_db34d(
                c"Not supported in C++ output: StoreBitField".as_ptr() as *const [i8; 43],
            );
            return rt::nothing();
        }
    }
}

pub unsafe fn CollectAllFields(
    result: *const VisitResult,
    values: *const Stack_string,
    all_fields: *mut vector_string,
) {
    if !VisitResult::IsOnStack(result) {
        vector_string::__Cr_push_back_string_ref_4b0a3(all_fields, VisitResult::constexpr_value(result));
    } else {
        let mut struct_type = Type::StructSupertype(VisitResult::type_(result));
        if struct_type.to_bool() {
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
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
                Stack_string::Peek(values, (*VisitResult::stack_range(result)).begin()),
            );
        }
    }
}

impl CCGenerator {
    // static
    pub unsafe fn EmitCCValue(result: *mut VisitResult, values: *const Stack_string, out: *mut ostream) {
        let mut all_fields = vector_string::__Cr_new_47bef();
        let _all_fields = rt::guard(&raw mut all_fields);
        rt::ok!(CollectAllFields(result, values, &raw mut all_fields));
        if vector_string::__Cr_size_const_63bba(&raw const all_fields) == 1 {
            op_shl_i8_char_traits_i8_allocator_i8(
                out,
                vector_string::__Cr_op_index_usize_17402(&raw mut all_fields, 0),
            );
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
    pub EmitInstruction: unsafe fn(*mut CCGenerator, *const PushUninitializedInstruction, *mut Stack_string),
    pub EmitInstruction_2: unsafe fn(*mut CCGenerator, *const PushBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_3: unsafe fn(*mut CCGenerator, *const LoadReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_4: unsafe fn(*mut CCGenerator, *const StoreReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_5: unsafe fn(*mut CCGenerator, *const LoadBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_6: unsafe fn(*mut CCGenerator, *const StoreBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_7: unsafe fn(*mut CCGenerator, *const CallCsaMacroInstruction, *mut Stack_string),
    pub EmitInstruction_8: unsafe fn(*mut CCGenerator, *const CallIntrinsicInstruction, *mut Stack_string),
    pub EmitInstruction_9: unsafe fn(*mut CCGenerator, *const NamespaceConstantInstruction, *mut Stack_string),
    pub EmitInstruction_10: unsafe fn(*mut CCGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack_string),
    pub EmitInstruction_11: unsafe fn(*mut CCGenerator, *const CallBuiltinInstruction, *mut Stack_string),
    pub EmitInstruction_12: unsafe fn(*mut CCGenerator, *const CallRuntimeInstruction, *mut Stack_string),
    pub EmitInstruction_13: unsafe fn(*mut CCGenerator, *const CallBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_14: unsafe fn(*mut CCGenerator, *const BranchInstruction, *mut Stack_string),
    pub EmitInstruction_15: unsafe fn(*mut CCGenerator, *const ConstexprBranchInstruction, *mut Stack_string),
    pub EmitInstruction_16: unsafe fn(*mut CCGenerator, *const GotoInstruction, *mut Stack_string),
    pub EmitInstruction_17: unsafe fn(*mut CCGenerator, *const GotoExternalInstruction, *mut Stack_string),
    pub EmitInstruction_18: unsafe fn(*mut CCGenerator, *const MakeLazyNodeInstruction, *mut Stack_string),
    pub EmitInstruction_19: unsafe fn(*mut CCGenerator, *const ReturnInstruction, *mut Stack_string),
    pub EmitInstruction_20: unsafe fn(*mut CCGenerator, *const PrintErrorInstruction, *mut Stack_string),
    pub EmitInstruction_21: unsafe fn(*mut CCGenerator, *const AbortInstruction, *mut Stack_string),
    pub EmitInstruction_22: unsafe fn(*mut CCGenerator, *const UnsafeCastInstruction, *mut Stack_string),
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
