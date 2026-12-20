// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/cc-generator.cc, src/torque/cc-generator.h

use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalStringStack, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move, add_move_str, add_str, add_str_move, add_str_string, basic_string, eq, eq_str};
use crate::lib::vector::{
    VectorBlockPtrAllocator_2, VectorField, VectorInstruction, VectorStringAllocator, VectorTypePtrAllocator,
};
use crate::src::base::iterator::{IteratorRangeType, reversed};
use crate::src::base::logging::check;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::constants::FieldSynchronization;
use crate::src::torque::declarable::{Callable, CallableVtable};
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
    AggregateType, BitField, StructType, Type, TypeVtable, VisitResult, lower_type, lowered_slot_count,
    project_struct_field,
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
    pub unsafe fn construct(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut basic_ostream, is_cc_debug: bool) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const CC_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).is_cc_debug = is_cc_debug;
    }
}

pub static CC_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque11CCGeneratorE", TORQUE_CODE_GENERATOR_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CCGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut CCGenerator, SourcePosition, bool),
    pub emit_instruction:
        unsafe fn(*mut CCGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_2:
        unsafe fn(*mut CCGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_3: unsafe fn(*mut CCGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_4: unsafe fn(*mut CCGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_5: unsafe fn(*mut CCGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_6: unsafe fn(*mut CCGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_7: unsafe fn(*mut CCGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_8: unsafe fn(*mut CCGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_9:
        unsafe fn(*mut CCGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_10:
        unsafe fn(*mut CCGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_11: unsafe fn(*mut CCGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_12: unsafe fn(*mut CCGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_13:
        unsafe fn(*mut CCGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_14: unsafe fn(*mut CCGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_15:
        unsafe fn(*mut CCGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_16: unsafe fn(*mut CCGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_17: unsafe fn(*mut CCGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_18: unsafe fn(*mut CCGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_19: unsafe fn(*mut CCGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_20: unsafe fn(*mut CCGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_21: unsafe fn(*mut CCGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_22: unsafe fn(*mut CCGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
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
        // Redirect the output of non-declarations into a buffer and only output
        // declarations right away.
        rt::local!(out_buffer, basic_stringstream);
        basic_stringstream::construct(out_buffer);
        let _out_buffer = rt::guard(out_buffer);
        let old_out = (*this).base.out;
        (*this).base.out = (out_buffer as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream;
        Self::emit_instruction_goto_instruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg))).0,
            parameters,
        );
        let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks((*this).base.cfg);
        for block in rt::values(
            VectorBlockPtrAllocator_2::begin_const(range).__i,
            VectorBlockPtrAllocator_2::end_const(range).__i,
        ) {
            if ControlFlowGraph::end((*this).base.cfg).to_bool()
                && *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end((*this).base.cfg)) == block
            {
                continue;
            }
            if Block::is_dead(block) {
                continue;
            }
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::ok!(Self::emit_block(t.p(), this, block));
                t.live();
            }
        }
        *ret = OptionalStringStack::new();
        let _result = rt::guard(ret);
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            {
                let mut t = rt::room!(optional<*mut Block>);
                rt::temp!(t_2, Stack<basic_string<i8>>);
                OptionalStringStack::assign_v_move(ret, {
                    rt::ok!(Self::emit_block(
                        t_2.p(),
                        this,
                        *optional::<*mut Block>::deref_mut_3({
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
            rt::temp!(t, basic_string<i8>);
            print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                basic_stringstream::str(t.p(), out_buffer);
                t.live()
            });
        }
        core::mem::forget(_result);
    }

    pub unsafe fn emit_block(ret: *mut Stack<basic_string<i8>>, this: *mut Self, block: *const Block) {
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  ".as_ptr()), {
                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                    t.live()
                }),
                c":\n".as_ptr(),
            );
        }
        *ret = Stack::<basic_string<i8>>::new();
        let _stack = rt::guard(ret);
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
                                        print_string(
                                            print_str(
                                                TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                                c"  ".as_ptr(),
                                            ),
                                            {
                                                if (*this).is_cc_debug {
                                                    let object =
                                                        *Stack::<*const Type>::peek(Block::input_types(block), i);
                                                    rt::ok!(((**(object as *const *const TypeVtable)).get_debug_type)(
                                                        t.p(),
                                                        object
                                                    ));
                                                } else {
                                                    let object =
                                                        *Stack::<*const Type>::peek(Block::input_types(block), i);
                                                    rt::ok!(((**(object as *const *const TypeVtable))
                                                        .get_runtime_type)(
                                                        t.p(), object
                                                    ));
                                                }
                                                t.live()
                                            },
                                        ),
                                        c" ".as_ptr(),
                                    ),
                                    Stack::<basic_string<i8>>::top(ret),
                                ),
                                c"{}; USE(".as_ptr(),
                            ),
                            Stack::<basic_string<i8>>::top(ret),
                        ),
                        c");\n".as_ptr(),
                    );
                }
            }
            BottomOffset::inc(&raw mut i);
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            report_error::<*const [i8; 58], *const [i8; 58]>(rt::literal(
                b"Not supported in C++ output: NamespaceConstantInstruction\0",
            ));
            return rt::nothing();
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
                    rt::ok!(Self::emit_cc_value(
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
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug {
                                                let object = *VectorTypePtrAllocator::index_const(lowered, i);
                                                rt::ok!(((**(object as *const *const TypeVtable)).get_debug_type)(
                                                    t.p(),
                                                    object
                                                ));
                                            } else {
                                                let object = *VectorTypePtrAllocator::index_const(lowered, i);
                                                rt::ok!(((**(object as *const *const TypeVtable)).get_runtime_type)(
                                                    t.p(),
                                                    object
                                                ));
                                            }
                                            t.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<basic_string<i8>>::top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::top(stack),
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
                            rt::ok!(((**(return_type as *const *const TypeVtable)).get_runtime_type)(
                                t.p(),
                                return_type
                            ));
                            t.live()
                        },
                        {
                            rt::ok!(((**(original_type as *const *const TypeVtable)).get_runtime_type)(
                                t_2.p(),
                                original_type
                            ));
                            t_2.live()
                        },
                    )
            } {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                c"static_cast<".as_ptr(),
                            ),
                            {
                                rt::ok!(((**(return_type as *const *const TypeVtable)).get_runtime_type)(
                                    t.p(),
                                    return_type
                                ));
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
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c");\n".as_ptr());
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
                                    print_string(
                                        print_str(
                                            TorqueCodeGenerator::decls(this as *mut TorqueCodeGenerator),
                                            c"  ".as_ptr(),
                                        ),
                                        {
                                            if (*this).is_cc_debug {
                                                let object = *VectorTypePtrAllocator::index_const(lowered, i);
                                                rt::ok!(((**(object as *const *const TypeVtable)).get_debug_type)(
                                                    t.p(),
                                                    object
                                                ));
                                            } else {
                                                let object = *VectorTypePtrAllocator::index_const(lowered, i);
                                                rt::ok!(((**(object as *const *const TypeVtable)).get_runtime_type)(
                                                    t.p(),
                                                    object
                                                ));
                                            }
                                            t.live()
                                        },
                                    ),
                                    c" ".as_ptr(),
                                ),
                                Stack::<basic_string<i8>>::top(stack),
                            ),
                            c"{}; USE(".as_ptr(),
                        ),
                        Stack::<basic_string<i8>>::top(stack),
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
        } else if VectorStringAllocator::size(&raw const results) == 1 {
            print_str(
                print_string(
                    TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                    VectorStringAllocator::index(&raw mut results, 0),
                ),
                if (*this).is_cc_debug { c", ".as_ptr() } else { c" = ".as_ptr() },
            );
        }
        if (*this).is_cc_debug {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        ((**((*instruction).macro_ as *const *const CallableVtable)).cc_debug_name)(
                            t.p(),
                            (*instruction).macro_ as *const Callable,
                        );
                        t.live()
                    }),
                    c"(accessor".as_ptr(),
                );
            }
            if !VectorStringAllocator::empty(args) {
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c", ".as_ptr());
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        ((**((*instruction).macro_ as *const *const CallableVtable)).cc_name)(
                            t.p(),
                            (*instruction).macro_ as *const Callable,
                        );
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  if (".as_ptr()),
                    {
                        Stack::<basic_string<i8>>::pop_string(t.p(), stack);
                        t.live()
                    },
                ),
                c") {\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            Self::emit_goto(this, (*instruction).if_true, stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  } else {\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            Self::emit_goto(this, (*instruction).if_false, stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        print_str(
            print_string(
                print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  if ((".as_ptr()),
                &raw const (*instruction).condition,
            ),
            c")) {\n".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            Self::emit_goto(this, (*instruction).if_true, stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  } else {\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            Self::emit_goto(this, (*instruction).if_false, stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"    ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"  }\n".as_ptr());
    }

    pub unsafe fn emit_goto(
        this: *mut Self,
        destination: *const Block,
        stack: *mut Stack<basic_string<i8>>,
        indentation: *mut basic_string<i8>,
    ) {
        let destination_definitions: *const Stack<DefinitionLocation> = Block::input_definitions(destination);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
            let def = *Stack::<DefinitionLocation>::peek(destination_definitions, i);
            if DefinitionLocation::is_phi_from_block(&raw const def, destination) {
                {
                    rt::temp!(t, basic_string<i8>);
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
                            Stack::<basic_string<i8>>::peek(stack, i),
                        ),
                        c";\n".as_ptr(),
                    );
                }
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, basic_string<i8>);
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Self::emit_goto(this, (*instruction).destination, stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"  ".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<basic_string<i8>>,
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            report_error::<*const [i8; 36], *const [i8; 36]>(rt::literal(b"Not supported in C++ output: Return\0"));
            return rt::nothing();
        }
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
        stack: *mut Stack<basic_string<i8>>,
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
                rt::local!(file, basic_string<i8>);
                string_literal_quote(file, SourceFileMap::path_from_v8_root((*instruction).pos.source));
                let _file = rt::guard(file);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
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
                                    add_str_move(t_3.p(), c"static_cast<".as_ptr(), {
                                        rt::ok!(((**((*instruction).destination_type as *const *const TypeVtable))
                                            .get_runtime_type)(
                                            t.p(), (*instruction).destination_type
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
        if !(*this).is_cc_debug {
            rt::local!(result_type, basic_string<i8>);
            rt::ok!(((**((*instruction).type_ as *const *const TypeVtable)).get_runtime_type)(
                result_type,
                (*instruction).type_
            ));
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
            if ((**((*instruction).type_ as *const *const TypeVtable)).is_subtype_of)(
                (*instruction).type_,
                rt::ok!(TypeOracle::get_tagged_type()),
            ) {
                // Currently, all of the tagged loads we emit are for smi values, so there
                // is no point in providing an PtrComprCageBase. If at some point we start
                // emitting loads for tagged fields which might be HeapObjects, then we
                // should plumb an PtrComprCageBase through the generated functions that
                // need it.
                if !((**((*instruction).type_ as *const *const TypeVtable)).is_subtype_of)(
                    (*instruction).type_,
                    rt::ok!(TypeOracle::get_smi_type()),
                ) {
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
            rt::local!(result_type, basic_string<i8>);
            rt::ok!(((**((*instruction).type_ as *const *const TypeVtable)).get_debug_type)(
                result_type,
                (*instruction).type_
            ));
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
            if ((**((*instruction).type_ as *const *const TypeVtable)).is_subtype_of)(
                (*instruction).type_,
                rt::ok!(TypeOracle::get_tagged_type()),
            ) {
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
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            report_error::<*const [i8; 44], *const [i8; 44]>(rt::literal(
                b"Not supported in C++ output: StoreReference\0",
            ));
            return rt::nothing();
        }
    }
}

pub unsafe fn get_bit_field_specialization(ret: *mut basic_string<i8>, container: *const Type, field: *const BitField) {
    rt::local!(stream, basic_stringstream);
    basic_stringstream::construct(stream);
    let _stream = rt::guard(stream);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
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
                                (*field).offset,
                            ),
                            c", ".as_ptr(),
                        ),
                        (*field).num_bits,
                    ),
                    c", ".as_ptr(),
                ),
                {
                    rt::ok!(((**(container as *const *const TypeVtable)).get_constexpr_generated_type_name)(
                        t_2.p(),
                        container
                    ));
                    t_2.live()
                },
            ),
            c">".as_ptr(),
        );
    }
    basic_stringstream::str(ret, stream);
}

impl CCGenerator {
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
        let mut struct_type = (*instruction).bit_field_struct_type;
        {
            rt::temp!(t, basic_string<i8>);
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
                                        rt::ok!(((**((*instruction).bit_field.name_and_type.type_
                                            as *const *const TypeVtable))
                                            .get_runtime_type)(
                                            t.p(), (*instruction).bit_field.name_and_type.type_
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::assign_move(&raw mut bit_field_struct, {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"Internals::SmiValue(".as_ptr(), &raw const bit_field_struct);
                                t.live()
                            },
                            c")".as_ptr(),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::assign_move(&raw mut bit_field_struct, {
                        add_str_string(t.p(), &raw const bit_field_struct, c".value()".as_ptr());
                        t.live()
                    });
                }
            }
            struct_type = *optional::<*const Type>::deref_mut(&raw mut smi_tagged_type);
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
        stack: *mut Stack<basic_string<i8>>,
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
    values: *const Stack<basic_string<i8>>,
    all_fields: *mut VectorStringAllocator,
) {
    if !VisitResult::is_on_stack(result) {
        VectorStringAllocator::push_back_string_basic_string(all_fields, VisitResult::constexpr_value(result));
    } else {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(VisitResult::type_(result));
        if struct_type.to_bool() {
            let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
                &raw mut struct_type
            ) as *const AggregateType));
            for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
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
            VectorStringAllocator::push_back_string_basic_string(
                all_fields,
                Stack::<basic_string<i8>>::peek(values, (*VisitResult::stack_range(result)).begin()),
            );
        }
    }
}

impl CCGenerator {
    pub unsafe fn emit_cc_value(
        result: *mut VisitResult,
        values: *const Stack<basic_string<i8>>,
        out: *mut basic_ostream,
    ) {
        rt::scoped!(VectorStringAllocator, all_fields = VectorStringAllocator::new());
        rt::ok!(collect_all_fields(result, values, &raw mut all_fields));
        if VectorStringAllocator::size(&raw const all_fields) == 1 {
            print_string(out, VectorStringAllocator::index(&raw mut all_fields, 0));
        } else {
            print_str(out, c"std::make_tuple(".as_ptr());
            print_comma_separated_list_string(out, &raw const all_fields);
            print_str(out, c")".as_ptr());
        }
    }
}
