// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/rust-generator.cc, src/torque/rust-generator.h

use crate::copies::lib::istream::{basic_istream, getline_with_dlm};
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::core_::tunable;
use crate::lib::string;
use crate::lib::algorithm::{count_if, none_of_wrap_iter, replace, reverse_ptr___wrap_iter};
use crate::lib::ctype::{isalnum, isdigit};
use crate::lib::hash_table::HashConstIteratorString_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, setprecision};
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{
    ReverseIteratorString, __wrap_iter, eq_wrap_iter_wrap_iter, ne_ptr___wrap_iter, reverse_iterator,
};
use crate::lib::map::{MapExternMacro, MapStringBasicStringExternMacro, MapStringBasicStringString, __map_iterator, ne};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeStringBasicString, allocator};
use crate::lib::optional::{NULLOPT, OptionalStringBasicString, OptionalStringStack, optional};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::{SetCppInclude, SetStringString};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{
    CharTraitsI8, add, add_move, add_move_move, add_move_str, add_str, add_str_move, add_str_string, basic_string,
    eq_str,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeConstIteratorCppInclude, TreeIteratorExternMacro, TreeIteratorStringBasicStringConst, __tree_node,
    ne_tree_const_iterator,
};
use crate::lib::unordered_map::{UnorderedMapStringBasicStringString, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{
    PairStringBasicStringConstExternMacro, PairStringBasicStringConstStringBasicStringConst,
    PairStringValueTypeTreeIteratorMapIteratorString, PairStringViewBasicStringViewStr,
};
use crate::lib::vector::{
    VectorBlockPtrAllocator_2, VectorDeclarableUniquePtrAllocator, VectorExternMacro, VectorField, VectorIdentifier_2,
    VectorInstruction, VectorLabelDeclaration, VectorStringAllocator, VectorStringPairAllocatorString,
    VectorStringVectorAllocator, VectorTypePtrAllocator,
};
use crate::opaque::{ValueTypeExternMacro, ValueTypeStringBasicStringConst};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::iterator::{IteratorRangeType, iterator_range, reversed};
use crate::src::base::logging::check;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::Construct;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::vector;
use crate::src::torque::copies::lib::algorithm::stable_sort;
use crate::src::torque::copies::lib::string_view::eq;
use crate::src::torque::declarable::{
    Builtin, BuiltinKind, Call, Callable, Declarable, ExternMacro, Macro, NamespaceConstant, TorqueMacro, Value,
};
use crate::src::torque::global_context::{CppInclude, GlobalContext, TargetArchitecture};
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GetValueDefinition, GotoExternalInstruction, GotoInstruction,
    LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction,
    PrintErrorInstruction, PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction,
    StoreBitFieldInstruction, StoreReferenceInstruction, UnsafeCastInstruction,
};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_code_generator::{TORQUE_CODE_GENERATOR_TYPE_INFO, TorqueCodeGenerator};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Signature, StructType, Type, TypeBase, TypeVtable,
    VisitResult, is_pointer_size_integral_type, lower_type, lowered_slot_count,
};
use crate::src::torque::utils::{
    BottomOffset, IncludeGuardScope, NamespaceScope, Stack, camelify_string, print_comma_separated_list_list,
    print_comma_separated_list_string, report_error, report_error_5, report_error_i8_6, string_literal_quote,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::offset_of;

/// `torque -output-rust` writes the macros and builtins as Rust, where
/// CSAGenerator writes C++. Both build the same graphs, with the same
/// CodeAssembler.
///
/// The Rust has no types of nodes: Torque has checked them already. Each node is
/// a `Node`, and each struct is the row of its nodes. Values that Torque's
/// program computes itself (constexpr) are an isize for all integers and enums,
/// a bool, an f64, or a `str`, C's string. What needs C++'s types is a function
/// or a constant of the border.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage: optional<BuiltinKind>,
    pub indent: basic_string<i8>,
    /// What a block declares: its nodes, and variables and lazy nodes.
    pub nodes: VectorStringAllocator,
    pub declarations: basic_stringstream,
}

impl RustGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const RUST_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        basic_stringstream::destroy(&raw mut (*this).declarations);
        VectorStringAllocator::destroy_8(&raw mut (*this).nodes);
        <basic_string<i8>>::destroy(&raw mut (*this).indent);
        TorqueCodeGenerator::destroy(this as *mut TorqueCodeGenerator);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cfg: *const ControlFlowGraph,
        out: *mut basic_ostream,
        linkage: optional<BuiltinKind>,
    ) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);

        (*this).base.vptr = &raw const RUST_GENERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).linkage = linkage;
        <basic_string<i8>>::construct_with_s(&raw mut (*this).indent, c"    ".as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).nodes = VectorStringAllocator::new();

        basic_stringstream::construct(&raw mut (*this).declarations);
    }

    #[inline]
    pub unsafe fn line(this: *mut Self) -> *mut basic_ostream {
        print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), &raw const (*this).indent)
    }
}

pub static RUST_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque13RustGeneratorE", TORQUE_CODE_GENERATOR_TYPE_INFO.p()),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGeneratorVtable {
    pub emit_source_position: unsafe fn(*mut RustGenerator, SourcePosition, bool),
    pub emit_instruction:
        unsafe fn(*mut RustGenerator, *const PushUninitializedInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_2:
        unsafe fn(*mut RustGenerator, *const PushBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_3:
        unsafe fn(*mut RustGenerator, *const LoadReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_4:
        unsafe fn(*mut RustGenerator, *const StoreReferenceInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_5: unsafe fn(*mut RustGenerator, *const LoadBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_6:
        unsafe fn(*mut RustGenerator, *const StoreBitFieldInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_7: unsafe fn(*mut RustGenerator, *const CallCsaMacroInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_8:
        unsafe fn(*mut RustGenerator, *const CallIntrinsicInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_9:
        unsafe fn(*mut RustGenerator, *const NamespaceConstantInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_10:
        unsafe fn(*mut RustGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_11: unsafe fn(*mut RustGenerator, *const CallBuiltinInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_12: unsafe fn(*mut RustGenerator, *const CallRuntimeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_13:
        unsafe fn(*mut RustGenerator, *const CallBuiltinPointerInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_14: unsafe fn(*mut RustGenerator, *const BranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_15:
        unsafe fn(*mut RustGenerator, *const ConstexprBranchInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_16: unsafe fn(*mut RustGenerator, *const GotoInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_17:
        unsafe fn(*mut RustGenerator, *const GotoExternalInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_18:
        unsafe fn(*mut RustGenerator, *const MakeLazyNodeInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_19: unsafe fn(*mut RustGenerator, *const ReturnInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_20: unsafe fn(*mut RustGenerator, *const PrintErrorInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_21: unsafe fn(*mut RustGenerator, *const AbortInstruction, *mut Stack<basic_string<i8>>),
    pub emit_instruction_22: unsafe fn(*mut RustGenerator, *const UnsafeCastInstruction, *mut Stack<basic_string<i8>>),
}

impl rt::Destroy for RustGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustGenerator) { RustGenerator::destroy(this) }
}

pub static RUST_GENERATOR_VTABLE: rt::Const<(rt::VTable<RustGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RUST_GENERATOR_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RustGeneratorVtable {
        emit_source_position: RustGenerator::emit_source_position,
        emit_instruction: RustGenerator::emit_instruction,
        emit_instruction_2: RustGenerator::emit_instruction_push_builtin_pointer_instruction,
        emit_instruction_3: RustGenerator::emit_instruction_load_reference_instruction,
        emit_instruction_4: RustGenerator::emit_instruction_store_reference_instruction,
        emit_instruction_5: RustGenerator::emit_instruction_load_bit_field_instruction,
        emit_instruction_6: RustGenerator::emit_instruction_store_bit_field_instruction,
        emit_instruction_7: RustGenerator::emit_instruction_call_csa_macro_instruction,
        emit_instruction_8: RustGenerator::emit_instruction_call_intrinsic_instruction,
        emit_instruction_9: RustGenerator::emit_instruction_namespace_constant_instruction,
        emit_instruction_10: RustGenerator::emit_instruction_call_csa_macro_and_branch_instruction,
        emit_instruction_11: RustGenerator::emit_instruction_call_builtin_instruction,
        emit_instruction_12: RustGenerator::emit_instruction_call_runtime_instruction,
        emit_instruction_13: RustGenerator::emit_instruction_call_builtin_pointer_instruction,
        emit_instruction_14: RustGenerator::emit_instruction_branch_instruction,
        emit_instruction_15: RustGenerator::emit_instruction_constexpr_branch_instruction,
        emit_instruction_16: RustGenerator::emit_instruction_goto_instruction,
        emit_instruction_17: RustGenerator::emit_instruction_goto_external_instruction,
        emit_instruction_18: RustGenerator::emit_instruction_make_lazy_node_instruction,
        emit_instruction_19: RustGenerator::emit_instruction_return_instruction,
        emit_instruction_20: RustGenerator::emit_instruction_print_error_instruction,
        emit_instruction_21: RustGenerator::emit_instruction_abort_instruction,
        emit_instruction_22: RustGenerator::emit_instruction_unsafe_cast_instruction,
    },
},));

/// The border between the Rust that Torque writes and V8's C++, torque-border.h
/// and torque-border.cc. It has the functions that the Rust code calls and the
/// constants that it names: Clang resolves overloads, default arguments and
/// conversions there. In the other direction, it has V8's builtins and exported
/// macros, which call Rust.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustBorder {
    /// C++ text of all constants and functions that somebody has asked for. The
    /// code of a macro that is only inlined is never written, so not all of them
    /// are used.
    pub constants: MapStringBasicStringString,
    pub functions: MapStringBasicStringString,
    pub extern_macro_names: MapStringBasicStringExternMacro,
    pub used: SetStringString,
    pub files: MapStringBasicStringString,
}

impl RustBorder {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MapStringBasicStringString::construct(&raw mut (*this).constants);
        MapStringBasicStringString::construct(&raw mut (*this).functions);
        MapStringBasicStringExternMacro::construct(&raw mut (*this).extern_macro_names);
        SetStringString::construct(&raw mut (*this).used);
        MapStringBasicStringString::construct(&raw mut (*this).files);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapStringBasicStringString::destroy_10(&raw mut (*this).files);
        SetStringString::destroy_6(&raw mut (*this).used);
        MapStringBasicStringExternMacro::destroy_2(&raw mut (*this).extern_macro_names);
        MapStringBasicStringString::destroy_10(&raw mut (*this).functions);
        MapStringBasicStringString::destroy_10(&raw mut (*this).constants);
    }
}

impl Construct for RustBorder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RustBorder::construct(this) }
}

impl Destroy<(), (), (), 0, 0, 0> for RustBorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RustBorder::destroy(this) }
}

impl rt::Destroy for RustBorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustBorder) { RustBorder::destroy(this) }
}

pub static INDENT: rt::Const<*const i8> = rt::Const::new(c"    ".as_ptr());

pub unsafe fn join(ret: *mut basic_string<i8>, items: *const VectorStringAllocator) {
    rt::local!(s, basic_stringstream);
    basic_stringstream::construct(s);
    let _s = rt::guard(s);
    print_comma_separated_list_string(
        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        items,
    );
    basic_stringstream::str(ret, s);
}

/// The kinds of constexpr values in Rust.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConstexprKind {
    Integer,
    /// without a size: IntegerLiteral
    Literal,
    Bool,
    Float,
    String,
}

pub unsafe fn kind_of(type_: *const Type) -> ConstexprKind {
    rt::local!(name, basic_string<i8>);
    rt::ok!(((**(type_ as *const *const TypeVtable)).get_constexpr_generated_type_name)(name, type_));
    let _name = rt::guard(name);
    if eq_str(name, c"bool".as_ptr()) {
        return ConstexprKind::Bool;
    }
    if eq_str(name, c"IntegerLiteral".as_ptr()) {
        return ConstexprKind::Literal;
    }
    if eq_str(name, c"double".as_ptr()) || eq_str(name, c"float".as_ptr()) {
        return ConstexprKind::Float;
    }
    if eq_str(name, c"const char*".as_ptr()) {
        return ConstexprKind::String;
    }
    ConstexprKind::Integer
}

pub unsafe fn match_lazy(type_: *const Type) -> optional<*const Type> {
    Type::match_unary_generic(type_, rt::ok!(TypeOracle::get_lazy_generic()))
}

/// The parts of `A, B<C, D>`.
pub unsafe fn split_types(ret: *mut VectorStringAllocator, list: *const basic_string<i8>) {
    VectorStringAllocator::construct_from_string(ret, 1);
    let _parts = rt::guard(ret);
    let mut depth: i32 = 0;
    for c in rt::values(<basic_string<i8>>::begin_const(list).__i, <basic_string<i8>>::end_const(list).__i) {
        if c as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b',' && depth == 0 {
            VectorStringAllocator::emplace_back_string_basic_string(ret);
        } else if c as u8 != b' ' || !<basic_string<i8>>::empty(VectorStringAllocator::back(ret)) {
            <basic_string<i8>>::add_assign_i8(VectorStringAllocator::back(ret), c);
        }
    }
    core::mem::forget(_parts);
}

/// C++'s PhiMachineRepresentationOf<T>, without the `k`.
pub unsafe fn representation_of(ret: *mut basic_string<i8>, type_: *const basic_string<i8>) {
    if <basic_string<i8>>::starts_with_str(type_, c"Weak<".as_ptr()) {
        <basic_string<i8>>::construct_with_s(ret, c"Tagged".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if <basic_string<i8>>::starts_with_str(type_, c"Union<".as_ptr()) {
        {
            rt::local!(range, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                split_types(range, {
                    <basic_string<i8>>::substr(t.p(), type_, 6, <basic_string<i8>>::size(type_).wrapping_sub(7));
                    t.live()
                });
            }
            let _range = rt::guard(range);
            for part in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                if {
                    rt::temp!(t, basic_string<i8>);
                    !eq_str(
                        {
                            representation_of(t.p(), part);
                            t.live()
                        },
                        c"TaggedPointer".as_ptr(),
                    )
                } {
                    <basic_string<i8>>::construct_with_s(ret, c"Tagged".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
            }
        }
        <basic_string<i8>>::construct_with_s(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    for at_2 in rt::each_in(REPRESENTATION_OF_REPRESENTATIONS.p()) {
        let parts = at_2;
        let name = &raw const (*parts).first;
        let representation = &raw const (*parts).second;
        if eq(*name, <basic_string<i8>>::to_string_view(type_)) {
            <basic_string<i8>>::construct_with_s(ret, *representation, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    // All others are heap objects.
    <basic_string<i8>>::construct_with_s(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
}

pub static REPRESENTATION_OF_REPRESENTATIONS: rt::Const<[PairStringViewBasicStringViewStr; 31]> = rt::Const::new([
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BInt".as_ptr(),
            __size: 4,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BoolT".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"BuiltinPtr".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        second: c"TaggedSigned".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"CppHeapPointerT".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ExternalPointerT".as_ptr(),
            __size: 16,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float16RawBitsT".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float32T".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"Float32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float64T".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"Float64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"I8x16T".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Simd128".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int16T".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int32T".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int64T".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Int8T".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"IntPtrT".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"JSAny".as_ptr(),
            __size: 5,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"JSDispatchHandleT".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"JSPrimitive".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"MaybeObject".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Number".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Numeric".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Object".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Tagged".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"RawPtrT".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Simd128T".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"Simd128".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Smi".as_ptr(),
            __size: 3,
            _of: std::marker::PhantomData,
        },
        second: c"TaggedSigned".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"TaggedIndex".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"TrustedPointerT".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint16T".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint32T".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint64T".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Uint8T".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"Word32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"UintPtrT".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"Word64".as_ptr(),
    },
]);

pub unsafe fn representation_of_type(ret: *mut basic_string<i8>, type_: *const Type) {
    {
        rt::temp!(t, basic_string<i8>);
        representation_of(ret, {
            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
            t.live()
        });
    }
}

pub unsafe fn phi(ret: *mut basic_string<i8>, representation: *const basic_string<i8>, node: *const basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_move(
                    t_3.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"phi(Rep::".as_ptr(), representation);
                                t.live()
                            },
                            c", &raw mut ".as_ptr(),
                        );
                        t_2.live()
                    },
                    node,
                );
                t_3.live()
            },
            c")".as_ptr(),
        );
    }
}

/// A name from the text of a C++ expression or type.
pub unsafe fn name_for(ret: *mut basic_string<i8>, cpp: *const basic_string<i8>) {
    <basic_string<i8>>::construct(ret);
    let _name = rt::guard(ret);
    for c in rt::values(<basic_string<i8>>::begin_const(cpp).__i, <basic_string<i8>>::end_const(cpp).__i) {
        if isalnum(c as u8 as i32) != 0 || c as u8 == b'_' {
            <basic_string<i8>>::add_assign_i8(ret, c);
        } else if c as u8 == b'-' {
            <basic_string<i8>>::add_assign_2(ret, c"minus_".as_ptr());
        } else if !<basic_string<i8>>::empty(ret) && *<basic_string<i8>>::back(ret) as u8 != b'_' {
            <basic_string<i8>>::add_assign_i8(ret, b'_' as i8);
        }
    }
    while !<basic_string<i8>>::empty(ret) && *<basic_string<i8>>::back(ret) as u8 == b'_' {
        <basic_string<i8>>::pop_back(ret);
    }
    core::mem::forget(_name);
}

/// The nodes of a parameter `name`, which has a name for each field if it is a
/// struct.
pub unsafe fn field_names(ret: *mut VectorStringAllocator, type_: *const Type, name: *const basic_string<i8>) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                ret,
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_copy(a, name);
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 1,
                },
            );
        }
        return;
    }
    *ret = VectorStringAllocator::new();
    let _names = rt::guard(ret);
    let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
        &raw mut struct_type
    ) as *const AggregateType));
    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
        {
            rt::local!(range_2, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::ok!(field_names(range_2, (*field).name_and_type.type_, {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), name, c"_".as_ptr());
                            t.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for it in rt::each(VectorStringAllocator::begin(range_2).__i, VectorStringAllocator::end(range_2).__i) {
                VectorStringAllocator::push_back_move_move_8(ret, it);
            }
        }
    }
    core::mem::forget(_names);
}

pub unsafe fn parameters_of(
    ret: *mut VectorStringPairAllocatorString,
    signature: *const Signature,
    parameter_names: *const VectorIdentifier_2,
) {
    {
        rt::temp!(t, [PairStringBasicStringConstStringBasicStringConst; 1]);
        VectorStringPairAllocatorString::construct_from_initializer_list_string_pair(
            ret,
            initializer_list::<PairStringBasicStringConstStringBasicStringConst> {
                __begin: {
                    let a = t.p() as *mut PairStringBasicStringConstStringBasicStringConst;
                    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<7, 24>(
                        a,
                        rt::literal(b"state_\0"),
                        rt::literal(b"*mut CodeAssemblerState\0"),
                    );
                    t.live()
                } as *const PairStringBasicStringConstStringBasicStringConst,
                __size: 1,
            },
        );
    }
    let _parameters = rt::guard(ret);
    let mut i: usize = 0;
    while i < VectorTypePtrAllocator::size(Signature::types(signature)) {
        {
            let type_ = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut name, c"p_".as_ptr(), {
                    if i < VectorIdentifier_2::size(parameter_names) {
                        <basic_string<i8>>::construct_copy(
                            t.p(),
                            &raw const (**VectorIdentifier_2::index_const(parameter_names, i)).value,
                        );
                    } else {
                        to_string_usize(t.p(), i);
                    }
                    t.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            {
                rt::local!(range, VectorStringAllocator);
                rt::ok!(field_names(range, type_, &raw const name));
                let _range = rt::guard(range);
                for it in rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, PairStringBasicStringConstStringBasicStringConst);
                        VectorStringPairAllocatorString::push_back_move_move_8(ret, {
                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_4::<
                                *mut basic_string<i8>,
                                *mut basic_string<i8>,
                            >(t_2.p(), it, {
                                rt::ok!(RustBorder::type_name(t.p(), type_));
                                t.live()
                            });
                            t_2.live()
                        });
                    }
                }
            }
        }
        i += 1;
    }
    for label in rt::each(
        VectorLabelDeclaration::begin_const(&raw const (*signature).labels).__i,
        VectorLabelDeclaration::end_const(&raw const (*signature).labels).__i,
    ) {
        let mut name = rt::room!(basic_string<i8>);
        add_str(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name = rt::guard(&raw mut name);
        {
            rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
            VectorStringPairAllocatorString::push_back_move_move_8(ret, {
                PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_string::<
                    *const basic_string<i8>,
                    24,
                >(t.p(), &raw const name, rt::literal(b"*mut CodeAssemblerLabel\0"));
                t.live()
            });
        }
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(&raw const (*label).types) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, PairStringBasicStringConstStringBasicStringConst);
                VectorStringPairAllocatorString::push_back_move_move_8(ret, {
                    PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_string::<
                        *mut basic_string<i8>,
                        27,
                    >(
                        t_4.p(),
                        {
                            add_move_move(
                                t_3.p(),
                                {
                                    add_str_string(t.p(), &raw const name, c"_parameter_".as_ptr());
                                    t.live()
                                },
                                {
                                    to_string_usize(t_2.p(), i);
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        },
                        rt::literal(b"*mut CodeAssemblerVariable\0"),
                    );
                    t_4.live()
                });
            }
            i += 1;
        }
    }
    core::mem::forget(_parameters);
}

/// `pub unsafe fn name(..) -> .. {`
pub unsafe fn write_function_head(
    out: *mut basic_ostream,
    name: *const basic_string<i8>,
    parameters: *const VectorStringPairAllocatorString,
    return_type: *const Type,
) {
    print_str(print_string(print_str(out, c"pub unsafe fn ".as_ptr()), name), c"(".as_ptr());
    print_comma_separated_list_list::<PairStringBasicStringConstStringBasicStringConst, WriteFunctionHeadClosure>(
        out,
        parameters,
        &mut WriteFunctionHeadClosure { _empty: 0 },
    );
    print_str(out, c")".as_ptr());
    if !Type::is_void_or_never(return_type) {
        let count: usize = rt::ok!(lowered_slot_count(return_type));
        if ((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type) || count == 1 {
            {
                rt::temp!(t, basic_string<i8>);
                print_string(print_str(out, c" -> ".as_ptr()), {
                    rt::ok!(RustBorder::type_name(t.p(), return_type));
                    t.live()
                });
            }
        } else if count > 1 {
            print_str(basic_ostream::shl_usize(print_str(out, c" -> [Node; ".as_ptr()), count), c"]".as_ptr());
        }
    }
    print_str(out, c" {\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteFunctionHeadClosure {
    pub _empty: u8,
}

impl WriteFunctionHeadClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut basic_string<i8>,
        this: *const Self,
        it: *const PairStringBasicStringConstStringBasicStringConst,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            add_move(
                ret,
                {
                    add_str_string(t.p(), &raw const (*it).first, c": ".as_ptr());
                    t.live()
                },
                &raw const (*it).second,
            );
        }
    }
}

/// The value that a function returns.
pub unsafe fn write_result(
    out: *mut basic_ostream,
    result: *const VisitResult,
    values: *const Stack<basic_string<i8>>,
) {
    if !VisitResult::is_on_stack(result) {
        print_str(print_string(print_str(out, *INDENT.p()), VisitResult::constexpr_value(result)), c"\n".as_ptr());
        return;
    }
    rt::scoped!(VectorStringAllocator, nodes = VectorStringAllocator::new());
    let mut i: BottomOffset = (*VisitResult::stack_range(result)).begin();
    while i.lt((*VisitResult::stack_range(result)).end()) {
        VectorStringAllocator::push_back_string_basic_string(
            &raw mut nodes,
            Stack::<basic_string<i8>>::peek(values, i),
        );
        BottomOffset::inc(&raw mut i);
    }
    if VectorStringAllocator::size(&raw const nodes) == 1 {
        print_str(
            print_string(print_str(out, *INDENT.p()), VectorStringAllocator::index(&raw mut nodes, 0)),
            c"\n".as_ptr(),
        );
    } else if !VectorStringAllocator::empty(&raw const nodes) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(print_str(out, *INDENT.p()), c"[".as_ptr()), {
                    join(t.p(), &raw const nodes);
                    t.live()
                }),
                c"]\n".as_ptr(),
            );
        }
    }
}

/// A name for a constant that C++ knows by the expression `cpp`. It must not be
/// a name that this expression, or another one, uses itself.
pub unsafe fn name_of_constant(ret: *mut basic_string<i8>, cpp: *const basic_string<i8>) {
    rt::local!(cast, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(cast, c"static_cast<".as_ptr(), rt::zeroed!(allocator<i8>));
    let _k_cast = rt::guard(cast);
    rt::local!(text, basic_string<i8>);
    <basic_string<i8>>::construct_copy(text, cpp);
    let _text = rt::guard(text);
    if <basic_string<i8>>::starts_with(text, <basic_string<i8>>::to_string_view(cast)) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(text, {
                <basic_string<i8>>::substr(t.p(), text, <basic_string<i8>>::size(cast), usize::MAX);
                t.live()
            });
        }
    }
    rt::local!(name, basic_string<i8>);
    name_for(name, text);
    let _name = rt::guard(name);
    if string::eq(name, cpp) {
        add_str_string(ret, name, c"_".as_ptr());
        return;
    }
    if isdigit(*<basic_string<i8>>::index(name, 0) as u8 as i32) != 0 {
        add_str(ret, c"constant_".as_ptr(), name);
    } else {
        <basic_string<i8>>::construct_copy(ret, name);
    }
}

impl RustGenerator {
    // ---------------------------------------------------------------------------
    // Functions.

    /// One function each.
    pub unsafe fn emit_constant(
        out: *mut basic_ostream,
        constant: *const NamespaceConstant,
        cfg: *const ControlFlowGraph,
        result: *const VisitResult,
    ) {
        {
            rt::temp!(t, Signature);
            rt::temp!(t_2, VectorIdentifier_2);
            rt::temp!(t_3, VectorStringPairAllocatorString);
            rt::ok!(write_function_head(
                out,
                NamespaceConstant::external_name(constant),
                {
                    rt::ok!(parameters_of(
                        t_3.p(),
                        {
                            *t.p() = rt::zeroed!(Signature);
                            Signature::construct(t.p());
                            t.live()
                        },
                        {
                            *t_2.p() = VectorIdentifier_2::new();
                            t_2.live()
                        }
                    ));
                    t_3.live()
                },
                Value::type_(constant as *const Value)
            ));
        }
        print_str(print_str(out, *INDENT.p()), c"let ca_ = Assembler::of_constant(state_);\n".as_ptr());
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<basic_string<i8>>);
            rt::temp!(t_3, OptionalStringStack);
            write_result(
                out,
                result,
                OptionalStringStack::deref_mut_6({
                    rt::ok!(Self::emit_graph(
                        t_3.p(),
                        {
                            Self::construct(
                                t.p(),
                                cfg,
                                out,
                                optional::<BuiltinKind>::from_nullopt_t_builtin_kind(NULLOPT),
                            );
                            t.live()
                        },
                        {
                            *t_2.p() = Stack::<basic_string<i8>>::new();
                            t_2.live()
                        }
                    ));
                    t_3.live()
                }),
            );
        }
        print_str(out, c"}\n\n".as_ptr());
    }

    /// `cpp_parameters`: where C++ has a struct `p_x` with a field `y`, Rust has a
    /// node `p_x_y`.
    pub unsafe fn emit_macro(
        out: *mut basic_ostream,
        macro_: *const Macro,
        cfg: *const ControlFlowGraph,
        cpp_parameters: *const Stack<basic_string<i8>>,
        result: *const VisitResult,
    ) {
        rt::local!(parameters, VectorStringPairAllocatorString);
        rt::ok!(parameters_of(
            parameters,
            Callable::signature(macro_ as *const Callable),
            Callable::parameter_names(macro_ as *const Callable)
        ));
        let _parameters = rt::guard(parameters);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        rt::ok!(write_function_head(out, Callable::external_name(macro_ as *const Callable), parameters, return_type));
        print_str(print_str(out, *INDENT.p()), c"let ca_ = Assembler::of_macro(state_);\n".as_ptr());
        rt::scoped!(Stack<basic_string<i8>>, nodes = Stack::<basic_string<i8>>::new());
        for at_1 in rt::each(
            Stack::<basic_string<i8>>::begin_const(cpp_parameters),
            Stack::<basic_string<i8>>::end_const(cpp_parameters),
        ) {
            rt::local!(name, basic_string<i8>);
            <basic_string<i8>>::construct_copy(name, at_1);
            let _name = rt::guard(name);
            replace(<basic_string<i8>>::begin(name), <basic_string<i8>>::end(name), &(b'.' as i8), &(b'_' as i8));
            {
                rt::temp!(t, basic_string<i8>);
                Stack::<basic_string<i8>>::push(&raw mut nodes, {
                    <basic_string<i8>>::construct_move(t.p(), name);
                    t.live()
                });
            }
        }
        rt::local!(values, OptionalStringStack);
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<basic_string<i8>>);
            rt::ok!(Self::emit_graph(
                values,
                {
                    Self::construct(t.p(), cfg, out, optional::<BuiltinKind>::from_nullopt_t_builtin_kind(NULLOPT));
                    t.live()
                },
                {
                    *t_2.p() = Stack::<basic_string<i8>>::new_move(&raw mut nodes);
                    t_2.live()
                }
            ));
        }
        let _values = rt::guard(values);
        if !result.is_null() {
            write_result(out, result, OptionalStringStack::deref(values));
        }
        print_str(out, c"}\n\n".as_ptr());
        let torque_macro: *const TorqueMacro = TorqueMacro::dynamic_cast_2(macro_ as *const Declarable);
        if result.is_null()
            || torque_macro.is_null()
            || !TorqueMacro::is_exported_to_csa(torque_macro)
            || ((**(return_type as *const *const TypeVtable)).is_constexpr)(return_type)
            || rt::ok!(lowered_slot_count(return_type)) == 1
        {
            return;
        }
        // C++ can call this one. It can't return an array.
        {
            rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
            VectorStringPairAllocatorString::push_back_move_move_8(parameters, {
                PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<3, 10>(
                    t.p(),
                    rt::literal(b"to\0"),
                    rt::literal(b"*mut Node\0"),
                );
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(write_function_head(
                out,
                {
                    add_str_string(t.p(), Callable::external_name(macro_ as *const Callable), c"_to".as_ptr());
                    t.live()
                },
                parameters,
                rt::ok!(TypeOracle::get_void_type())
            ));
        }
        rt::scoped!(VectorStringAllocator, arguments = VectorStringAllocator::new());
        for it in rt::each(
            VectorStringPairAllocatorString::begin(parameters).__i,
            VectorStringPairAllocatorString::end(parameters).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string(&raw mut arguments, &raw const (*it).first);
        }
        VectorStringAllocator::pop_back_2(&raw mut arguments);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(print_str(out, *INDENT.p()), c"set_nodes(to, ".as_ptr()),
                            Callable::external_name(macro_ as *const Callable),
                        ),
                        c"(".as_ptr(),
                    ),
                    {
                        join(t.p(), &raw const arguments);
                        t.live()
                    },
                ),
                c"));\n}\n\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_builtin(out: *mut basic_ostream, builtin: *const Builtin, cfg: *const ControlFlowGraph) {
        let name: *const basic_string<i8> = Callable::external_name(builtin as *const Callable);
        let signature: *const Signature = Callable::signature(builtin as *const Callable);
        let position: SourcePosition =
            if SourcePosition::is_valid(&Declarable::identifier_position(builtin as *const Declarable)) {
                Declarable::identifier_position(builtin as *const Declarable)
            } else {
                Declarable::position(builtin as *const Declarable)
            };
        // The list of all builtins finds it there by its name.
        print_str(out, c"impl Generate { ".as_ptr());
        {
            rt::temp!(t, Signature);
            rt::temp!(t_2, VectorIdentifier_2);
            rt::temp!(t_3, VectorStringPairAllocatorString);
            rt::ok!(write_function_head(
                out,
                name,
                {
                    rt::ok!(parameters_of(
                        t_3.p(),
                        {
                            *t.p() = rt::zeroed!(Signature);
                            Signature::construct(t.p());
                            t.live()
                        },
                        {
                            *t_2.p() = VectorIdentifier_2::new();
                            t_2.live()
                        }
                    ));
                    t_3.live()
                },
                rt::ok!(TypeOracle::get_void_type())
            ));
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(
                                            print_str(
                                                print_str(out, *INDENT.p()),
                                                c"let ca_ = Assembler::of_builtin(state_, ".as_ptr(),
                                            ),
                                            {
                                                RustBorder::builtin_id(
                                                    t.p(),
                                                    Callable::external_name(builtin as *const Callable),
                                                );
                                                t.live()
                                            },
                                        ),
                                        c", ".as_ptr(),
                                    ),
                                    {
                                        RustBorder::string_literal(t_3.p(), {
                                            string_literal_quote(t_2.p(), name);
                                            t_2.live()
                                        });
                                        t_3.live()
                                    },
                                ),
                                c", ".as_ptr(),
                            ),
                            {
                                RustBorder::string_literal(t_5.p(), {
                                    string_literal_quote(t_4.p(), SourceFileMap::path_from_v8_root(position.source));
                                    t_4.live()
                                });
                                t_5.live()
                            },
                        ),
                        c", ".as_ptr(),
                    ),
                    position.start.line.wrapping_add(1),
                ),
                c");\n".as_ptr(),
            );
        }
        rt::scoped!(Stack<basic_string<i8>>, parameters = Stack::<basic_string<i8>>::new());
        if Builtin::is_var_args_java_script(builtin) {
            print_str(print_str(out, *INDENT.p()), c"let arguments = ca_.arguments();\n".as_ptr());
            {
                let mut t = rt::room!([*const i8; 4]);
                *(&raw mut t as *mut *const i8) = c"frame".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"base".as_ptr();
                *(&raw mut t as *mut *const i8).add(2) = c"length".as_ptr();
                *(&raw mut t as *mut *const i8).add(3) = c"actual_count".as_ptr();
                let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 4 };
                for field in rt::values(range.begin(), range.end()) {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        Stack::<basic_string<i8>>::push(&raw mut parameters, {
                            add_move_str(
                                t_3.p(),
                                {
                                    <basic_string<i8>>::construct_with_s(
                                        t_2.p(),
                                        c"arguments.".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_2.live()
                                },
                                field,
                            );
                            t_3.live()
                        });
                    }
                }
            }
        }
        // Parameters have an index in their order, and the context comes last. In
        // JavaScript's calling convention, the first one is the receiver.
        let mut next = if Builtin::is_stub(builtin) { 0i32 } else { 1i32 } as usize;
        let mut i: usize = 0;
        while i < VectorIdentifier_2::size(&raw const (*signature).parameter_names) {
            {
                let parameter =
                    &raw const (**VectorIdentifier_2::index_const(&raw const (*signature).parameter_names, i)).value;
                let is_implicit = i < (*signature).implicit_count;
                rt::local!(value, basic_string<i8>);
                <basic_string<i8>>::construct(value);
                let _value = rt::guard(value);
                if Builtin::has_custom_interface_descriptor(builtin) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_6, basic_string<i8>);
                        rt::temp!(t_7, basic_string<i8>);
                        <basic_string<i8>>::assign_move(value, {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_str_move(t_6.p(), c"ca_.parameter(".as_ptr(), {
                                        rt::ok!(RustBorder::enumerator(t_5.p(), {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_2.p(),
                                                        {
                                                            add_str(t.p(), c"Builtin_".as_ptr(), name);
                                                            t.live()
                                                        },
                                                        c"_InterfaceDescriptor::k".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    camelify_string(t_3.p(), parameter);
                                                    t_3.live()
                                                },
                                            );
                                            t_4.live()
                                        }));
                                        t_5.live()
                                    });
                                    t_6.live()
                                },
                                c")".as_ptr(),
                            );
                            t_7.live()
                        });
                    }
                } else if Builtin::is_stub(builtin) {
                    let index: usize = if eq_str(parameter, c"context".as_ptr()) {
                        VectorIdentifier_2::size(&raw const (*signature).parameter_names).wrapping_sub(1)
                    } else {
                        let v = next;
                        next = v.wrapping_add(1);
                        v
                    };
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::assign_move(value, {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_2.p(), c"ca_.parameter(".as_ptr(), {
                                        to_string_usize(t.p(), index);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c")".as_ptr(),
                            );
                            t_3.live()
                        });
                    }
                } else if is_implicit && eq_str(parameter, c"context".as_ptr()) {
                    <basic_string<i8>>::assign_str_2(value, c"ca_.js_context()".as_ptr());
                } else if is_implicit && eq_str(parameter, c"newTarget".as_ptr()) {
                    <basic_string<i8>>::assign_str_2(value, c"ca_.js_new_target()".as_ptr());
                } else if is_implicit && eq_str(parameter, c"target".as_ptr()) {
                    <basic_string<i8>>::assign_str_2(value, c"ca_.js_target()".as_ptr());
                } else if is_implicit {
                    <basic_string<i8>>::assign_str_2(
                        value,
                        if Builtin::is_var_args_java_script(builtin) {
                            c"arguments.receiver()".as_ptr()
                        } else {
                            c"ca_.js_receiver()".as_ptr()
                        },
                    );
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        <basic_string<i8>>::assign_move(value, {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_2.p(), c"ca_.parameter(".as_ptr(), {
                                        to_string_usize(t.p(), next);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c")".as_ptr(),
                            );
                            t_3.live()
                        });
                    }
                    next = next.wrapping_add(1);
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(&raw mut parameters, {
                        add_str_move(t_2.p(), c"parameter".as_ptr(), {
                            to_string_usize(t.p(), i);
                            t.live()
                        });
                        t_2.live()
                    });
                }
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(print_str(out, *INDENT.p()), c"let ".as_ptr()),
                                        Stack::<basic_string<i8>>::top(&raw const parameters),
                                    ),
                                    c" = ".as_ptr(),
                                ),
                                value,
                            ),
                            c"; // ".as_ptr(),
                        ),
                        parameter,
                    ),
                    c"\n".as_ptr(),
                );
            }
            i += 1;
        }
        if {
            rt::temp!(t, OptionalStringBasicString);
            OptionalStringBasicString::to_bool({
                Builtin::use_counter_name(t.p(), builtin);
                t.live()
            })
        } {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, OptionalStringBasicString);
                rt::temp!(t_4, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(print_str(out, *INDENT.p()), c"ca_.call_runtime(".as_ptr()), {
                                rt::ok!(RustBorder::enumerator(t_2.p(), {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Runtime::kIncrementUseCounter".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                }));
                                t_2.live()
                            }),
                            c", &[parameter0, ca_.smi_constant(".as_ptr(),
                        ),
                        {
                            rt::ok!(RustBorder::enumerator(
                                t_4.p(),
                                OptionalStringBasicString::deref_mut_6({
                                    Builtin::use_counter_name(t_3.p(), builtin);
                                    t_3.live()
                                })
                            ));
                            t_4.live()
                        },
                    ),
                    c")]);\n".as_ptr(),
                );
            }
        }
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<basic_string<i8>>);
            rt::temp!(t_3, OptionalStringStack);
            rt::ok!(Self::emit_graph(
                t_3.p(),
                {
                    Self::construct(t.p(), cfg, out, optional::<BuiltinKind>::from_v(Builtin::kind(builtin)));
                    t.live()
                },
                {
                    *t_2.p() = Stack::<basic_string<i8>>::new_move(&raw mut parameters);
                    t_2.live()
                }
            ));
            t_3.live();
        }
        print_str(out, c"} }\n\n".as_ptr());
    }

    pub unsafe fn macro_name(ret: *mut basic_string<i8>, macro_: *const Macro) {
        let extern_macro: *const ExternMacro = ExternMacro::dynamic_cast_2(macro_ as *const Declarable);
        if !extern_macro.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(ret, c"border::".as_ptr(), {
                    rt::ok!(RustBorder::extern_macro_name(t.p(), extern_macro));
                    t.live()
                });
            }
            return;
        }
        <basic_string<i8>>::construct_copy(ret, Callable::external_name(macro_ as *const Callable));
    }

    // ---------------------------------------------------------------------------
    // The graph of a function.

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
        // How many phis each block has, and D, if it is deferred.
        rt::scoped!(VectorStringAllocator, names = VectorStringAllocator::new());
        rt::scoped!(VectorStringAllocator, kinds = VectorStringAllocator::new());
        let range: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks((*this).base.cfg);
        let mut begin: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::begin_const(range);
        let end: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::end_const(range);
        while !eq_wrap_iter_wrap_iter::<*mut Block>(begin, end) {
            'next: {
                let block = *begin.deref() as *const Block;
                if Block::is_dead(block) {
                    break 'next;
                }
                let mut phis: usize = 0;
                let mut i = BottomOffset { offset: 0 };
                while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
                    if DefinitionLocation::is_phi_from_block(
                        Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i),
                        block,
                    ) {
                        phis = phis.wrapping_add(1);
                    }
                    BottomOffset::inc(&raw mut i);
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut names, {
                        TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                        t.live()
                    });
                }
                rt::local!(count, basic_string<i8>);
                to_string_usize(count, phis);
                let _count = rt::guard(count);
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_string_basic_string(&raw mut kinds, {
                        if !Block::is_deferred(block) {
                            <basic_string<i8>>::construct_copy(t.p(), count);
                        } else if phis == 0 {
                            <basic_string<i8>>::construct_with_s(t.p(), c"D".as_ptr(), rt::zeroed!(allocator<i8>));
                        } else {
                            add_str(t.p(), c"D | ".as_ptr(), count);
                        }
                        t.live()
                    });
                }
            }
            __wrap_iter::<*const *mut Block>::inc(&raw mut begin);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(Self::line(this), c"let [".as_ptr()), {
                            join(t.p(), &raw const names);
                            t.live()
                        }),
                        c"] = ca_.blocks([".as_ptr(),
                    ),
                    {
                        join(t_2.p(), &raw const kinds);
                        t_2.live()
                    },
                ),
                c"]);\n".as_ptr(),
            );
        }
        Self::emit_instruction_goto_instruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg))).0,
            parameters,
        );
        let range_2: *const VectorBlockPtrAllocator_2 = ControlFlowGraph::blocks((*this).base.cfg);
        let mut begin_2: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::begin_const(range_2);
        let end_2: __wrap_iter<*const *mut Block> = VectorBlockPtrAllocator_2::end_const(range_2);
        while !eq_wrap_iter_wrap_iter::<*mut Block>(begin_2, end_2) {
            'next: {
                let block = *begin_2.deref() as *const Block;
                if ControlFlowGraph::end((*this).base.cfg).to_bool()
                    && *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end((*this).base.cfg))
                        as *const Block
                        == block
                {
                    break 'next;
                }
                if Block::is_dead(block) {
                    break 'next;
                }
                rt::ok!(Self::emit_block_with_declarations(this, block, std::ptr::null_mut::<OptionalStringStack>()));
            }
            __wrap_iter::<*const *mut Block>::inc(&raw mut begin_2);
        }
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            *ret = OptionalStringStack::new();
            let _values = rt::guard(ret);
            rt::ok!(Self::emit_block_with_declarations(
                this,
                *optional::<*mut Block>::deref_mut_3(&mut ControlFlowGraph::end((*this).base.cfg)),
                ret
            ));
            core::mem::forget(_values);
            return;
        }
        *ret = OptionalStringStack::from_nullopt_t(NULLOPT);
    }

    /// The declarations of a block come before it, since later blocks use its nodes.
    /// `values`: this is the last block, which is always used, and these are its
    /// values.
    pub unsafe fn emit_block_with_declarations(this: *mut Self, block: *const Block, values: *mut OptionalStringStack) {
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        rt::local!(code, basic_stringstream);
        basic_stringstream::construct(code);
        let _code = rt::guard(code);
        let old_out = (*this).base.out;
        (*this).base.out = (code as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream;
        if !values.is_null() {
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                OptionalStringStack::assign_v_move(values, {
                    rt::ok!(Self::emit_block(t.p(), this, block, /* is_last= */ true));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, Stack<basic_string<i8>>);
                rt::ok!(Self::emit_block(t.p(), this, block, /* is_last= */ false));
                t.live();
            }
            <basic_string<i8>>::assign_str_2(&raw mut (*this).indent, *INDENT.p());
            print_str(Self::line(this), c"}\n".as_ptr());
        }
        (*this).base.out = old_out;
        if VectorStringAllocator::size(&raw const (*this).nodes) == 1 {
            print_str(
                print_string(
                    print_str(Self::line(this), c"let mut ".as_ptr()),
                    VectorStringAllocator::index(&raw mut (*this).nodes, 0),
                ),
                c" = NONE;\n".as_ptr(),
            );
        } else if !VectorStringAllocator::empty(&raw const (*this).nodes) {
            print_str(Self::line(this), c"let [".as_ptr());
            print_comma_separated_list_list::<basic_string<i8>, EmitBlockWithDeclarationsClosure>(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const (*this).nodes,
                &mut EmitBlockWithDeclarationsClosure { _empty: 0 },
            );
            print_str(
                basic_ostream::shl_usize(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"] = [NONE; ".as_ptr()),
                    VectorStringAllocator::size(&raw const (*this).nodes),
                ),
                c"];\n".as_ptr(),
            );
        }
        VectorStringAllocator::clear_7(&raw mut (*this).nodes);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_string(
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    basic_stringstream::str(t.p(), &raw const (*this).declarations);
                    t.live()
                }),
                {
                    basic_stringstream::str(t_2.p(), code);
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            basic_stringstream::str_with_s(&raw mut (*this).declarations, {
                <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitBlockWithDeclarationsClosure {
    pub _empty: u8,
}

impl EmitBlockWithDeclarationsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, it: *const basic_string<i8>) {
        add_str(ret, c"mut ".as_ptr(), it);
    }
}

impl Call<basic_string<i8>> for EmitBlockWithDeclarationsClosure {
    #[inline(always)]
    unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, it: *const basic_string<i8>) {
        EmitBlockWithDeclarationsClosure::call(ret, this, it)
    }
}

impl RustGenerator {
    pub unsafe fn emit_block(ret: *mut Stack<basic_string<i8>>, this: *mut Self, block: *const Block, is_last: bool) {
        *ret = Stack::<basic_string<i8>>::new();
        let _stack = rt::guard(ret);
        rt::scoped!(VectorStringAllocator, phis = VectorStringAllocator::new());
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
            let definition: *const DefinitionLocation =
                Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i);
            if DefinitionLocation::is_phi_from_block(definition, block) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(ret, {
                        Self::define_node(t.p(), this, definition);
                        t.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut phis, {
                        phi(
                            t_2.p(),
                            {
                                rt::ok!(representation_of_type(
                                    t.p(),
                                    *Stack::<*const Type>::peek(Block::input_types(block), i)
                                ));
                                t.live()
                            },
                            Stack::<basic_string<i8>>::top(ret),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, basic_string<i8>);
                    Stack::<basic_string<i8>>::push(ret, {
                        TorqueCodeGenerator::definition_to_variable(
                            t.p(),
                            this as *mut TorqueCodeGenerator,
                            definition,
                        );
                        t.live()
                    });
                }
            }
            BottomOffset::inc(&raw mut i);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_str(
                                        Self::line(this),
                                        if is_last { rt::EMPTY.as_ptr() } else { c"if ".as_ptr() },
                                    ),
                                    c"ca_.bind(".as_ptr(),
                                ),
                                {
                                    TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                                    t.live()
                                },
                            ),
                            c", &[".as_ptr(),
                        ),
                        {
                            join(t_2.p(), &raw const phis);
                            t_2.live()
                        },
                    ),
                    c"])".as_ptr(),
                ),
                if is_last { c";\n".as_ptr() } else { c" {\n".as_ptr() },
            );
        }
        if !is_last {
            <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        }
        let range: *const VectorInstruction = Block::instructions_const(block);
        for instruction in rt::each(VectorInstruction::begin_const(range).__i, VectorInstruction::end_const(range).__i)
        {
            rt::ok!(TorqueCodeGenerator::emit_instruction(this as *mut TorqueCodeGenerator, instruction, ret));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn emit_source_position(this: *mut Self, pos: SourcePosition, always_emit: bool) {
        if always_emit
            || !SourcePosition::compare_start_ignore_column(&raw const (*this).base.previous_position, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(print_str(Self::line(this), c"ca_.set_source_position(".as_ptr()), {
                                RustBorder::string_literal(t_3.p(), {
                                    string_literal_quote(t_2.p(), {
                                        SourceFileMap::absolute_path(t.p(), pos.source);
                                        t.live()
                                    });
                                    t_2.live()
                                });
                                t_3.live()
                            }),
                            c", ".as_ptr(),
                        ),
                        pos.start.line.wrapping_add(1),
                    ),
                    c");\n".as_ptr(),
                );
            }
            (*this).base.previous_position = pos;
        }
    }

    pub unsafe fn define_node(ret: *mut basic_string<i8>, this: *mut Self, location: *const DefinitionLocation) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(&raw mut (*this).nodes, {
                TorqueCodeGenerator::definition_to_variable(t.p(), this as *mut TorqueCodeGenerator, location);
                t.live()
            });
        }
        <basic_string<i8>>::construct_copy(ret, VectorStringAllocator::back(&raw mut (*this).nodes));
    }

    pub unsafe fn define_nodes<T: Copy>(
        ret: *mut VectorStringAllocator,
        this: *mut Self,
        instruction: *const T,
        count: usize,
    ) where
        T: GetValueDefinition,
    {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(ret, {
                    Self::define_node(t_2.p(), this, {
                        t = <T as GetValueDefinition>::get_value_definition(instruction, i);
                        &raw const t
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn assignment(ret: *mut basic_string<i8>, results: *const VectorStringAllocator) {
        if VectorStringAllocator::empty(results) {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if VectorStringAllocator::size(results) == 1 {
            add_str_string(ret, VectorStringAllocator::index_const(results, 0), c" = ".as_ptr());
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str_move(t_2.p(), c"[".as_ptr(), {
                        join(t.p(), results);
                        t.live()
                    });
                    t_2.live()
                },
                c"] = ".as_ptr(),
            );
        }
    }

    pub unsafe fn process_arguments(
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
                let mut nodes = rt::room!(VectorStringAllocator);
                Stack::<basic_string<i8>>::pop_many(&raw mut nodes, stack, rt::ok!(lowered_slot_count(type_)));
                let _nodes = rt::guard(&raw mut nodes);
                VectorStringAllocator::insert_with_last_string_ptr___wrap_iter_reverse_iterator(
                    ret,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::end(ret)),
                    VectorStringAllocator::rbegin(&raw mut nodes),
                    VectorStringAllocator::rend(&raw mut nodes),
                );
            }
            reverse_iterator::<__wrap_iter<*const *const Type>>::inc(&raw mut begin);
        }
        reverse_ptr___wrap_iter::<basic_string<i8>>(VectorStringAllocator::begin(ret), VectorStringAllocator::end(ret));
        core::mem::forget(_args);
    }

    pub unsafe fn macro_call(
        ret: *mut basic_string<i8>,
        macro_: *const Macro,
        arguments: *const VectorStringAllocator,
    ) {
        let mut call = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                &raw mut call,
                {
                    rt::ok!(Self::macro_name(t.p(), macro_));
                    t.live()
                },
                c"(state_".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        for argument in
            rt::each(VectorStringAllocator::begin_const(arguments).__i, VectorStringAllocator::end_const(arguments).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::add_assign(&raw mut call, {
                    add_str(t.p(), c", ".as_ptr(), argument);
                    t.live()
                });
            }
        }
        add_str_string(ret, &raw const call, c")".as_ptr());
    }

    /// A call of a macro, as a statement.
    pub unsafe fn emit_macro_call(
        this: *mut Self,
        macro_: *const Macro,
        arguments: *mut VectorStringAllocator,
        results: *const VectorStringAllocator,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            print_string(Self::line(this), {
                Self::assignment(t.p(), results);
                t.live()
            });
        }
        if VectorStringAllocator::size(results) > 1 && Declarable::is_extern_macro(macro_ as *const Declarable) {
            // C++ can't return an array.
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(arguments, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"to".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"nodes(|to| ".as_ptr()),
                        {
                            rt::ok!(Self::macro_call(t.p(), macro_, arguments));
                            t.live()
                        },
                    ),
                    c");\n".as_ptr(),
                );
            }
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        rt::ok!(Self::macro_call(t.p(), macro_, arguments));
                        t.live()
                    }),
                    c";\n".as_ptr(),
                );
            }
        }
    }

    /// The values that a jump gives to the phis of a block.
    pub unsafe fn phi_inputs(
        ret: *mut VectorStringAllocator,
        destination: *const Block,
        stack: *const Stack<basic_string<i8>>,
        more: *const VectorStringAllocator,
    ) {
        let definitions: *const Stack<DefinitionLocation> = Block::input_definitions(destination);
        *ret = VectorStringAllocator::new();
        let _inputs = rt::guard(ret);
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<DefinitionLocation>::above_top(definitions)) {
            'next: {
                if !DefinitionLocation::is_phi_from_block(
                    Stack::<DefinitionLocation>::peek(definitions, i),
                    destination,
                ) {
                    break 'next;
                }
                VectorStringAllocator::push_back_string_basic_string(
                    ret,
                    if i.lt(Stack::<basic_string<i8>>::above_top(stack)) {
                        Stack::<basic_string<i8>>::peek(stack, i)
                    } else {
                        VectorStringAllocator::index_const(
                            more,
                            i.offset.wrapping_sub(Stack::<basic_string<i8>>::size(stack)),
                        )
                    },
                );
            }
            BottomOffset::inc(&raw mut i);
        }
        core::mem::forget(_inputs);
    }

    pub unsafe fn emit_goto(
        this: *mut Self,
        destination: *const Block,
        stack: *const Stack<basic_string<i8>>,
        more: *const VectorStringAllocator,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(Self::line(this), c"ca_.goto(".as_ptr()), {
                            TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, destination);
                            t.live()
                        }),
                        c", &[".as_ptr(),
                    ),
                    {
                        join(t_2.p(), {
                            Self::phi_inputs(t_3.p(), destination, stack, more);
                            t_3.live()
                        });
                        t_2.live()
                    },
                ),
                c"]);\n".as_ptr(),
            );
        }
    }

    pub unsafe fn pre_callable_exception_preparation(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        catch_block: optional<*mut Block>,
    ) {
        if !catch_block.to_bool() {
            <basic_string<i8>>::construct_with_s(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        TorqueCodeGenerator::fresh_catch_name(ret, this as *mut TorqueCodeGenerator);
        let _catch_name = rt::guard(ret);
        print_str(
            print_string(print_str(Self::line(this), c"let ".as_ptr()), ret),
            c"__label = ca_.handler();\n".as_ptr(),
        );
        print_str(Self::line(this), c"{\n".as_ptr());
        <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        print_str(
            print_string(print_str(Self::line(this), c"let _handler = ca_.catch(".as_ptr()), ret),
            c"__label);\n".as_ptr(),
        );
        core::mem::forget(_catch_name);
    }

    pub unsafe fn post_callable_exception_preparation(
        this: *mut Self,
        catch_name: *const basic_string<i8>,
        return_type: *const Type,
        mut catch_block: optional<*mut Block>,
        stack: *const Stack<basic_string<i8>>,
        exception_object_definition: *const optional<DefinitionLocation>,
    ) {
        if !catch_block.to_bool() {
            return;
        }
        <basic_string<i8>>::resize(
            &raw mut (*this).indent,
            <basic_string<i8>>::size(&raw const (*this).indent).wrapping_sub(4),
        );
        print_str(Self::line(this), c"}\n".as_ptr());
        print_str(
            print_string(print_str(Self::line(this), c"if is_handler_used(".as_ptr()), catch_name),
            c"__label) {\n".as_ptr(),
        );
        <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        if !Type::is_never(return_type) {
            print_str(
                print_string(print_str(Self::line(this), c"let ".as_ptr()), catch_name),
                c"_skip = ca_.label();\n".as_ptr(),
            );
            print_str(
                print_string(print_str(Self::line(this), c"ca_.goto_label(".as_ptr()), catch_name),
                c"_skip);\n".as_ptr(),
            );
        }
        rt::local!(exception, basic_string<i8>);
        Self::define_node(exception, this, optional::<DefinitionLocation>::deref_2(exception_object_definition));
        let _exception = rt::guard(exception);
        print_str(
            print_string(
                print_str(print_string(Self::line(this), exception), c" = ca_.bind_handler(".as_ptr()),
                catch_name,
            ),
            c"__label);\n".as_ptr(),
        );
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            rt::temp!(t_2, VectorStringAllocator);
            Self::emit_goto(this, *optional::<*mut Block>::deref_mut(&raw mut catch_block), stack, {
                VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_copy(a, exception);
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                );
                t_2.live()
            });
        }
        if !Type::is_never(return_type) {
            print_str(
                print_string(print_str(Self::line(this), c"ca_.bind_label(".as_ptr()), catch_name),
                c"_skip);\n".as_ptr(),
            );
        }
        <basic_string<i8>>::resize(
            &raw mut (*this).indent,
            <basic_string<i8>>::size(&raw const (*this).indent).wrapping_sub(4),
        );
        print_str(Self::line(this), c"}\n".as_ptr());
    }

    // ---------------------------------------------------------------------------
    // One function for each instruction.

    pub unsafe fn emit_instruction(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_with_s(t.p(), c"NONE".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            TorqueCodeGenerator::set_definition_variable(
                this as *mut TorqueCodeGenerator,
                &PushUninitializedInstruction::get_value_definition(instruction),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"NONE".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut value = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut value,
                {
                    add_str_move(t_2.p(), c"ca_.smi_constant(".as_ptr(), {
                        RustBorder::builtin_id(t.p(), &raw const (*instruction).external_name);
                        t.live()
                    });
                    t_2.live()
                },
                c" as isize)".as_ptr(),
            );
        }
        let _value = rt::guard(&raw mut value);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const value);
                t.live()
            });
        }
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::get_value_definition(instruction),
            &raw const value,
        );
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<NamespaceConstantInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count(Value::type_((*instruction).constant as *const Value))),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<basic_string<i8>>::push_many(stack, &raw const results);
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_string(Self::line(this), {
                        Self::assignment(t.p(), &raw const results);
                        t.live()
                    }),
                    NamespaceConstant::external_name((*instruction).constant),
                ),
                c"(state_);\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).intrinsic as *const Callable);
        let parameter_types = &raw const (*signature).parameter_types.types;
        let return_type = (*signature).return_type;
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments(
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
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<CallIntrinsicInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count(return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<basic_string<i8>>::push_many(stack, &raw const results);
        {
            rt::temp!(t, basic_string<i8>);
            print_string(Self::line(this), {
                Self::assignment(t.p(), &raw const results);
                t.live()
            });
        }
        // CSAGenerator has checked the types.
        let name: *const basic_string<i8> = Callable::external_name((*instruction).intrinsic as *const Callable);
        if eq_str(name, c"%RawDownCast".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        if VectorStringAllocator::size(args) == 1 {
                            <basic_string<i8>>::construct_copy(t_3.p(), VectorStringAllocator::index_const(args, 0));
                        } else {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_2.p(), c"[".as_ptr(), {
                                        join(t.p(), args);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c"]".as_ptr(),
                            );
                        }
                        t_3.live()
                    }),
                    c";\n".as_ptr(),
                );
            }
        } else if eq_str(name, c"%GetClassMapConstant".as_ptr()) {
            let class_type: *const ClassType = ClassType::cast(*VectorTypePtrAllocator::index_const(
                &raw const (*instruction).specialization_types,
                0,
            ) as *const TypeBase);
            // As in CSAGenerator, a class that isn't the parameter of a TNode.
            let is_known: bool = {
                rt::temp!(t, basic_string<i8>);
                string::eq(AggregateType::name(class_type as *const AggregateType), {
                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), class_type as *const Type));
                    t.live()
                })
            };
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        RustBorder::typed_function(
                            t_3.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"GetClassMapConstant".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                if is_known {
                                    <basic_string<i8>>::construct_copy(
                                        t_2.p(),
                                        AggregateType::name(class_type as *const AggregateType),
                                    );
                                } else {
                                    <basic_string<i8>>::construct_with_s(
                                        t_2.p(),
                                        c"void".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c"(state_);\n".as_ptr(),
                );
            }
        } else if eq_str(name, c"%FromConstexpr".as_ptr()) {
            let mut kinds: [EmitInstructionStruct; 11] = [
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_smi_type()),
                    function: c"smi".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_number_type()),
                    function: c"number".as_ptr(),
                    constexpr_type: rt::ok!(TypeOracle::get_const_float64_type()),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_string_type()),
                    function: c"string".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int_ptr_type()),
                    function: c"int_ptr".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint_ptr_type()),
                    function: c"uint_ptr".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int32_type()),
                    function: c"int32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint8_type()),
                    function: c"uint32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint32_type()),
                    function: c"uint32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int64_type()),
                    function: c"int64".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint64_type()),
                    function: c"uint64".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_bool_type()),
                    function: c"bool".as_ptr(),
                    constexpr_type: rt::ok!(TypeOracle::get_constexpr_bool_type()),
                },
            ];
            for kind in rt::each_in(&raw mut kinds) {
                if !((**(return_type as *const *const TypeVtable)).is_subtype_of)(return_type, (*kind).type_) {
                    continue;
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    print_str(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        c"ca_.".as_ptr(),
                                    ),
                                    (*kind).function,
                                ),
                                c"_constant(".as_ptr(),
                            ),
                            {
                                if !(*kind).constexpr_type.is_null() {
                                    rt::ok!(RustBorder::convert(
                                        t.p(),
                                        (*kind).constexpr_type,
                                        *VectorTypePtrAllocator::index_const(parameter_types, 0),
                                        VectorStringAllocator::index_const(args, 0)
                                    ));
                                } else {
                                    <basic_string<i8>>::construct_copy(
                                        t.p(),
                                        VectorStringAllocator::index_const(args, 0),
                                    );
                                }
                                t.live()
                            },
                        ),
                        c");\n".as_ptr(),
                    );
                }
                return;
            }
            {
                report_error_5::<[i8; 45], Type>(
                    rt::literal(b"%FromConstexpr does not support return type \0"),
                    return_type,
                );
                return rt::nothing();
            };
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        add_str(t.p(), c"no built in intrinsic with name ".as_ptr(), name);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitInstructionStruct {
    pub type_: *const Type,
    pub function: *const i8,
    pub constexpr_type: *const Type,
}

impl RustGenerator {
    pub unsafe fn emit_instruction_call_csa_macro_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments(
                args,
                this,
                &raw const (*signature).parameter_types.types,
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
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<CallCsaMacroInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count((*signature).return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<basic_string<i8>>::push_many(stack, &raw const results);
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(Self::emit_macro_call(
            this,
            (*instruction).macro_,
            &mut rt::scoped(VectorStringAllocator::new_move(args)).0,
            &raw const results
        ));
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            (*signature).return_type,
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
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        let return_type = (*signature).return_type;
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments(
                args,
                this,
                &raw const (*signature).parameter_types.types,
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
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<CallCsaMacroAndBranchInstruction>(
            &raw mut results,
            this,
            instruction,
            if Type::is_never(return_type) { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        rt::scoped!(VectorStringAllocator, label_names = VectorStringAllocator::new());
        rt::scoped!(VectorStringVectorAllocator, label_values = VectorStringVectorAllocator::new());
        let labels = &raw const (*signature).labels;
        let mut i: usize = 0;
        while i < VectorLabelDeclaration::size(labels) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(&raw mut label_names, {
                    TorqueCodeGenerator::fresh_label_name(t.p(), this as *mut TorqueCodeGenerator);
                    t.live()
                });
            }
            VectorStringVectorAllocator::push_back_move_move_9(
                &raw mut label_values,
                &mut rt::scoped(VectorStringAllocator::new()).0,
            );
            VectorStringAllocator::push_back_string_basic_string(
                args,
                VectorStringAllocator::index(&raw mut label_names, i),
            );
            let mut j: usize = 0;
            while j < VectorTypePtrAllocator::size(&raw const (*VectorLabelDeclaration::index_const(labels, i)).types) {
                {
                    let mut variable = rt::room!(basic_string<i8>);
                    TorqueCodeGenerator::fresh_node_name(&raw mut variable, this as *mut TorqueCodeGenerator);
                    let _variable = rt::guard(&raw mut variable);
                    {
                        rt::temp!(t, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(
                            VectorStringVectorAllocator::index(&raw mut label_values, i),
                            {
                                add_str_string(t.p(), &raw const variable, c".value()".as_ptr());
                                t.live()
                            },
                        );
                    }
                    TorqueCodeGenerator::set_definition_variable(
                        this as *mut TorqueCodeGenerator,
                        &rt::ok!(CallCsaMacroAndBranchInstruction::get_label_value_definition(instruction, i, j)),
                        VectorStringAllocator::back(VectorStringVectorAllocator::index(&raw mut label_values, i)),
                    );
                    // Until the end of the function: a variable that is still there gets a
                    // phi where blocks meet.
                    {
                        rt::temp!(t, basic_string<i8>);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                (&raw mut (*this).declarations as *mut u8)
                                                    .add(offset_of!(basic_stringstream, vptr_16))
                                                    as *mut basic_ostream,
                                                *INDENT.p(),
                                            ),
                                            c"let ".as_ptr(),
                                        ),
                                        &raw const variable,
                                    ),
                                    c" = ca_.variable(Rep::".as_ptr(),
                                ),
                                {
                                    rt::ok!(representation_of_type(
                                        t.p(),
                                        *VectorTypePtrAllocator::index_const(
                                            &raw const (*VectorLabelDeclaration::index_const(labels, i)).types,
                                            j
                                        )
                                    ));
                                    t.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        );
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(args, {
                            add_str_string(t.p(), &raw const variable, c".p()".as_ptr());
                            t.live()
                        });
                    }
                }
                j += 1;
            }
            print_str(
                print_string(
                    print_str(Self::line(this), c"let ".as_ptr()),
                    VectorStringAllocator::index(&raw mut label_names, i),
                ),
                c" = ca_.label();\n".as_ptr(),
            );
            i += 1;
        }
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(Self::emit_macro_call(
            this,
            (*instruction).macro_,
            &mut rt::scoped(VectorStringAllocator::new_move(args)).0,
            &raw const results
        ));
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            return_type,
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::get_exception_object_definition(instruction)),
        );
        if (*instruction).return_continuation.to_bool() {
            Self::emit_goto(
                this,
                *optional::<*mut Block>::deref(&raw const (*instruction).return_continuation),
                stack,
                &raw const results,
            );
        }
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(&raw const label_names) {
            print_str(
                print_string(
                    print_str(Self::line(this), c"if ca_.bind_label(".as_ptr()),
                    VectorStringAllocator::index(&raw mut label_names, i),
                ),
                c") {\n".as_ptr(),
            );
            <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
            Self::emit_goto(
                this,
                *VectorBlockPtrAllocator_2::index_const(&raw const (*instruction).label_blocks, i),
                stack,
                VectorStringVectorAllocator::index(&raw mut label_values, i),
            );
            <basic_string<i8>>::resize(
                &raw mut (*this).indent,
                <basic_string<i8>>::size(&raw const (*this).indent).wrapping_sub(4),
            );
            print_str(Self::line(this), c"}\n".as_ptr());
            i += 1;
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(args, VectorStringAllocator);
        {
            rt::temp!(t, VectorStringAllocator);
            rt::ok!(Self::process_arguments(
                args,
                this,
                &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
                {
                    VectorStringAllocator::construct_copy_3(t.p(), &raw const (*instruction).constexpr_arguments);
                    t.live()
                },
                stack
            ));
        }
        let _args = rt::guard(args);
        let mut result = rt::room!(basic_string<i8>);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::get_value_definition(instruction),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), &raw const result);
                t.live()
            });
        }
        print_str(
            print_string(
                print_str(
                    print_str(
                        (&raw mut (*this).declarations as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                            as *mut basic_ostream,
                        *INDENT.p(),
                    ),
                    c"let mut ".as_ptr(),
                ),
                &raw const result,
            ),
            c" = NOT_LAZY;\n".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(print_string(Self::line(this), &raw const result), c" = lazy(move || ".as_ptr()),
                    {
                        rt::ok!(Self::macro_call(t.p(), (*instruction).macro_, args));
                        t.live()
                    },
                ),
                c");\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut arguments = rt::room!(VectorStringAllocator);
        Stack::<basic_string<i8>>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        if !rt::ok!(Signature::has_context_parameter(Callable::signature((*instruction).builtin as *const Callable))) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::insert_move_string(
                    &raw mut arguments,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(&raw mut arguments)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"NONE".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
        }
        let mut call = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut call,
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_4.p(), c"(".as_ptr(), {
                                        RustBorder::builtin_id(
                                            t.p(),
                                            Callable::external_name((*instruction).builtin as *const Callable),
                                        );
                                        t.live()
                                    });
                                    t_4.live()
                                },
                                c", &[".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            join(t_5.p(), &raw const arguments);
                            t_5.live()
                        },
                    );
                    t_2.live()
                },
                c"]);\n".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        if (*instruction).is_tailcall {
            print_string(
                print_str(
                    Self::line(this),
                    if Builtin::is_java_script((*instruction).builtin) {
                        c"ca_.tail_call_js_builtin".as_ptr()
                    } else {
                        c"ca_.tail_call_builtin".as_ptr()
                    },
                ),
                &raw const call,
            );
            return;
        }
        rt::local!(result_types, VectorTypePtrAllocator);
        rt::ok!(lower_type(
            result_types,
            (*Callable::signature((*instruction).builtin as *const Callable)).return_type
        ));
        let _result_types = rt::guard(result_types);
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<CallBuiltinInstruction>(
            &raw mut results,
            this,
            instruction,
            VectorTypePtrAllocator::size(result_types),
        );
        let _results = rt::guard(&raw mut results);
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        Stack::<basic_string<i8>>::push_many(stack, &raw const results);
        match VectorStringAllocator::size(&raw const results) {
            0 => {
                print_string(print_str(Self::line(this), c"ca_.call_builtin_void".as_ptr()), &raw const call);
            }
            1 => {
                print_string(
                    print_str(
                        print_string(Self::line(this), VectorStringAllocator::index_const(&raw const results, 0)),
                        c" = ca_.call_builtin".as_ptr(),
                    ),
                    &raw const call,
                );
            }
            _ => {
                // One node stands for all results.
                let mut pair = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    add_move(
                        &raw mut pair,
                        {
                            add_str_string(
                                t.p(),
                                VectorStringAllocator::index_const(&raw const results, 0),
                                c"_and_".as_ptr(),
                            );
                            t.live()
                        },
                        VectorStringAllocator::index_const(&raw const results, 1),
                    );
                }
                let _pair = rt::guard(&raw mut pair);
                print_string(
                    print_str(
                        print_string(print_str(Self::line(this), c"let ".as_ptr()), &raw const pair),
                        c" = ca_.call_builtin".as_ptr(),
                    ),
                    &raw const call,
                );
                let mut i: usize = 0;
                while i < VectorStringAllocator::size(&raw const results) {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        print_string(
                                            Self::line(this),
                                            VectorStringAllocator::index_const(&raw const results, i),
                                        ),
                                        c" = ca_.projection(".as_ptr(),
                                    ),
                                    i,
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const pair,
                        ),
                        c");\n".as_ptr(),
                    );
                    i += 1;
                }
            }
        }
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            if VectorTypePtrAllocator::empty(result_types) {
                rt::ok!(TypeOracle::get_void_type())
            } else {
                *VectorTypePtrAllocator::index_const(result_types, 0)
            },
            (*instruction).catch_block,
            pre_call_stack,
            &rt::ok!(CallBuiltinInstruction::get_exception_object_definition(instruction)),
        );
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
        if !rt::ok!(BuiltinPointerType::has_context_parameter((*instruction).type_)) {
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::insert_move_string(
                    &raw mut arguments,
                    __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(&raw mut arguments)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"NONE".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                );
            }
        }
        rt::local!(result, basic_string<i8>);
        Self::define_node(result, this, &CallBuiltinPointerInstruction::get_value_definition(instruction, 0));
        let _result = rt::guard(result);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), result);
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
                                basic_ostream::shl_usize(
                                    print_str(
                                        print_string(Self::line(this), result),
                                        c" = ca_.call_builtin_pointer(".as_ptr(),
                                    ),
                                    BuiltinPointerType::function_pointer_type_id((*instruction).type_),
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const function,
                        ),
                        c", &[".as_ptr(),
                    ),
                    {
                        join(t.p(), &raw const arguments);
                        t.live()
                    },
                ),
                c"]);\n".as_ptr(),
            );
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
        rt::local!(id, basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::ok!(RustBorder::enumerator(id, {
                add_str(
                    t.p(),
                    c"Runtime::k".as_ptr(),
                    Callable::external_name((*instruction).runtime_function as *const Callable),
                );
                t.live()
            }));
        }
        let _id = rt::guard(id);
        let mut call = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                &raw mut call,
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str(t.p(), c"(".as_ptr(), id);
                                    t.live()
                                },
                                c", &[".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            join(t_4.p(), &raw const arguments);
                            t_4.live()
                        },
                    );
                    t_2.live()
                },
                c"]);\n".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        if (*instruction).is_tailcall {
            print_string(print_str(Self::line(this), c"ca_.tail_call_runtime".as_ptr()), &raw const call);
            return;
        }
        let mut results = rt::room!(VectorStringAllocator);
        Self::define_nodes::<CallRuntimeInstruction>(
            &raw mut results,
            this,
            instruction,
            if Type::is_never(return_type) { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        rt::local!(catch_name, basic_string<i8>);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::local!(pre_call_stack, Stack<basic_string<i8>>);
        Stack::<basic_string<i8>>::construct_copy_string(pre_call_stack, stack);
        let _pre_call_stack = rt::guard(pre_call_stack);
        Stack::<basic_string<i8>>::push_many(stack, &raw const results);
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    print_string(Self::line(this), {
                        Self::assignment(t.p(), &raw const results);
                        t.live()
                    }),
                    c"ca_.call_runtime".as_ptr(),
                ),
                &raw const call,
            );
        }
        if Type::is_never(return_type) {
            print_str(Self::line(this), c"ca_.unreachable();\n".as_ptr());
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

    pub unsafe fn emit_instruction_branch_instruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let mut condition = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut condition, stack);
        let _condition = rt::guard(&raw mut condition);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_7, VectorStringAllocator);
            rt::temp!(t_3, VectorStringAllocator);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_8, VectorStringAllocator);
            rt::temp!(t_6, VectorStringAllocator);
            rt::temp!(t_5, basic_string<i8>);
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
                                                    print_str(Self::line(this), c"ca_.branch(".as_ptr()),
                                                    &raw const condition,
                                                ),
                                                c", ".as_ptr(),
                                            ),
                                            {
                                                TorqueCodeGenerator::block_name(
                                                    t.p(),
                                                    this as *mut TorqueCodeGenerator,
                                                    (*instruction).if_true,
                                                );
                                                t.live()
                                            },
                                        ),
                                        c", &[".as_ptr(),
                                    ),
                                    {
                                        join(t_2.p(), {
                                            Self::phi_inputs(t_3.p(), (*instruction).if_true, stack, {
                                                *t_7.p() = VectorStringAllocator::new();
                                                t_7.live()
                                            });
                                            t_3.live()
                                        });
                                        t_2.live()
                                    },
                                ),
                                c"], ".as_ptr(),
                            ),
                            {
                                TorqueCodeGenerator::block_name(
                                    t_4.p(),
                                    this as *mut TorqueCodeGenerator,
                                    (*instruction).if_false,
                                );
                                t_4.live()
                            },
                        ),
                        c", &[".as_ptr(),
                    ),
                    {
                        join(t_5.p(), {
                            Self::phi_inputs(t_6.p(), (*instruction).if_false, stack, {
                                *t_8.p() = VectorStringAllocator::new();
                                t_8.live()
                            });
                            t_6.live()
                        });
                        t_5.live()
                    },
                ),
                c"]);\n".as_ptr(),
            );
        }
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        print_str(
            print_string(print_str(Self::line(this), c"if ".as_ptr()), &raw const (*instruction).condition),
            c" {\n".as_ptr(),
        );
        <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        Self::emit_goto(this, (*instruction).if_true, stack, &rt::scoped(VectorStringAllocator::new()).0);
        <basic_string<i8>>::resize(
            &raw mut (*this).indent,
            <basic_string<i8>>::size(&raw const (*this).indent).wrapping_sub(4),
        );
        print_str(Self::line(this), c"} else {\n".as_ptr());
        <basic_string<i8>>::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        Self::emit_goto(this, (*instruction).if_false, stack, &rt::scoped(VectorStringAllocator::new()).0);
        <basic_string<i8>>::resize(
            &raw mut (*this).indent,
            <basic_string<i8>>::size(&raw const (*this).indent).wrapping_sub(4),
        );
        print_str(Self::line(this), c"}\n".as_ptr());
    }

    pub unsafe fn emit_instruction_goto_instruction(
        this: *mut Self,
        instruction: *const GotoInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        Self::emit_goto(this, (*instruction).destination, stack, &rt::scoped(VectorStringAllocator::new()).0);
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        let range: iterator_range<ReverseIteratorString> =
            reversed::<*const VectorStringAllocator, ReverseIteratorString, VectorStringAllocator>(
                &raw const (*instruction).variable_names,
            );
        let mut begin: ReverseIteratorString = range.begin();
        let end: ReverseIteratorString = range.end();
        while ne_ptr___wrap_iter::<*const basic_string<i8>>(begin, end) {
            let variable: *const basic_string<i8> = begin.deref_4();
            {
                rt::temp!(t, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(Self::line(this), c"set(".as_ptr()), variable),
                            c", ".as_ptr(),
                        ),
                        {
                            Stack::<basic_string<i8>>::pop_string(t.p(), stack);
                            t.live()
                        },
                    ),
                    c");\n".as_ptr(),
                );
            }
            ReverseIteratorString::inc(&raw mut begin);
        }
        print_str(
            print_string(
                print_str(Self::line(this), c"ca_.goto_label(".as_ptr()),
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
        rt::local!(values, basic_string<i8>);
        {
            rt::temp!(t, VectorStringAllocator);
            join(values, {
                Stack::<basic_string<i8>>::pop_many(t.p(), stack, (*instruction).count);
                t.live()
            });
        }
        let _values = rt::guard(values);
        if matches!(*optional::<BuiltinKind>::deref_mut(&raw mut (*this).linkage), BuiltinKind::VarArgsJavaScript) {
            print_str(
                print_string(print_str(Self::line(this), c"arguments.pop_and_return(".as_ptr()), values),
                c");\n".as_ptr(),
            );
        } else {
            print_str(print_string(print_str(Self::line(this), c"ca_.return_(&[".as_ptr()), values), c"]);\n".as_ptr());
        }
    }

    pub unsafe fn emit_instruction_print_error_instruction(
        this: *mut Self,
        instruction: *const PrintErrorInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(print_str(Self::line(this), c"ca_.print_error(".as_ptr()), {
                    RustBorder::string_literal(t_2.p(), {
                        string_literal_quote(t.p(), &raw const (*instruction).message);
                        t.live()
                    });
                    t_2.live()
                }),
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
                print_str(Self::line(this), c"ca_.unreachable();\n".as_ptr());
            }
            AbortInstructionKind::DebugBreak => {
                print_str(Self::line(this), c"ca_.debug_break();\n".as_ptr());
            }
            AbortInstructionKind::AssertionFailure => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(print_str(Self::line(this), c"ca_.fail_assert(".as_ptr()), {
                                        RustBorder::string_literal(t_2.p(), {
                                            string_literal_quote(t.p(), &raw const (*instruction).message);
                                            t.live()
                                        });
                                        t_2.live()
                                    }),
                                    c", ".as_ptr(),
                                ),
                                {
                                    RustBorder::string_literal(t_3.p(), {
                                        string_literal_quote(
                                            t_4.p(),
                                            SourceFileMap::path_from_v8_root((*instruction).pos.source),
                                        );
                                        t_4.live()
                                    });
                                    t_3.live()
                                },
                            ),
                            c", ".as_ptr(),
                        ),
                        (*instruction).pos.start.line.wrapping_add(1),
                    ),
                    c");\n".as_ptr(),
                );
            }
        }
    }

    pub unsafe fn emit_instruction_unsafe_cast_instruction(
        this: *mut Self,
        instruction: *const UnsafeCastInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::get_value_definition(instruction),
            Stack::<basic_string<i8>>::top(stack),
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
        rt::local!(result, basic_string<i8>);
        Self::define_node(result, this, &LoadReferenceInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut offset = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), result);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(print_string(Self::line(this), result), c" = ".as_ptr()), {
                                    RustBorder::typed_function(
                                        t_2.p(),
                                        {
                                            <basic_string<i8>>::construct_with_s(
                                                t.p(),
                                                c"LoadReference".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t.live()
                                        },
                                        {
                                            rt::ok!(Type::get_generated_t_node_type_name(
                                                t_3.p(),
                                                (*instruction).type_
                                            ));
                                            t_3.live()
                                        },
                                    );
                                    t_2.live()
                                }),
                                c"(state_, ".as_ptr(),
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
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(Self::line(this), {
                                            RustBorder::typed_function(
                                                t_3.p(),
                                                {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"StoreReference".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                },
                                                {
                                                    rt::ok!(Type::get_generated_t_node_type_name(
                                                        t_2.p(),
                                                        (*instruction).type_
                                                    ));
                                                    t_2.live()
                                                },
                                            );
                                            t_3.live()
                                        }),
                                        c"(state_, ".as_ptr(),
                                    ),
                                    &raw const object,
                                ),
                                c", ".as_ptr(),
                            ),
                            &raw const offset,
                        ),
                        c", ".as_ptr(),
                    ),
                    &raw const value,
                ),
                c");\n".as_ptr(),
            );
        }
    }
}

/// How a bit field lies in the word of its struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldPlace {
    pub is_smi: bool,
    pub is_word: bool,
    pub is_field_word: bool,
    /// Its offset and its size.
    pub text: basic_string<i8>,
}

impl BitFieldPlace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, struct_type: *const Type, field: *const BitField) {
        (*this).is_smi = Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()))
            .base
            .base
            .base
            .base
            .base
            .has_value();
        (*this).is_word = (*this).is_smi || rt::ok!(is_pointer_size_integral_type(struct_type));
        (*this).is_field_word = rt::ok!(is_pointer_size_integral_type((*field).name_and_type.type_));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_move(
                &raw mut (*this).text,
                {
                    add_move_str(
                        t_2.p(),
                        {
                            to_string(
                                t.p(),
                                (*field).offset.wrapping_add(if (*this).is_smi {
                                    TargetArchitecture::smi_tag_and_shift_size()
                                } else {
                                    0
                                }),
                            );
                            t.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    to_string(t_3.p(), (*field).num_bits);
                    t_3.live()
                },
            );
        }
    }
}

impl rt::Destroy for BitFieldPlace {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFieldPlace) { BitFieldPlace::destroy(this) }
}

impl RustGenerator {
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(place, BitFieldPlace);
        rt::ok!(BitFieldPlace::construct(
            place,
            (*instruction).bit_field_struct_type,
            &raw const (*instruction).bit_field
        ));
        let _place = rt::guard(place);
        rt::local!(result, basic_string<i8>);
        Self::define_node(result, this, &LoadBitFieldInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut word = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), result);
                t.live()
            });
        }
        if (*place).is_smi {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut word, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"ca_.bitcast_smi_to_word(".as_ptr(), &raw const word);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        print_str(
            print_string(
                print_str(
                    print_string(
                        print_str(
                            print_str(
                                print_str(print_string(Self::line(this), result), c" = ca_.".as_ptr()),
                                if (*place).is_word {
                                    if (*place).is_field_word {
                                        c"decode_word".as_ptr()
                                    } else {
                                        c"decode_word32_from_word".as_ptr()
                                    }
                                } else if (*place).is_field_word {
                                    c"decode_word_from_word32".as_ptr()
                                } else {
                                    c"decode_word32".as_ptr()
                                },
                            ),
                            c"(".as_ptr(),
                        ),
                        &raw const (*place).text,
                    ),
                    c", ".as_ptr(),
                ),
                &raw const word,
            ),
            c");\n".as_ptr(),
        );
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack<basic_string<i8>>,
    ) {
        rt::local!(place, BitFieldPlace);
        rt::ok!(BitFieldPlace::construct(
            place,
            (*instruction).bit_field_struct_type,
            &raw const (*instruction).bit_field
        ));
        let _place = rt::guard(place);
        rt::local!(result, basic_string<i8>);
        Self::define_node(result, this, &StoreBitFieldInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut value = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut word = rt::room!(basic_string<i8>);
        Stack::<basic_string<i8>>::pop_string(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        {
            rt::temp!(t, basic_string<i8>);
            Stack::<basic_string<i8>>::push(stack, {
                <basic_string<i8>>::construct_copy(t.p(), result);
                t.live()
            });
        }
        if (*place).is_smi {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut word, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"ca_.bitcast_smi_to_word(".as_ptr(), &raw const word);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        let mut update = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                &raw mut update,
                {
                    add_move_str(
                        t_4.p(),
                        {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_7.p(),
                                                {
                                                    add_move(
                                                        t_8.p(),
                                                        {
                                                            add_move_str(
                                                                t_9.p(),
                                                                {
                                                                    add_move(
                                                                        t_10.p(),
                                                                        {
                                                                            add_move_str(
                                                                                t_3.p(),
                                                                                {
                                                                                    add_move_str(
                                                                                        t_2.p(),
                                                                                        {
                                                                                            <basic_string<i8>>::construct_with_s(t.p(), c"ca_.".as_ptr(), rt::zeroed!(allocator<i8>));
                                                                                            t.live()
                                                                                        },
                                                                                        if (*place).is_word {
                                                                                            if (*place).is_field_word {
                                                                                                c"update_word".as_ptr()
                                                                                            } else {
                                                                                                c"update_word32_in_word"
                                                                                                    .as_ptr()
                                                                                            }
                                                                                        } else if (*place).is_field_word
                                                                                        {
                                                                                            c"update_word_in_word32"
                                                                                                .as_ptr()
                                                                                        } else {
                                                                                            c"update_word32".as_ptr()
                                                                                        },
                                                                                    );
                                                                                    t_2.live()
                                                                                },
                                                                                c"(".as_ptr(),
                                                                            );
                                                                            t_3.live()
                                                                        },
                                                                        &raw const (*place).text,
                                                                    );
                                                                    t_10.live()
                                                                },
                                                                c", ".as_ptr(),
                                                            );
                                                            t_9.live()
                                                        },
                                                        &raw const word,
                                                    );
                                                    t_8.live()
                                                },
                                                c", ".as_ptr(),
                                            );
                                            t_7.live()
                                        },
                                        &raw const value,
                                    );
                                    t_6.live()
                                },
                                c", ".as_ptr(),
                            );
                            t_5.live()
                        },
                        if (*instruction).starts_as_zero { c"true".as_ptr() } else { c"false".as_ptr() },
                    );
                    t_4.live()
                },
                c")".as_ptr(),
            );
        }
        let _update = rt::guard(&raw mut update);
        if (*place).is_smi {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(&raw mut update, {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"ca_.bitcast_word_to_smi(".as_ptr(), &raw const update);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        print_str(
            print_string(print_str(print_string(Self::line(this), result), c" = ".as_ptr()), &raw const update),
            c";\n".as_ptr(),
        );
    }
}

// ---------------------------------------------------------------------------
// C++ for the border.

pub static NODE: rt::Const<*const i8> = rt::Const::new(c"compiler::Node*".as_ptr());

pub unsafe fn c_type(kind: ConstexprKind) -> *const i8 {
    match kind {
        ConstexprKind::Integer => c"intptr_t".as_ptr(),
        ConstexprKind::Literal => c"__int128".as_ptr(),
        ConstexprKind::Bool => c"bool".as_ptr(),
        ConstexprKind::Float => c"double".as_ptr(),
        ConstexprKind::String => c"const char*".as_ptr(),
    }
}

pub unsafe fn c_type_type(type_: *const Type) -> *const i8 { c_type(rt::ok!(kind_of(type_))) }

/// Functions of the border have parameters that C has too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BorderSignature {
    pub parameters: VectorStringAllocator,
    pub count: usize,
}

impl BorderSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: VectorStringAllocator::new(), count: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringAllocator::destroy_8(&raw mut (*this).parameters); }

    /// Adds the parameters for one of C++'s, and returns the value of that.
    #[inline]
    pub unsafe fn add_parameter(ret: *mut basic_string<i8>, this: *mut Self, type_: *const Type) {
        if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::ok!(Self::from_rust(ret, type_, {
                    Self::add(
                        t_3.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                rt::ok!(c_type_type(type_)),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    t_3.live()
                }));
            }
            return;
        }
        let mut result: optional<*const Type> = rt::ok!(match_lazy(type_));
        if result.to_bool() {
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                Self::add(
                    &raw mut name,
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"const torque_runtime::LazyNode*".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                );
            }
            let _name = rt::guard(&raw mut name);
            rt::local!(type_name, basic_string<i8>);
            rt::ok!(Type::get_generated_t_node_type_name(
                type_name,
                *optional::<*const Type>::deref_mut(&raw mut result)
            ));
            let _type_name = rt::guard(type_name);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_move(
                            t_6.p(),
                            {
                                add_move_str(
                                    t_7.p(),
                                    {
                                        add_move(
                                            t_5.p(),
                                            {
                                                add_move_str(
                                                    t_4.p(),
                                                    {
                                                        add_move(
                                                            t_3.p(),
                                                            {
                                                                add_move_str(
                                                                    t_2.p(),
                                                                    {
                                                                        add_str(
                                                                            t.p(),
                                                                            c"std::function<TNode<".as_ptr(),
                                                                            type_name,
                                                                        );
                                                                        t.live()
                                                                    },
                                                                    c">()>([=] { return TNode<".as_ptr(),
                                                                );
                                                                t_2.live()
                                                            },
                                                            type_name,
                                                        );
                                                        t_3.live()
                                                    },
                                                    c">::UncheckedCast(".as_ptr(),
                                                );
                                                t_4.live()
                                            },
                                            &raw const name,
                                        );
                                        t_5.live()
                                    },
                                    c"->run(".as_ptr(),
                                );
                                t_7.live()
                            },
                            &raw const name,
                        );
                        t_6.live()
                    },
                    c")); })".as_ptr(),
                );
            }
            return;
        }
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            rt::scoped!(VectorStringAllocator, fields = VectorStringAllocator::new());
            let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
                &raw mut struct_type
            ) as *const AggregateType));
            for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut fields, {
                        rt::ok!(Self::add_parameter(t.p(), this, (*field).name_and_type.type_));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_move_move(
                            t_4.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        rt::ok!(Type::get_generated_type_name(
                                            t.p(),
                                            *optional::<*const StructType>::deref_mut(&raw mut struct_type)
                                                as *const Type
                                        ));
                                        t.live()
                                    },
                                    c"{".as_ptr(),
                                );
                                t_2.live()
                            },
                            {
                                join(t_3.p(), &raw const fields);
                                t_3.live()
                            },
                        );
                        t_4.live()
                    },
                    c"}".as_ptr(),
                );
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::ok!(Self::typed(ret, type_, {
                Self::add(
                    t_3.p(),
                    this,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), *NODE.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                );
                t_3.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn add_labels(
        this: *mut Self,
        labels: *const VectorLabelDeclaration,
        arguments: *mut VectorStringAllocator,
    ) {
        for label in
            rt::each(VectorLabelDeclaration::begin_const(labels).__i, VectorLabelDeclaration::end_const(labels).__i)
        {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(arguments, {
                    Self::add(
                        t_3.p(),
                        this,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"compiler::CodeAssemblerLabel*".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
            for type_ in rt::values(
                VectorTypePtrAllocator::begin_const(&raw const (*label).types).__i,
                VectorTypePtrAllocator::end_const(&raw const (*label).types).__i,
            ) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_6, basic_string<i8>);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(arguments, {
                        add_move_str(
                            t_4.p(),
                            {
                                add_move_move(
                                    t_5.p(),
                                    {
                                        add_move_str(
                                            t_3.p(),
                                            {
                                                add_str_move(
                                                    t_2.p(),
                                                    c"static_cast<compiler::TypedCodeAssemblerVariable<".as_ptr(),
                                                    {
                                                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
                                                        t.live()
                                                    },
                                                );
                                                t_2.live()
                                            },
                                            c">*>(".as_ptr(),
                                        );
                                        t_3.live()
                                    },
                                    {
                                        Self::add(
                                            t_8.p(),
                                            this,
                                            {
                                                <basic_string<i8>>::construct_with_s(
                                                    t_6.p(),
                                                    c"compiler::CodeAssemblerVariable*".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                <basic_string<i8>>::construct_with_s(
                                                    t_7.p(),
                                                    rt::EMPTY.as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_7.live()
                                            },
                                        );
                                        t_8.live()
                                    },
                                );
                                t_5.live()
                            },
                            c")".as_ptr(),
                        );
                        t_4.live()
                    });
                }
            }
        }
    }

    #[inline]
    pub unsafe fn add(
        ret: *mut basic_string<i8>,
        this: *mut Self,
        type_: *const basic_string<i8>,
        name: *mut basic_string<i8>,
    ) {
        if <basic_string<i8>>::empty(name) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move(name, {
                    add_str_move(t_2.p(), c"p_".as_ptr(), {
                        to_string_usize(t.p(), {
                            let v = (*this).count;
                            (*this).count = v.wrapping_add(1);
                            v
                        });
                        t.live()
                    });
                    t_2.live()
                });
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(&raw mut (*this).parameters, {
                add_move(
                    t_2.p(),
                    {
                        add_str_string(t.p(), type_, c" ".as_ptr());
                        t.live()
                    },
                    name,
                );
                t_2.live()
            });
        }
        <basic_string<i8>>::construct_move(ret, name);
    }

    #[inline]
    pub unsafe fn text(ret: *mut basic_string<i8>, this: *const Self) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str_move(t_3.p(), c"(compiler::CodeAssemblerState* state_".as_ptr(), {
                        if VectorStringAllocator::empty(&raw const (*this).parameters) {
                            <basic_string<i8>>::construct_with_s(
                                t_2.p(),
                                rt::EMPTY.as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        } else {
                            add_str_move(t_2.p(), c", ".as_ptr(), {
                                join(t.p(), &raw const (*this).parameters);
                                t.live()
                            });
                        }
                        t_2.live()
                    });
                    t_3.live()
                },
                c")".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn typed(ret: *mut basic_string<i8>, type_: *const Type, node: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move(
                        t_4.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str_move(t_3.p(), c"TNode<".as_ptr(), {
                                        rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c">::UncheckedCast(".as_ptr(),
                            );
                            t_2.live()
                        },
                        node,
                    );
                    t_4.live()
                },
                c")".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn from_rust(ret: *mut basic_string<i8>, type_: *const Type, value: *const basic_string<i8>) {
        rt::local!(name, basic_string<i8>);
        rt::ok!(Type::tagglified_cpp_type_name(name, type_));
        let _name = rt::guard(name);
        if eq_str(name, rt::ok!(c_type_type(type_))) {
            <basic_string<i8>>::construct_copy(ret, value);
            return;
        }
        if eq_str(name, c"int31_t".as_ptr()) {
            {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"int31_t(static_cast<int>(".as_ptr(), value);
                        t.live()
                    },
                    c"))".as_ptr(),
                );
            }
            return;
        }
        if matches!(rt::ok!(kind_of(type_)), ConstexprKind::Literal) {
            {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"torque_runtime::ToLiteral(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move(
                        t_3.p(),
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_str(t.p(), c"static_cast<".as_ptr(), name);
                                    t.live()
                                },
                                c">(".as_ptr(),
                            );
                            t_2.live()
                        },
                        value,
                    );
                    t_3.live()
                },
                c")".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn to_rust(ret: *mut basic_string<i8>, kind: ConstexprKind, value: *const basic_string<i8>) {
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"static_cast<intptr_t>(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"torque_runtime::ToInt128(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            _ => {
                <basic_string<i8>>::construct_copy(ret, value);
            }
        }
    }

    #[inline]
    pub unsafe fn to_rust_type(ret: *mut basic_string<i8>, type_: *const Type, value: *const basic_string<i8>) {
        Self::to_rust(ret, rt::ok!(kind_of(type_)), value);
    }
}

impl rt::Destroy for BorderSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut BorderSignature) { BorderSignature::destroy(this) }
}

/// The nodes of a struct `value`.
pub unsafe fn nodes_of(ret: *mut VectorStringAllocator, type_: *const Type, value: *const basic_string<i8>) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                ret,
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_copy(a, value);
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 1,
                },
            );
        }
        return;
    }
    *ret = VectorStringAllocator::new();
    let _nodes = rt::guard(ret);
    let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
        &raw mut struct_type
    ) as *const AggregateType));
    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
        {
            rt::local!(range_2, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::ok!(nodes_of(range_2, (*field).name_and_type.type_, {
                    add_move(
                        t_2.p(),
                        {
                            add_str_string(t.p(), value, c".".as_ptr());
                            t.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for node in rt::each(VectorStringAllocator::begin(range_2).__i, VectorStringAllocator::end(range_2).__i) {
                VectorStringAllocator::push_back_move_move_8(ret, node);
            }
        }
    }
    core::mem::forget(_nodes);
}

/// A struct of the next nodes in an array `nodes`.
pub unsafe fn struct_of(ret: *mut basic_string<i8>, type_: *const Type, next: *mut usize) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::ok!(BorderSignature::typed(ret, type_, {
                add_move_str(
                    t_3.p(),
                    {
                        add_str_move(t_2.p(), c"nodes[".as_ptr(), {
                            to_string_usize(t.p(), {
                                let v = *next;
                                *next = v.wrapping_add(1);
                                v
                            });
                            t.live()
                        });
                        t_2.live()
                    },
                    c"]".as_ptr(),
                );
                t_3.live()
            }));
        }
        return;
    }
    rt::scoped!(VectorStringAllocator, fields = VectorStringAllocator::new());
    let range: *const VectorField = rt::ok!(AggregateType::fields(*optional::<*const StructType>::deref_mut(
        &raw mut struct_type
    ) as *const AggregateType));
    for field in rt::each(VectorField::begin_const(range).__i, VectorField::end_const(range).__i) {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(&raw mut fields, {
                rt::ok!(struct_of(t.p(), (*field).name_and_type.type_, next));
                t.live()
            });
        }
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_move_move(
                    t_4.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                rt::ok!(Type::get_generated_type_name(
                                    t.p(),
                                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Type
                                ));
                                t.live()
                            },
                            c"{".as_ptr(),
                        );
                        t_2.live()
                    },
                    {
                        join(t_3.p(), &raw const fields);
                        t_3.live()
                    },
                );
                t_4.live()
            },
            c"}".as_ptr(),
        );
    }
}

/// The function that calls an extern macro.
pub unsafe fn extern_macro_function(
    ret: *mut basic_string<i8>,
    name: *const basic_string<i8>,
    macro_: *const ExternMacro,
) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    rt::scoped!(BorderSignature, border = BorderSignature::new());
    rt::scoped!(VectorStringAllocator, arguments = VectorStringAllocator::new());
    let range: *const VectorTypePtrAllocator = Signature::types(signature);
    for type_ in
        rt::values(VectorTypePtrAllocator::begin_const(range).__i, VectorTypePtrAllocator::end_const(range).__i)
    {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(&raw mut arguments, {
                rt::ok!(BorderSignature::add_parameter(t.p(), &raw mut border, type_));
                t.live()
            });
        }
    }
    rt::ok!(BorderSignature::add_labels(&raw mut border, &raw const (*signature).labels, &raw mut arguments));
    let mut call = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        add_move_str(
            &raw mut call,
            {
                add_move_move(
                    t_2.p(),
                    {
                        add_move_str(
                            t_3.p(),
                            {
                                add_move(
                                    t_4.p(),
                                    {
                                        add_str_string(
                                            t.p(),
                                            ExternMacro::external_assembler_name(macro_),
                                            c"(state_).".as_ptr(),
                                        );
                                        t.live()
                                    },
                                    Callable::external_name(macro_ as *const Callable),
                                );
                                t_4.live()
                            },
                            c"(".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        join(t_5.p(), &raw const arguments);
                        t_5.live()
                    },
                );
                t_2.live()
            },
            c")".as_ptr(),
        );
    }
    let _call = rt::guard(&raw mut call);
    let type_ = (*signature).return_type;
    rt::local!(cc, basic_stringstream);
    basic_stringstream::construct(cc);
    let _cc = rt::guard(cc);
    if Type::is_void_or_never(type_) {
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_string(
                                print_str(
                                    (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                                    c"void ".as_ptr(),
                                ),
                                name,
                            ),
                            {
                                BorderSignature::text(t.p(), &raw const border);
                                t.live()
                            },
                        ),
                        c" {\n  ".as_ptr(),
                    ),
                    &raw const call,
                ),
                c";\n}\n".as_ptr(),
            );
        }
    } else if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_string(
                                print_str(
                                    print_str(
                                        (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        rt::ok!(c_type_type(type_)),
                                    ),
                                    c" ".as_ptr(),
                                ),
                                name,
                            ),
                            {
                                BorderSignature::text(t.p(), &raw const border);
                                t.live()
                            },
                        ),
                        c" {\n  return ".as_ptr(),
                    ),
                    {
                        rt::ok!(BorderSignature::to_rust_type(t_2.p(), type_, &raw const call));
                        t_2.live()
                    },
                ),
                c";\n}\n".as_ptr(),
            );
        }
    } else {
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            rt::local!(nodes, VectorStringAllocator);
            {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(nodes_of(nodes, type_, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                }));
            }
            let _nodes = rt::guard(nodes);
            if VectorStringAllocator::size(nodes) > 1 {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    BorderSignature::add(
                        t_3.p(),
                        &raw mut border,
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"compiler::Node**".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(t_2.p(), c"to".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live();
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
                                        print_string(
                                            print_str(
                                                print_str(
                                                    (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
                                                    if VectorStringAllocator::size(nodes) == 1 {
                                                        *NODE.p()
                                                    } else {
                                                        c"void".as_ptr()
                                                    },
                                                ),
                                                c" ".as_ptr(),
                                            ),
                                            name,
                                        ),
                                        {
                                            BorderSignature::text(t.p(), &raw const border);
                                            t.live()
                                        },
                                    ),
                                    c" {\n  ".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_type_name(
                                        t_2.p(),
                                        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const Type
                                    ));
                                    t_2.live()
                                },
                            ),
                            c" result = ".as_ptr(),
                        ),
                        &raw const call,
                    ),
                    c";\n".as_ptr(),
                );
            }
            if VectorStringAllocator::size(nodes) == 1 {
                print_str(
                    print_string(
                        print_str(
                            (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                            c"  return ".as_ptr(),
                        ),
                        VectorStringAllocator::index_const(nodes, 0),
                    ),
                    c";\n".as_ptr(),
                );
            } else {
                let mut i: usize = 0;
                while i < VectorStringAllocator::size(nodes) {
                    print_str(
                        print_string(
                            print_str(
                                basic_ostream::shl_usize(
                                    print_str(
                                        (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"  to[".as_ptr(),
                                    ),
                                    i,
                                ),
                                c"] = ".as_ptr(),
                            ),
                            VectorStringAllocator::index_const(nodes, i),
                        ),
                        c";\n".as_ptr(),
                    );
                    i += 1;
                }
            }
            print_str(
                (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"}\n".as_ptr(),
            );
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                        as *mut basic_ostream,
                                                    *NODE.p(),
                                                ),
                                                c" ".as_ptr(),
                                            ),
                                            name,
                                        ),
                                        {
                                            BorderSignature::text(t.p(), &raw const border);
                                            t.live()
                                        },
                                    ),
                                    c" {\n  return ".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::get_generated_type_name(t_2.p(), type_));
                                    t_2.live()
                                },
                            ),
                            c"{".as_ptr(),
                        ),
                        &raw const call,
                    ),
                    c"};\n}\n".as_ptr(),
                );
            }
        }
    }
    basic_stringstream::str(ret, cc);
}

/// A member template of CodeStubAssembler for one type.
pub unsafe fn typed_function_definition(
    ret: *mut basic_string<i8>,
    full_name: *const basic_string<i8>,
    name: *const basic_string<i8>,
    type_: *const basic_string<i8>,
) {
    let mut callee = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        add_move_str(
            &raw mut callee,
            {
                add_move(
                    t_3.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_str(t.p(), c"CodeStubAssembler(state_).".as_ptr(), name);
                                t.live()
                            },
                            c"<".as_ptr(),
                        );
                        t_2.live()
                    },
                    type_,
                );
                t_3.live()
            },
            c">".as_ptr(),
        );
    }
    let _callee = rt::guard(&raw mut callee);
    rt::local!(reference, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(
        reference,
        c"CodeStubAssembler::Reference{TNode<Object>::UncheckedCast(object), TNode<IntPtrT>::UncheckedCast(offset)}"
            .as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _reference = rt::guard(reference);
    rt::local!(place, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(
        place,
        c", compiler::Node* object, compiler::Node* offset".as_ptr(),
        rt::zeroed!(allocator<i8>),
    );
    let _place = rt::guard(place);
    let mut head = rt::room!(basic_string<i8>);
    add_str_string(&raw mut head, full_name, c"(compiler::CodeAssemblerState* state_".as_ptr());
    let _head = rt::guard(&raw mut head);
    if eq_str(name, c"LoadReference".as_ptr()) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move(
                        t_4.p(),
                        {
                            add_move_str(
                                t_5.p(),
                                {
                                    add_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_7.p(),
                                                {
                                                    add_move(
                                                        t_8.p(),
                                                        {
                                                            add_move(
                                                                t_3.p(),
                                                                {
                                                                    add_move_str(
                                                                        t_2.p(),
                                                                        {
                                                                            <basic_string<i8>>::construct_with_s(
                                                                                t.p(),
                                                                                *NODE.p(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t.live()
                                                                        },
                                                                        c" ".as_ptr(),
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                &raw const head,
                                                            );
                                                            t_3.live()
                                                        },
                                                        place,
                                                    );
                                                    t_8.live()
                                                },
                                                c") {\n  return ".as_ptr(),
                                            );
                                            t_7.live()
                                        },
                                        &raw const callee,
                                    );
                                    t_6.live()
                                },
                                c"(".as_ptr(),
                            );
                            t_5.live()
                        },
                        reference,
                    );
                    t_4.live()
                },
                c");\n}\n".as_ptr(),
            );
        }
        return;
    }
    if eq_str(name, c"StoreReference".as_ptr()) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_move(
                        t_8.p(),
                        {
                            add_move_str(
                                t_7.p(),
                                {
                                    add_move(
                                        t_6.p(),
                                        {
                                            add_move_str(
                                                t_5.p(),
                                                {
                                                    add_move(
                                                        t_4.p(),
                                                        {
                                                            add_move_str(
                                                                t_3.p(),
                                                                {
                                                                    add_move(
                                                                        t_2.p(),
                                                                        {
                                                                            add_str(
                                                                                t.p(),
                                                                                c"void ".as_ptr(),
                                                                                &raw const head,
                                                                            );
                                                                            t.live()
                                                                        },
                                                                        place,
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                c", compiler::Node* value) {\n  ".as_ptr(),
                                                            );
                                                            t_3.live()
                                                        },
                                                        &raw const callee,
                                                    );
                                                    t_4.live()
                                                },
                                                c"(".as_ptr(),
                                            );
                                            t_5.live()
                                        },
                                        reference,
                                    );
                                    t_6.live()
                                },
                                c", TNode<".as_ptr(),
                            );
                            t_7.live()
                        },
                        type_,
                    );
                    t_8.live()
                },
                c">::UncheckedCast(value));\n}\n".as_ptr(),
            );
        }
        return;
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_move(
                    t_5.p(),
                    {
                        add_move_str(
                            t_4.p(),
                            {
                                add_move(
                                    t_3.p(),
                                    {
                                        add_move_str(
                                            t_2.p(),
                                            {
                                                if eq_str(name, c"ClassHasMapConstant".as_ptr()) {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"bool".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                } else {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        *NODE.p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                }
                                                t.live()
                                            },
                                            c" ".as_ptr(),
                                        );
                                        t_2.live()
                                    },
                                    &raw const head,
                                );
                                t_3.live()
                            },
                            c") {\n  return ".as_ptr(),
                        );
                        t_4.live()
                    },
                    &raw const callee,
                );
                t_5.live()
            },
            c"();\n}\n".as_ptr(),
        );
    }
}

pub unsafe fn constant_definition(
    ret: *mut basic_string<i8>,
    kind: ConstexprKind,
    name: *const basic_string<i8>,
    cpp: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        rt::temp!(t_7, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_move_move(
                    t_7.p(),
                    {
                        add_move_str(
                            t_2.p(),
                            {
                                add_move(
                                    t_3.p(),
                                    {
                                        add_move_str(
                                            t_4.p(),
                                            {
                                                add_move_str(
                                                    t_5.p(),
                                                    {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"constexpr ".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    c_type(kind),
                                                );
                                                t_5.live()
                                            },
                                            c" ".as_ptr(),
                                        );
                                        t_4.live()
                                    },
                                    name,
                                );
                                t_3.live()
                            },
                            c" = ".as_ptr(),
                        );
                        t_2.live()
                    },
                    {
                        BorderSignature::to_rust(t_6.p(), kind, cpp);
                        t_6.live()
                    },
                );
                t_7.live()
            },
            c";\n".as_ptr(),
        );
    }
}

/// Some constants are functions of the assembler.
pub unsafe fn constant_function(
    ret: *mut basic_string<i8>,
    kind: ConstexprKind,
    name: *const basic_string<i8>,
    cpp: *const basic_string<i8>,
) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        add_move_str(
            ret,
            {
                add_move_move(
                    t_6.p(),
                    {
                        add_move_str(t_2.p(), {
                    add_move(t_3.p(), {
                        add_move_str(t_4.p(), {
                            <basic_string<i8>>::construct_with_s(t.p(), c_type(kind), rt::zeroed!(allocator<i8>));
                            t.live()
                        }, c" ".as_ptr());
                        t_4.live()
                    }, name);
                    t_3.live()
                }, c"(compiler::CodeAssemblerState* state_) {\n  compiler::CodeAssembler ca_(state_);\n  return ".as_ptr());
                        t_2.live()
                    },
                    {
                        BorderSignature::to_rust(t_5.p(), kind, cpp);
                        t_5.live()
                    },
                );
                t_6.live()
            },
            c";\n}\n".as_ptr(),
        );
    }
}

/// The method of TorqueGeneratedExportedMacrosAssembler that V8's own code
/// calls.
pub unsafe fn write_exported_macro(cc: *mut basic_ostream, macro_: *const TorqueMacro) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    // `declared`: the Rust function, as C++ sees it.
    rt::local!(declared, VectorStringAllocator);
    {
        rt::temp!(t, [basic_string<i8>; 1]);
        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
            declared,
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(
                        a,
                        c"compiler::CodeAssemblerState*".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                } as *const basic_string<i8>,
                __size: 1,
            },
        );
    }
    let _declared = rt::guard(declared);
    rt::scoped!(VectorStringAllocator, parameters = VectorStringAllocator::new());
    rt::local!(arguments, VectorStringAllocator);
    {
        rt::temp!(t, [basic_string<i8>; 1]);
        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
            arguments,
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c"state_".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                } as *const basic_string<i8>,
                __size: 1,
            },
        );
    }
    let _arguments = rt::guard(arguments);
    let mut i: usize = 0;
    while i < VectorTypePtrAllocator::size(Signature::types(signature)) {
        {
            let type_ = *VectorTypePtrAllocator::index_const(Signature::types(signature), i);
            let mut name = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_str_move(&raw mut name, c"p_".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut parameters, {
                        add_move(
                            t_3.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        rt::ok!(Type::tagglified_cpp_type_name(t.p(), type_));
                                        t.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_2.live()
                            },
                            &raw const name,
                        );
                        t_3.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(declared, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            rt::ok!(c_type_type(type_)),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(arguments, {
                        rt::ok!(BorderSignature::to_rust_type(t.p(), type_, &raw const name));
                        t.live()
                    });
                }
            } else {
                let mut result: optional<*const Type> = rt::ok!(match_lazy(type_));
                if result.to_bool() {
                    rt::local!(type_name, basic_string<i8>);
                    rt::ok!(Type::get_generated_t_node_type_name(
                        type_name,
                        *optional::<*const Type>::deref_mut(&raw mut result)
                    ));
                    let _type_name = rt::guard(type_name);
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(&raw mut parameters, {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_2.p(),
                                        {
                                            rt::ok!(Type::get_generated_type_name(t.p(), type_));
                                            t.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                &raw const name,
                            );
                            t_3.live()
                        });
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(declared, {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"const torque_runtime::LazyNode*".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        });
                    }
                    // It lives until the call is over.
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        rt::temp!(t_4, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(arguments, {
                            add_move_str(
                                t_4.p(),
                                {
                                    add_move(
                                        t_3.p(),
                                        {
                                            add_move_str(
                                                t_2.p(),
                                                {
                                                    add_str(
                                                        t.p(),
                                                        c"torque_runtime::LazyFunction<".as_ptr(),
                                                        type_name,
                                                    );
                                                    t.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_2.live()
                                        },
                                        &raw const name,
                                    );
                                    t_3.live()
                                },
                                c").get()".as_ptr(),
                            );
                            t_4.live()
                        });
                    }
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, basic_string<i8>);
                        VectorStringAllocator::push_back_move_move_8(&raw mut parameters, {
                            add_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_2.p(),
                                        {
                                            rt::ok!(Type::get_generated_type_name(t.p(), type_));
                                            t.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_2.live()
                                },
                                &raw const name,
                            );
                            t_3.live()
                        });
                    }
                    {
                        rt::local!(range, VectorStringAllocator);
                        rt::ok!(nodes_of(range, type_, &raw const name));
                        let _range = rt::guard(range);
                        for node in
                            rt::each(VectorStringAllocator::begin(range).__i, VectorStringAllocator::end(range).__i)
                        {
                            {
                                rt::temp!(t, basic_string<i8>);
                                VectorStringAllocator::push_back_move_move_8(declared, {
                                    <basic_string<i8>>::construct_with_s(t.p(), *NODE.p(), rt::zeroed!(allocator<i8>));
                                    t.live()
                                });
                            }
                            VectorStringAllocator::push_back_string_basic_string(arguments, node);
                        }
                    }
                }
            }
        }
        i += 1;
    }
    for label in rt::each(
        VectorLabelDeclaration::begin_const(&raw const (*signature).labels).__i,
        VectorLabelDeclaration::end_const(&raw const (*signature).labels).__i,
    ) {
        let mut name = rt::room!(basic_string<i8>);
        add_str(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name = rt::guard(&raw mut name);
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(&raw mut parameters, {
                add_str(t.p(), c"compiler::CodeAssemblerLabel* ".as_ptr(), &raw const name);
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::push_back_move_move_8(declared, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"compiler::CodeAssemblerLabel*".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
        }
        VectorStringAllocator::push_back_string_basic_string(arguments, &raw const name);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(&raw const (*label).types) {
            {
                let mut variable = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_move(
                        &raw mut variable,
                        {
                            add_str_string(t.p(), &raw const name, c"_parameter_".as_ptr());
                            t.live()
                        },
                        {
                            to_string_usize(t_2.p(), i);
                            t_2.live()
                        },
                    );
                }
                let _variable = rt::guard(&raw mut variable);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(&raw mut parameters, {
                        add_move(
                            t_4.p(),
                            {
                                add_move_str(
                                    t_3.p(),
                                    {
                                        add_str_move(t_2.p(), c"compiler::TypedCodeAssemblerVariable<".as_ptr(), {
                                            rt::ok!(Type::get_generated_t_node_type_name(
                                                t.p(),
                                                *VectorTypePtrAllocator::index_const(&raw const (*label).types, i)
                                            ));
                                            t.live()
                                        });
                                        t_2.live()
                                    },
                                    c">* ".as_ptr(),
                                );
                                t_3.live()
                            },
                            &raw const variable,
                        );
                        t_4.live()
                    });
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    VectorStringAllocator::push_back_move_move_8(declared, {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"compiler::CodeAssemblerVariable*".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    });
                }
                VectorStringAllocator::push_back_string_basic_string(arguments, &raw const variable);
            }
            i += 1;
        }
    }
    let type_ = (*signature).return_type;
    rt::local!(rust_name, basic_string<i8>);
    <basic_string<i8>>::construct_copy(rust_name, Callable::external_name(macro_ as *const Callable));
    let _rust_name = rt::guard(rust_name);
    rt::local!(rust_type, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(rust_type, c"void".as_ptr(), rt::zeroed!(allocator<i8>));
    let _rust_type = rt::guard(rust_type);
    rt::local!(return_type, basic_string<i8>);
    <basic_string<i8>>::construct_with_s(return_type, c"void".as_ptr(), rt::zeroed!(allocator<i8>));
    let _return_type = rt::guard(return_type);
    rt::local!(body, basic_string<i8>);
    <basic_string<i8>>::construct(body);
    let _body = rt::guard(body);
    if Type::is_void_or_never(type_) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::assign_move(body, {
                add_move_str(
                    t_5.p(),
                    {
                        add_move_move(
                            t_4.p(),
                            {
                                add_move_str(
                                    t_2.p(),
                                    {
                                        add_str(t.p(), c"  torque_rust::".as_ptr(), rust_name);
                                        t.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_2.live()
                            },
                            {
                                join(t_3.p(), arguments);
                                t_3.live()
                            },
                        );
                        t_4.live()
                    },
                    c");\n".as_ptr(),
                );
                t_5.live()
            });
        }
    } else if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
        <basic_string<i8>>::assign_str_2(rust_type, rt::ok!(c_type_type(type_)));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(return_type, {
                rt::ok!(Type::tagglified_cpp_type_name(t.p(), type_));
                t.live()
            });
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::assign_move(body, {
                add_move_str(
                    t_8.p(),
                    {
                        add_str_move(t_7.p(), c"  return ".as_ptr(), {
                            rt::ok!(BorderSignature::from_rust(t_6.p(), type_, {
                                add_move_str(
                                    t_5.p(),
                                    {
                                        add_move_move(
                                            t_4.p(),
                                            {
                                                add_move_str(
                                                    t_2.p(),
                                                    {
                                                        add_str(t.p(), c"torque_rust::".as_ptr(), rust_name);
                                                        t.live()
                                                    },
                                                    c"(".as_ptr(),
                                                );
                                                t_2.live()
                                            },
                                            {
                                                join(t_3.p(), arguments);
                                                t_3.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    c")".as_ptr(),
                                );
                                t_5.live()
                            }));
                            t_6.live()
                        });
                        t_7.live()
                    },
                    c";\n".as_ptr(),
                );
                t_8.live()
            });
        }
    } else {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(return_type, {
                rt::ok!(Type::get_generated_type_name(t.p(), type_));
                t.live()
            });
        }
        rt::local!(lowered, VectorTypePtrAllocator);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        if VectorTypePtrAllocator::size(lowered) > 1 {
            <basic_string<i8>>::add_assign_2(rust_name, c"_to".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(declared, {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"compiler::Node**".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(arguments, {
                    <basic_string<i8>>::construct_with_s(t.p(), c"nodes".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::assign_move(body, {
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_move(
                                t_7.p(),
                                {
                                    add_move_str(
                                        t_5.p(),
                                        {
                                            add_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_3.p(),
                                                        {
                                                            add_str_move(
                                                                t_2.p(),
                                                                c"  compiler::Node* nodes[".as_ptr(),
                                                                {
                                                                    to_string_usize(
                                                                        t.p(),
                                                                        VectorTypePtrAllocator::size(lowered),
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            t_2.live()
                                                        },
                                                        c"];\n  torque_rust::".as_ptr(),
                                                    );
                                                    t_3.live()
                                                },
                                                rust_name,
                                            );
                                            t_4.live()
                                        },
                                        c"(".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                {
                                    join(t_6.p(), arguments);
                                    t_6.live()
                                },
                            );
                            t_7.live()
                        },
                        c");\n".as_ptr(),
                    );
                    t_8.live()
                });
            }
            let mut next: usize = 0;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::add_assign(body, {
                    add_move_str(
                        t_3.p(),
                        {
                            add_str_move(t_2.p(), c"  return ".as_ptr(), {
                                rt::ok!(struct_of(t.p(), type_, &raw mut next));
                                t.live()
                            });
                            t_2.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_3.live()
                });
            }
        } else if Type::struct_supertype(type_).to_bool() {
            <basic_string<i8>>::assign_str_2(rust_type, *NODE.p());
            let mut next: usize = 0;
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::assign_move(body, {
                    add_move_str(
                        t_8.p(),
                        {
                            add_move_move(
                                t_7.p(),
                                {
                                    add_move_str(
                                        t_5.p(),
                                        {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_2.p(),
                                                        {
                                                            add_str(
                                                                t.p(),
                                                                c"  compiler::Node* nodes[] = {torque_rust::".as_ptr(),
                                                                rust_name,
                                                            );
                                                            t.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), arguments);
                                                    t_3.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c")};\n  return ".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                {
                                    rt::ok!(struct_of(t_6.p(), type_, &raw mut next));
                                    t_6.live()
                                },
                            );
                            t_7.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_8.live()
                });
            }
        } else {
            <basic_string<i8>>::assign_str_2(rust_type, *NODE.p());
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_7, basic_string<i8>);
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::assign_move(body, {
                    add_move_str(
                        t_8.p(),
                        {
                            add_str_move(t_7.p(), c"  return ".as_ptr(), {
                                rt::ok!(BorderSignature::typed(t_6.p(), type_, {
                                    add_move_str(
                                        t_5.p(),
                                        {
                                            add_move_move(
                                                t_4.p(),
                                                {
                                                    add_move_str(
                                                        t_2.p(),
                                                        {
                                                            add_str(t.p(), c"torque_rust::".as_ptr(), rust_name);
                                                            t.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), arguments);
                                                    t_3.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c")".as_ptr(),
                                    );
                                    t_5.live()
                                }));
                                t_6.live()
                            });
                            t_7.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_8.live()
                });
            }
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
                                                            print_string(
                                                                print_str(cc, c"namespace torque_rust {\n".as_ptr()),
                                                                rust_type,
                                                            ),
                                                            c" ".as_ptr(),
                                                        ),
                                                        rust_name,
                                                    ),
                                                    c"(".as_ptr(),
                                                ),
                                                {
                                                    join(t.p(), declared);
                                                    t.live()
                                                },
                                            ),
                                            c");\n}\n".as_ptr(),
                                        ),
                                        return_type,
                                    ),
                                    c" TorqueGeneratedExportedMacrosAssembler::".as_ptr(),
                                ),
                                Callable::readable_name(macro_ as *const Callable),
                            ),
                            c"(".as_ptr(),
                        ),
                        {
                            join(t_2.p(), &raw const parameters);
                            t_2.live()
                        },
                    ),
                    c") {\n".as_ptr(),
                ),
                body,
            ),
            c"}\n".as_ptr(),
        );
    }
}

impl RustBorder {
    // ---------------------------------------------------------------------------
    // Constexpr values.

    pub unsafe fn type_name(ret: *mut basic_string<i8>, type_: *const Type) {
        if !((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
            <basic_string<i8>>::construct_with_s(
                ret,
                if rt::ok!(match_lazy(type_)).to_bool() { rt::literal(b"Lazy\0") } else { rt::literal(b"Node\0") }
                    as *const i8,
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        match rt::ok!(kind_of(type_)) {
            ConstexprKind::Integer => {
                <basic_string<i8>>::construct_with_s(ret, c"isize".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Literal => {
                <basic_string<i8>>::construct_with_s(ret, c"i128".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Bool => {
                <basic_string<i8>>::construct_with_s(ret, c"bool".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Float => {
                <basic_string<i8>>::construct_with_s(ret, c"f64".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::String => {
                <basic_string<i8>>::construct_with_s(ret, c"Str".as_ptr(), rt::zeroed!(allocator<i8>));
            }
        }
    }

    /// Rust text for a constexpr value that is given as C++.
    pub unsafe fn constant(ret: *mut basic_string<i8>, type_: *const Type, cpp: *const basic_string<i8>) {
        if eq_str(cpp, c"true".as_ptr()) || eq_str(cpp, c"false".as_ptr()) {
            <basic_string<i8>>::construct_copy(ret, cpp);
            return;
        }
        let kind: ConstexprKind = rt::ok!(kind_of(type_));
        if matches!(kind, ConstexprKind::Integer | ConstexprKind::Literal)
            && <basic_string<i8>>::find_first_not_of(cpp, c"0123456789".as_ptr(), 0) == usize::MAX
        {
            <basic_string<i8>>::construct_copy(ret, cpp);
            return;
        }
        // Rust can't name a constant that points to a string, and C++ has no
        // constexpr IntegerLiteral.
        let is_function = matches!(kind, ConstexprKind::String | ConstexprKind::Literal)
            || <basic_string<i8>>::find_str(cpp, c"ca_".as_ptr(), 0) != usize::MAX
            || <basic_string<i8>>::find_str(cpp, c"state_".as_ptr(), 0) != usize::MAX;
        rt::local!(base_name, basic_string<i8>);
        name_of_constant(base_name, cpp);
        let _base_name = rt::guard(base_name);
        rt::local!(name, basic_string<i8>);
        <basic_string<i8>>::construct_copy(name, base_name);
        let _name = rt::guard(name);
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        let mut i: i32 = 2;
        loop {
            {
                let mut definition = rt::room!(basic_string<i8>);
                if is_function {
                    constant_function(&raw mut definition, kind, name, cpp);
                } else {
                    constant_definition(&raw mut definition, kind, name, cpp);
                }
                let _definition = rt::guard(&raw mut definition);
                let PairStringValueTypeTreeIteratorMapIteratorString { first: it, second: is_new } = {
                    rt::temp!(t, PairStringBasicStringConstStringBasicStringConst);
                    MapStringBasicStringString::insert_string_2::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
                        if is_function { &raw mut (*border).functions } else { &raw mut (*border).constants },
                        {
                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_string_ref_string_ref(
                                t.p(),
                                name,
                                &raw mut definition,
                            );
                            t.live()
                        },
                    )
                };
                if is_new
                    || string::eq(
                        &raw const (*__map_iterator::<TreeIteratorStringBasicStringConst>::arrow(&raw const it)).second,
                        &raw const definition,
                    )
                {
                    break;
                }
                {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    <basic_string<i8>>::assign_move(name, {
                        add_move_move(
                            t_3.p(),
                            {
                                add_str_string(t_2.p(), base_name, c"_".as_ptr());
                                t_2.live()
                            },
                            {
                                to_string(t_4.p(), i);
                                t_4.live()
                            },
                        );
                        t_3.live()
                    });
                }
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str(t.p(), c"border::".as_ptr(), name);
                    t.live()
                },
                if is_function { c"(state_)".as_ptr() } else { rt::EMPTY.as_ptr() },
            );
        }
    }

    pub unsafe fn enumerator(ret: *mut basic_string<i8>, cpp: *const basic_string<i8>) {
        rt::ok!(Self::constant(ret, rt::ok!(TypeOracle::get_const_int31_type()), cpp));
    }

    pub unsafe fn builtin_id(ret: *mut basic_string<i8>, name: *const basic_string<i8>) {
        add_str(ret, c"builtin::".as_ptr(), name);
    }

    pub unsafe fn literal(ret: *mut basic_string<i8>, value: *const IntegerLiteral) {
        {
            rt::temp!(t, basic_string<i8>);
            add_str_move(ret, if (*value).is_negative() { c"-".as_ptr() } else { rt::EMPTY.as_ptr() }, {
                to_string_usize(t.p(), (*value).absolute_value());
                t.live()
            });
        }
    }

    pub unsafe fn literal_f64(ret: *mut basic_string<i8>, value: f64) {
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        basic_ostream::shl_f64(
            print___iom_t5(
                (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                setprecision(15 + 1),
            ),
            value,
        );
        basic_stringstream::str(ret, s);
        let _text = rt::guard(ret);
        if <basic_string<i8>>::find_first_of(ret, c".e".as_ptr(), 0) == usize::MAX {
            <basic_string<i8>>::add_assign_2(ret, c".0".as_ptr());
        }
        core::mem::forget(_text);
    }

    pub unsafe fn string_literal(ret: *mut basic_string<i8>, quoted: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            add_move_str(
                ret,
                {
                    add_str(t.p(), c"c".as_ptr(), quoted);
                    t.live()
                },
                c".as_ptr()".as_ptr(),
            );
        }
    }

    /// The C++ literal in the Rust one.
    pub unsafe fn quoted_string(ret: *mut basic_string<i8>, rust: *const basic_string<i8>) {
        let begin: usize = <basic_string<i8>>::find_2(rust, b'"' as i8, 0);
        let end: usize = <basic_string<i8>>::rfind_2(rust, b'"' as i8, usize::MAX);
        check!(begin != usize::MAX && begin < end, c"begin != std::string::npos && begin < end");
        <basic_string<i8>>::substr(ret, rust, begin, end.wrapping_sub(begin).wrapping_add(1));
    }

    pub unsafe fn convert(
        ret: *mut basic_string<i8>,
        to: *const Type,
        from: *const Type,
        rust: *const basic_string<i8>,
    ) {
        let kind: ConstexprKind = rt::ok!(kind_of(to));
        if kind == rt::ok!(kind_of(from)) {
            <basic_string<i8>>::construct_copy(ret, rust);
            return;
        }
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" as isize)".as_ptr(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" as i128)".as_ptr(),
                );
            }
            ConstexprKind::Bool => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" != 0)".as_ptr(),
                );
            }
            ConstexprKind::Float => {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    ret,
                    {
                        add_str(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" as f64)".as_ptr(),
                );
            }
            ConstexprKind::String => {
                {
                    report_error_i8_6::<16, Type, 13>(
                        rt::literal(b"cannot convert \0"),
                        from,
                        rt::literal(b" to a string\0"),
                    );
                    return rt::nothing();
                };
            }
        }
    }

    pub unsafe fn static_cast(
        ret: *mut basic_string<i8>,
        to: *const Type,
        from: *const Type,
        rust: *const basic_string<i8>,
    ) {
        rt::local!(converted, basic_string<i8>);
        rt::ok!(Self::convert(converted, to, from, rust));
        let _converted = rt::guard(converted);
        for at_1 in rt::each_in(STATIC_CAST_NARROW.p()) {
            let parts = at_1;
            let name = &raw const (*parts).first;
            let rust_name = &raw const (*parts).second;
            if {
                rt::temp!(t, basic_string<i8>);
                eq(
                    *name,
                    <basic_string<i8>>::to_string_view({
                        rt::ok!(((**(to as *const *const TypeVtable)).get_constexpr_generated_type_name)(t.p(), to));
                        t.live()
                    }),
                )
            } {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    add_move_str(
                        ret,
                        {
                            add_move_str(
                                t_2.p(),
                                {
                                    add_move_str(
                                        t_3.p(),
                                        {
                                            add_str(t.p(), c"(".as_ptr(), converted);
                                            t.live()
                                        },
                                        c" as ".as_ptr(),
                                    );
                                    t_3.live()
                                },
                                *rust_name,
                            );
                            t_2.live()
                        },
                        c" as isize)".as_ptr(),
                    );
                }
                return;
            }
        }
        <basic_string<i8>>::construct_copy(ret, converted);
    }
}

pub static STATIC_CAST_NARROW: rt::Const<[PairStringViewBasicStringViewStr; 8]> = rt::Const::new([
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"int8_t".as_ptr(),
            __size: 6,
            _of: std::marker::PhantomData,
        },
        second: c"i8".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"uint8_t".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"u8".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"int16_t".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"i16".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"uint16_t".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"u16".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"char16_t".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"u16".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"int32_t".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"i32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"int31_t".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        second: c"i32".as_ptr(),
    },
    PairStringViewBasicStringViewStr {
        first: basic_string_view::<i8, CharTraitsI8> {
            __data: c"uint32_t".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        second: c"u32".as_ptr(),
    },
]);

// ---------------------------------------------------------------------------
// The border and the files.

/// Of several macros with one name, the one with the fewest parameters keeps it.
/// Others say how many they have, or if that isn't enough, of which types those
/// are that differ: `Allocate_2`, `IntPtrConstant_constexpr_int32`. So a new one
/// hardly ever changes another's name. Two declarations of the same macro are
/// one function.
pub unsafe fn name_overloads(
    name: *const basic_string<i8>,
    macros: *mut VectorExternMacro,
    names: *mut MapStringBasicStringExternMacro,
) {
    let mut types = NameOverloadsClosure_3 { _empty: 0 };
    let mut are_same = NameOverloadsClosure_5 { types: &raw mut types };
    let name_of = NameOverloadsClosure_6 { _empty: 0 };
    rt::scoped!(VectorExternMacro, overloads = VectorExternMacro::new());
    for mut macro_ in rt::values(VectorExternMacro::begin(macros).__i, VectorExternMacro::end(macros).__i) {
        if none_of_wrap_iter::<*mut *const ExternMacro, NameOverloadsClosure_4>(
            VectorExternMacro::begin(&raw mut overloads),
            VectorExternMacro::end(&raw mut overloads),
            NameOverloadsClosure_4 { are_same: &raw mut are_same, macro_: &raw mut macro_ },
        ) {
            VectorExternMacro::push_back_4(&raw mut overloads, macro_);
        }
    }
    stable_sort(
        VectorExternMacro::begin(&raw mut overloads),
        VectorExternMacro::end(&raw mut overloads),
        NameOverloadsClosure { types: &raw mut types },
    );
    let first: *const VectorTypePtrAllocator =
        NameOverloadsClosure_3::call(&raw const types, *VectorExternMacro::index(&raw mut overloads, 0));
    rt::scoped!(UnorderedSetString, taken = UnorderedSetString::new());
    for overload in
        rt::values(VectorExternMacro::begin(&raw mut overloads).__i, VectorExternMacro::end(&raw mut overloads).__i)
    {
        let own: *const VectorTypePtrAllocator = NameOverloadsClosure_3::call(&raw const types, overload);
        rt::local!(other_types, basic_string<i8>);
        <basic_string<i8>>::construct(other_types);
        let _other_types = rt::guard(other_types);
        rt::local!(all_types, basic_string<i8>);
        <basic_string<i8>>::construct(all_types);
        let _all_types = rt::guard(all_types);
        let mut i: usize = 0;
        while i < VectorTypePtrAllocator::size(own) {
            if i >= VectorTypePtrAllocator::size(first)
                || *VectorTypePtrAllocator::index_const(own, i) != *VectorTypePtrAllocator::index_const(first, i)
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::add_assign(other_types, {
                        rt::ok!(NameOverloadsClosure_6::call(
                            t.p(),
                            &raw const name_of,
                            *VectorTypePtrAllocator::index_const(own, i)
                        ));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::add_assign(all_types, {
                    rt::ok!(NameOverloadsClosure_6::call(
                        t.p(),
                        &raw const name_of,
                        *VectorTypePtrAllocator::index_const(own, i)
                    ));
                    t.live()
                });
            }
            i += 1;
        }
        let is_only_one_of_its_size = count_if::<__wrap_iter<*mut *const ExternMacro>, NameOverloadsClosure_2>(
            VectorExternMacro::begin(&raw mut overloads),
            VectorExternMacro::end(&raw mut overloads),
            NameOverloadsClosure_2 { types: &raw mut types, own },
        ) == 1;
        rt::local!(full_name, basic_string<i8>);
        <basic_string<i8>>::construct(full_name);
        let _full_name = rt::guard(full_name);
        {
            rt::temp!(t, [basic_string<i8>; 3]);
            let range: initializer_list<basic_string<i8>> = {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                {
                    let a = t.p() as *mut basic_string<i8>;
                    if is_only_one_of_its_size && overload != *VectorExternMacro::index(&raw mut overloads, 0) {
                        add_str_move(a, c"_".as_ptr(), {
                            to_string_usize(t_2.p(), VectorTypePtrAllocator::size(own));
                            t_2.live()
                        });
                    } else {
                        <basic_string<i8>>::construct_copy(a, other_types);
                    }
                    let _part = rt::part(a);
                    <basic_string<i8>>::construct_copy(a.add(1), all_types);
                    let _part_2 = rt::part(a.add(1));
                    add_move_move(
                        a.add(2),
                        {
                            add_str_string(t_3.p(), all_types, c"_to".as_ptr());
                            t_3.live()
                        },
                        {
                            rt::ok!(NameOverloadsClosure_6::call(
                                t_4.p(),
                                &raw const name_of,
                                (*Callable::signature(overload as *const Callable)).return_type
                            ));
                            t_4.live()
                        },
                    );
                }
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 3 }
            };
            for what in rt::each(range.begin(), range.end()) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::assign_move(full_name, {
                        add(t_2.p(), name, what);
                        t_2.live()
                    });
                }
                if UnorderedSetString::insert_x_string(&raw mut taken, full_name).second {
                    break;
                }
            }
        }
        for macro_ in rt::values(VectorExternMacro::begin(macros).__i, VectorExternMacro::end(macros).__i) {
            if NameOverloadsClosure_5::call(&raw const are_same, macro_, overload) {
                <basic_string<i8>>::assign_str_str_2(
                    MapStringBasicStringExternMacro::index_3(names, &raw const macro_),
                    full_name,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_3 {
    pub _empty: u8,
}

impl NameOverloadsClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, macro_: *const ExternMacro) -> *const VectorTypePtrAllocator {
        &raw const (*Callable::signature(macro_ as *const Callable)).parameter_types.types
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_5 {
    pub types: *mut NameOverloadsClosure_3,
}

impl NameOverloadsClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool {
        vector::eq(NameOverloadsClosure_3::call((*this).types, a), NameOverloadsClosure_3::call((*this).types, b))
            && (*Callable::signature(a as *const Callable)).return_type
                == (*Callable::signature(b as *const Callable)).return_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_6 {
    pub _empty: u8,
}

impl NameOverloadsClosure_6 {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, type_: *const Type) {
        // Not every constexpr type has a simple name.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(ret, c"_".as_ptr(), {
                name_for(t_2.p(), {
                    if ((**(type_ as *const *const TypeVtable)).is_constexpr)(type_) {
                        rt::ok!(Type::to_string(t.p(), type_));
                    } else {
                        rt::ok!(Type::simple_name(t.p(), type_));
                    }
                    t.live()
                });
                t_2.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_4 {
    pub are_same: *mut NameOverloadsClosure_5,
    pub macro_: *mut *const ExternMacro,
}

impl NameOverloadsClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool {
        NameOverloadsClosure_5::call((*this).are_same, it, *(*this).macro_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure {
    pub types: *mut NameOverloadsClosure_3,
}

impl NameOverloadsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool {
        VectorTypePtrAllocator::size(NameOverloadsClosure_3::call((*this).types, a))
            < VectorTypePtrAllocator::size(NameOverloadsClosure_3::call((*this).types, b))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_2 {
    pub types: *mut NameOverloadsClosure_3,
    pub own: *const VectorTypePtrAllocator,
}

impl NameOverloadsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool {
        VectorTypePtrAllocator::size(NameOverloadsClosure_3::call((*this).types, it))
            == VectorTypePtrAllocator::size((*this).own)
    }
}

impl minimize_command::Call<*const ExternMacro, bool, 0, (), 0> for NameOverloadsClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool { NameOverloadsClosure_4::call(this, it) }
}

impl tunable::Call<*const ExternMacro, *const ExternMacro, bool> for NameOverloadsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool {
        NameOverloadsClosure::call(this, a, b)
    }
}

impl minimize_command::Call<*const ExternMacro, bool, 0, (), 0> for NameOverloadsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool { NameOverloadsClosure_2::call(this, it) }
}

impl RustBorder {
    /// Functions of the border.
    pub unsafe fn extern_macro_name(ret: *mut basic_string<i8>, macro_: *const ExternMacro) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        if MapStringBasicStringExternMacro::empty(&raw const (*border).extern_macro_names) {
            rt::local!(overloads, MapExternMacro);
            MapExternMacro::construct(overloads);
            let _overloads = rt::guard(overloads);
            let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
            for declarable in rt::each(
                VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
                VectorDeclarableUniquePtrAllocator::end_const(range).__i,
            ) {
                let it: *mut ExternMacro = ExternMacro::dynamic_cast((*declarable).get());
                if !it.is_null() {
                    VectorExternMacro::push_back_4(
                        MapExternMacro::index_string(overloads, Callable::external_name(it as *const Callable)),
                        it,
                    );
                }
            }
            let mut begin: __map_iterator<TreeIteratorExternMacro> = MapExternMacro::begin(overloads);
            let end: __map_iterator<TreeIteratorExternMacro> = MapExternMacro::end(overloads);
            while ne::<
                basic_string<i8>,
                VectorExternMacro,
                __tree_node<ValueTypeExternMacro, PairStringBasicStringConstExternMacro>,
            >(begin, end)
            {
                let parts: *mut PairStringBasicStringConstExternMacro =
                    __map_iterator::<TreeIteratorExternMacro>::deref(&raw const begin);
                let name = &raw const (*parts).first;
                let macros = &raw mut (*parts).second;
                rt::ok!(name_overloads(name, macros, &raw mut (*border).extern_macro_names));
                __map_iterator::<TreeIteratorExternMacro>::inc(&raw mut begin);
            }
        }
        let name = MapStringBasicStringExternMacro::at_k_extern_macro(
            &raw mut (*border).extern_macro_names,
            &raw const macro_,
        ) as *const basic_string<i8>;
        if !MapStringBasicStringString::contains(&raw const (*border).functions, name) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::ok!(extern_macro_function(t.p(), name, macro_));
                let a = t.live();
                <basic_string<i8>>::assign_move(
                    MapStringBasicStringString::index_string_2::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
                        &raw mut (*border).functions,
                        name,
                    ),
                    a,
                );
            }
        }
        <basic_string<i8>>::construct_copy(ret, name);
    }

    pub unsafe fn typed_function(
        ret: *mut basic_string<i8>,
        name: *const basic_string<i8>,
        type_: *const basic_string<i8>,
    ) {
        let mut full_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_move(
                &raw mut full_name,
                {
                    add_str_string(t.p(), name, c"_".as_ptr());
                    t.live()
                },
                {
                    name_for(t_2.p(), type_);
                    t_2.live()
                },
            );
        }
        let _full_name = rt::guard(&raw mut full_name);
        {
            rt::temp!(t, basic_string<i8>);
            typed_function_definition(t.p(), &raw const full_name, name, type_);
            let a = t.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringString::index_string_2::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
                    &raw mut (*ContextualVariable::<Self, Self>::get()).functions,
                    &raw const full_name,
                ),
                a,
            );
        }
        add_str(ret, c"border::".as_ptr(), &raw const full_name);
    }
}

/// `src/builtins/array-at.tq` is `builtins/array_at.rs`, the module
/// `builtins::array_at`.
pub unsafe fn module_path(ret: *mut VectorStringAllocator, source: SourceId) {
    rt::local!(path, basic_string<i8>);
    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(path, source));
    let _path = rt::guard(path);
    if <basic_string<i8>>::starts_with_str(path, c"src/".as_ptr()) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(path, {
                <basic_string<i8>>::substr(t.p(), path, 4, usize::MAX);
                t.live()
            });
        }
    }
    replace(<basic_string<i8>>::begin(path), <basic_string<i8>>::end(path), &(b'-' as i8), &(b'_' as i8));
    *ret = VectorStringAllocator::new();
    let _parts = rt::guard(ret);
    rt::local!(s, basic_stringstream);
    basic_stringstream::construct_with_s(s, path, ios_base::IN | ios_base::OUT);
    let _s = rt::guard(s);
    {
        rt::local!(part, basic_string<i8>);
        <basic_string<i8>>::construct(part);
        let _part = rt::guard(part);
        while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
            rt::ok!(getline_with_dlm(s as *mut basic_istream, part, b'/' as i8)),
            -3,
        )) {
            // The keywords of Rust that are no keywords of Torque.
            if MODULE_PATH_KEYWORDS_GUARD.begin() {
                {
                    rt::temp!(t, [basic_string<i8>; 23]);
                    UnorderedSetString::construct_from_string(
                        MODULE_PATH_KEYWORDS.start(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(
                                        a,
                                        c"async".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"await".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(2),
                                        c"crate".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(3),
                                        c"dyn".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(4),
                                        c"enum".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(5),
                                        c"fn".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(6),
                                        c"impl".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(7),
                                        c"in".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(8),
                                        c"loop".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(9),
                                        c"match".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(10),
                                        c"mod".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(11),
                                        c"move".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(12),
                                        c"mut".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(13),
                                        c"pub".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(14),
                                        c"ref".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(15),
                                        c"self".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(16),
                                        c"static".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(17),
                                        c"struct".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(18),
                                        c"super".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(19),
                                        c"trait".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(20),
                                        c"unsafe".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(21),
                                        c"use".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(22),
                                        c"where".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 23,
                        },
                    );
                }
                rt::at_exit!(MODULE_PATH_KEYWORDS.start());
                MODULE_PATH_KEYWORDS_GUARD.end();
            }
            {
                rt::temp!(t, basic_string<i8>);
                VectorStringAllocator::push_back_move_move_8(ret, {
                    if UnorderedSetString::contains_string(MODULE_PATH_KEYWORDS.p(), part) {
                        add_str_string(t.p(), part, c"_".as_ptr());
                    } else {
                        <basic_string<i8>>::construct_copy(t.p(), part);
                    }
                    t.live()
                });
            }
        }
    }
    core::mem::forget(_parts);
}

/// The keywords of Rust that are no keywords of Torque.
pub static MODULE_PATH_KEYWORDS: rt::Late<UnorderedSetString> = rt::Late::zeroed();

pub static MODULE_PATH_KEYWORDS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn joined(
    ret: *mut basic_string<i8>,
    parts: *const VectorStringAllocator,
    count: usize,
    separator: *const basic_string<i8>,
) {
    <basic_string<i8>>::construct(ret);
    let _text = rt::guard(ret);
    for i in 0..count {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::add_assign(ret, {
                add(
                    t_2.p(),
                    {
                        if i != 0 {
                            <basic_string<i8>>::construct_copy(t.p(), separator);
                        } else {
                            <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        }
                        t.live()
                    },
                    VectorStringAllocator::index_const(parts, i),
                );
                t_2.live()
            });
        }
    }
    core::mem::forget(_text);
}

impl RustBorder {
    /// The code for a .tq file.
    pub unsafe fn add_file(source: SourceId, code: *const basic_string<i8>) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        rt::local!(path, VectorStringAllocator);
        rt::ok!(module_path(path, source));
        let _path = rt::guard(path);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move(
                t_3.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(
                                t.p(),
                                c"// Written by Torque from ".as_ptr(),
                                SourceFileMap::path_from_v8_root(source),
                            );
                            t.live()
                        },
                        c".\nuse crate::torque_generated::*;\nuse crate::torque_runtime::*;\n\n".as_ptr(),
                    );
                    t_2.live()
                },
                code,
            );
            let a = t_3.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringString::index_move_string(&raw mut (*border).files, {
                    add_move_str(
                        t_5.p(),
                        {
                            joined(t_6.p(), path, VectorStringAllocator::size(path), {
                                <basic_string<i8>>::construct_with_s(
                                    t_4.p(),
                                    c"/".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_4.live()
                            });
                            t_6.live()
                        },
                        c".rs".as_ptr(),
                    );
                    t_5.live()
                }),
                a,
            );
        }
        // Its place in the tree of modules.
        let mut i: usize = VectorStringAllocator::size(path);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            let parent: *mut basic_string<i8> = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                MapStringBasicStringString::index_move_string(&raw mut (*border).files, {
                    add_move_str(
                        t_3.p(),
                        {
                            joined(t_2.p(), path, i, {
                                <basic_string<i8>>::construct_with_s(t.p(), c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        if i != 0 { c"/mod.rs".as_ptr() } else { c"mod.rs".as_ptr() },
                    );
                    t_3.live()
                })
            };
            let mut declaration = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                add_move_str(
                    &raw mut declaration,
                    {
                        add_str(t.p(), c"pub mod ".as_ptr(), VectorStringAllocator::index_const(path, i));
                        t.live()
                    },
                    c";\n".as_ptr(),
                );
            }
            let _declaration = rt::guard(&raw mut declaration);
            if <basic_string<i8>>::find(parent, &raw const declaration, 0) != usize::MAX {
                break;
            }
            <basic_string<i8>>::add_assign(parent, &raw const declaration);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            add_move_str(
                t_4.p(),
                {
                    add_str_move(t_3.p(), c"pub use ".as_ptr(), {
                        joined(t_2.p(), path, VectorStringAllocator::size(path), {
                            <basic_string<i8>>::construct_with_s(t.p(), c"::".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                },
                c"::*;\n".as_ptr(),
            );
            let a = t_4.live() as *const basic_string<i8>;
            <basic_string<i8>>::add_assign(
                MapStringBasicStringString::index_move_string(&raw mut (*border).files, {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"mod.rs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                }),
                a,
            );
        }
        rt::local!(prefix, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(prefix, c"border::".as_ptr(), rt::zeroed!(allocator<i8>));
        let _k_prefix = rt::guard(prefix);
        let mut at: usize = <basic_string<i8>>::find(code, prefix, 0);
        while at != usize::MAX {
            at = at.wrapping_add(<basic_string<i8>>::size(prefix));
            let mut end = at;
            while isalnum(*<basic_string<i8>>::index(code, end) as u8 as i32) != 0
                || *<basic_string<i8>>::index(code, end) as u8 == b'_'
            {
                end = end.wrapping_add(1);
            }
            {
                rt::temp!(t, basic_string<i8>);
                SetStringString::insert_move_string(&raw mut (*border).used, {
                    <basic_string<i8>>::substr(t.p(), code, at, end.wrapping_sub(at));
                    t.live()
                });
            }
            at = <basic_string<i8>>::find(code, prefix, at);
        }
    }
}

/// A list for a macro in port/modules/: it puts its lines behind those that it
/// is given, and calls the next macro with all of them.
pub unsafe fn write_rust_list(out: *mut basic_ostream, name: *const basic_string<i8>, lines: *const basic_string<i8>) {
    print_str(
        print_string(
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(out, c"\nmacro_rules! ".as_ptr()), name),
                        c" {\n    ([$($next:tt)+] $($before:tt)*) => { $($next)+! { $($before)*\n".as_ptr(),
                    ),
                    lines,
                ),
                c"    } };\n}\npub(crate) use ".as_ptr(),
            ),
            name,
        ),
        c";\n".as_ptr(),
    );
}

/// The function of MachineType that gives it, as machine_type_string() in
/// implementation-visitor.cc and MachineTypeOf<> in tnode.h have it.
pub unsafe fn machine_type_name(ret: *mut basic_string<i8>, type_: *const Type) {
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_smi_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"TaggedSigned".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_heap_object_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if ((**(type_ as *const *const TypeVtable)).is_subtype_of)(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        <basic_string<i8>>::construct_with_s(ret, c"AnyTagged".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if MACHINE_TYPE_NAME_UNTAGGED_GUARD.begin() {
        {
            rt::temp!(t, [PairStringBasicStringConstStringBasicStringConst; 17]);
            UnorderedMapStringBasicStringString::construct(
                MACHINE_TYPE_NAME_UNTAGGED.start(),
                initializer_list::<PairStringBasicStringConstStringBasicStringConst> {
                    __begin: {
                        {
                            let a = t.p() as *mut PairStringBasicStringConstStringBasicStringConst;
                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<6, 6>(
                                a,
                                rt::literal(b"BoolT\0"),
                                rt::literal(b"Int32\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<6, 5>(
                                a.add(1),
                                rt::literal(b"Int8T\0"),
                                rt::literal(b"Int8\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<7, 6>(
                                a.add(2),
                                rt::literal(b"Uint8T\0"),
                                rt::literal(b"Uint8\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<7, 6>(
                                a.add(3),
                                rt::literal(b"Int16T\0"),
                                rt::literal(b"Int16\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<8, 7>(
                                a.add(4),
                                rt::literal(b"Uint16T\0"),
                                rt::literal(b"Uint16\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<7, 6>(
                                a.add(5),
                                rt::literal(b"Int32T\0"),
                                rt::literal(b"Int32\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<8, 7>(
                                a.add(6),
                                rt::literal(b"Uint32T\0"),
                                rt::literal(b"Uint32\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<7, 6>(
                                a.add(7),
                                rt::literal(b"Int64T\0"),
                                rt::literal(b"Int64\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<8, 7>(
                                a.add(8),
                                rt::literal(b"Uint64T\0"),
                                rt::literal(b"Uint64\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<21, 6>(
                                a.add(9),
                                rt::literal(b"AdditiveSafeIntegerT\0"),
                                rt::literal(b"Int64\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<8, 7>(
                                a.add(10),
                                rt::literal(b"IntPtrT\0"),
                                rt::literal(b"IntPtr\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<9, 8>(
                                a.add(11),
                                rt::literal(b"UintPtrT\0"),
                                rt::literal(b"UintPtr\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<8, 8>(
                                a.add(12),
                                rt::literal(b"RawPtrT\0"),
                                rt::literal(b"Pointer\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<16, 7>(
                                a.add(13),
                                rt::literal(b"Float16RawBitsT\0"),
                                rt::literal(b"Uint16\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<9, 8>(
                                a.add(14),
                                rt::literal(b"Float32T\0"),
                                rt::literal(b"Float32\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<9, 8>(
                                a.add(15),
                                rt::literal(b"Float64T\0"),
                                rt::literal(b"Float64\0"),
                            );

                            PairStringBasicStringConstStringBasicStringConst::construct_with_u1_i8_i8::<9, 8>(
                                a.add(16),
                                rt::literal(b"Simd128T\0"),
                                rt::literal(b"Simd128\0"),
                            );
                        }
                        t.live()
                    } as *const PairStringBasicStringConstStringBasicStringConst,
                    __size: 17,
                },
            );
        }
        rt::at_exit!(MACHINE_TYPE_NAME_UNTAGGED.start());
        MACHINE_TYPE_NAME_UNTAGGED_GUARD.end();
    }
    let it: __hash_map_const_iterator<HashConstIteratorString_2> = {
        rt::temp!(t, basic_string<i8>);
        UnorderedMapStringBasicStringString::find_const_string(MACHINE_TYPE_NAME_UNTAGGED.p(), {
            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
            t.live()
        })
    };
    if eq_hash_const_iterator::<basic_string<i8>, basic_string<i8>>(
        it,
        UnorderedMapStringBasicStringString::end_const(MACHINE_TYPE_NAME_UNTAGGED.p()),
    ) {
        {
            report_error_5::<[i8; 48], Type>(rt::literal(b"no MachineType in Rust for a parameter of type \0"), type_);
            return rt::nothing();
        };
    }
    <basic_string<i8>>::construct_copy(ret, &raw const (*it.arrow()).second);
}

pub static MACHINE_TYPE_NAME_UNTAGGED: rt::Late<UnorderedMapStringBasicStringString> = rt::Late::zeroed();

pub static MACHINE_TYPE_NAME_UNTAGGED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// What Torque adds to the lists of all builtins and all descriptors, like
/// builtin-definitions.h.
pub unsafe fn builtin_lists(ret: *mut basic_string<i8>) {
    rt::local!(builtins, basic_stringstream);
    basic_stringstream::construct(builtins);
    let _builtins = rt::guard(builtins);
    rt::local!(descriptors, basic_stringstream);
    basic_stringstream::construct(descriptors);
    let _descriptors = rt::guard(descriptors);
    let mut line = rt::room!(basic_string<i8>);
    {
        rt::temp!(t, basic_string<i8>);
        add_move_str(
            &raw mut line,
            {
                <basic_string<i8>>::construct_with_s(t.p(), *INDENT.p(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            *INDENT.p(),
        );
    }
    let _k_line = rt::guard(&raw mut line);
    let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
    for declarable in rt::each(
        VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
        VectorDeclarableUniquePtrAllocator::end_const(range).__i,
    ) {
        let builtin = Builtin::dynamic_cast((*declarable).get()) as *const Builtin;
        if builtin.is_null() || Callable::is_external(builtin as *const Callable) {
            continue;
        }
        let name: *const basic_string<i8> = Callable::external_name(builtin as *const Callable);
        print_str(
            print_string(
                print_str(
                    print_string(
                        (builtins as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &raw const line,
                    ),
                    if Builtin::is_stub(builtin) { rt::literal(b"TFC(\0") } else { rt::literal(b"TFJ(\0") }
                        as *const i8,
                ),
                name,
            ),
            c", ".as_ptr(),
        );
        if Builtin::is_stub(builtin) {
            print_string(
                (builtins as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                name,
            );
            print_string(
                print_string(
                    (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    &raw const line,
                ),
                name,
            );
            if !Builtin::has_custom_interface_descriptor(builtin) {
                let signature: *const Signature = Callable::signature(builtin as *const Callable);
                let has_context: bool = rt::ok!(Signature::has_context_parameter(signature));
                rt::local!(results, VectorTypePtrAllocator);
                rt::ok!(lower_type(results, (*signature).return_type));
                let _results = rt::guard(results);
                print_str(
                    print_str(
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c"(".as_ptr(),
                                ),
                                VectorTypePtrAllocator::size(results),
                            ),
                            c", ".as_ptr(),
                        ),
                        if has_context { c"true".as_ptr() } else { c"false".as_ptr() },
                    ),
                    c",".as_ptr(),
                );
                {
                    for type_ in rt::values(
                        VectorTypePtrAllocator::begin_const(results).__i,
                        VectorTypePtrAllocator::end_const(results).__i,
                    ) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c" ".as_ptr(),
                                ),
                                {
                                    rt::ok!(machine_type_name(t.p(), type_));
                                    t.live()
                                },
                            );
                        }
                    }
                }
                let parameters = &raw const (*signature).parameter_types.types;
                {
                    let mut i = if has_context { 1i32 } else { 0i32 } as usize;
                    while i < VectorTypePtrAllocator::size(parameters) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_string(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                        as *mut basic_ostream,
                                    c" ".as_ptr(),
                                ),
                                {
                                    rt::ok!(machine_type_name(
                                        t.p(),
                                        *VectorTypePtrAllocator::index_const(parameters, i)
                                    ));
                                    t.live()
                                },
                            );
                        }
                        i += 1;
                    }
                }
                print_str(
                    (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    c")".as_ptr(),
                );
            }
            print_str(
                (descriptors as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n".as_ptr(),
            );
        } else if Builtin::is_var_args_java_script(builtin) {
            print_str(
                (builtins as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"kDontAdaptArgumentsSentinel".as_ptr(),
            );
        } else {
            print_str(
                basic_ostream::shl_usize(
                    print_str(
                        (builtins as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"JSParameterCount(".as_ptr(),
                    ),
                    Signature::explicit_count(Callable::signature(builtin as *const Callable)),
                ),
                c")".as_ptr(),
            );
        }
        print_str(
            (builtins as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c")\n".as_ptr(),
        );
    }
    rt::local!(out, basic_stringstream);
    basic_stringstream::construct(out);
    let _out = rt::guard(out);
    print_str((out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"//! The builtins that are written in Torque, and the descriptors of those that JavaScript\n//! can't call. Written by Torque.\n".as_ptr());
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        write_rust_list(
            (out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            {
                <basic_string<i8>>::construct_with_s(t.p(), c"torque_list".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                basic_stringstream::str(t_2.p(), builtins);
                t_2.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        write_rust_list(
            (out as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"torque_descriptor_list".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            },
            {
                basic_stringstream::str(t_2.p(), descriptors);
                t_2.live()
            },
        );
    }
    basic_stringstream::str(ret, out);
}

impl RustBorder {
    /// All files to write, by name.
    pub unsafe fn files(ret: *mut MapStringBasicStringString) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        rt::local!(h, basic_stringstream);
        basic_stringstream::construct(h);
        let _h = rt::guard(h);
        rt::local!(cc, basic_stringstream);
        basic_stringstream::construct(cc);
        let _cc = rt::guard(cc);
        print_str(
            (h as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
            c"// The constants of V8 that Torque's Rust code names, and the functions that it calls.\n".as_ptr(),
        );
        {
            rt::local!(include_guard, IncludeGuardScope);
            {
                rt::temp!(t, basic_string<i8>);
                IncludeGuardScope::construct(
                    include_guard,
                    (h as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"torque-border.h".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                );
            }
            let _include_guard = rt::guard(include_guard);
            {
                let range: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: TreeConstIteratorCppInclude = SetCppInclude::begin_const(range);
                let end: TreeConstIteratorCppInclude = SetCppInclude::end_const(range);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = TreeConstIteratorCppInclude::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            print_str(
                                print_string(
                                    print_str(
                                        (h as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
                                        c"#include ".as_ptr(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), &raw const (*include).include_path);
                                        t.live()
                                    },
                                ),
                                c"\n".as_ptr(),
                            );
                        }
                    }
                    TreeConstIteratorCppInclude::inc(&raw mut begin);
                }
            }
            print_str((h as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"#include \"src/builtins/torque-runtime.h\"\n#include \"src/codegen/code-stub-assembler-inl.h\"\n#include \"torque-generated/csa-types.h\"\n#include \"torque-generated/exported-macros-assembler.h\"\n\n".as_ptr());
            rt::local!(namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 3]);
                NamespaceScope::construct(
                    namespaces,
                    (h as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"torque_border".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
            }
            let _namespaces = rt::guard(namespaces);
            let mut begin: __map_iterator<TreeIteratorStringBasicStringConst> =
                MapStringBasicStringString::begin_4(&raw mut (*border).constants);
            let end: __map_iterator<TreeIteratorStringBasicStringConst> =
                MapStringBasicStringString::end_4(&raw mut (*border).constants);
            while ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(begin, end)
            {
                let parts = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
                    as *const PairStringBasicStringConstStringBasicStringConst;
                let name = &raw const (*parts).first;
                let definition = &raw const (*parts).second;
                if SetStringString::contains_string(&raw const (*border).used, name) {
                    print_string(
                        (h as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        definition,
                    );
                }
                __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
            }
        }
        print_str((cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, c"// The functions of V8 that Torque's Rust code calls.\n#include \"torque_generated/torque-border.h\"\n\n#include \"src/builtins/builtins.h\"\n\n".as_ptr());
        {
            rt::local!(namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 3]);
                NamespaceScope::construct(
                    namespaces,
                    (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    c"torque_border".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
            }
            let _namespaces = rt::guard(namespaces);
            let mut begin: __map_iterator<TreeIteratorStringBasicStringConst> =
                MapStringBasicStringString::begin_4(&raw mut (*border).functions);
            let end: __map_iterator<TreeIteratorStringBasicStringConst> =
                MapStringBasicStringString::end_4(&raw mut (*border).functions);
            while ne::<
                basic_string<i8>,
                basic_string<i8>,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >(begin, end)
            {
                let parts = __map_iterator::<TreeIteratorStringBasicStringConst>::deref(&raw const begin)
                    as *const PairStringBasicStringConstStringBasicStringConst;
                let name = &raw const (*parts).first;
                let definition = &raw const (*parts).second;
                if SetStringString::contains_string(&raw const (*border).used, name) {
                    print_string(
                        (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        definition,
                    );
                }
                __map_iterator::<TreeIteratorStringBasicStringConst>::inc(&raw mut begin);
            }
        }
        {
            rt::local!(namespaces, NamespaceScope);
            {
                rt::temp!(t, [basic_string<i8>; 2]);
                NamespaceScope::construct(
                    namespaces,
                    (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, c"v8".as_ptr(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    c"internal".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
            }
            let _namespaces = rt::guard(namespaces);
            let range: *const VectorDeclarableUniquePtrAllocator = GlobalContext::all_declarables();
            for declarable in rt::each(
                VectorDeclarableUniquePtrAllocator::begin_const(range).__i,
                VectorDeclarableUniquePtrAllocator::end_const(range).__i,
            ) {
                let macro_: *mut TorqueMacro = TorqueMacro::dynamic_cast((*declarable).get());
                if !macro_.is_null() && TorqueMacro::is_exported_to_csa(macro_) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                        position_activator,
                        &mut Declarable::position(macro_ as *const Declarable),
                    );
                    let _position_activator = rt::guard(position_activator);
                    rt::ok!(write_exported_macro(
                        (cc as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        macro_
                    ));
                }
            }
        }
        MapStringBasicStringString::construct_copy_string(ret, &raw const (*border).files);
        let _files = rt::guard(ret);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::ok!(builtin_lists(t.p()));
            let a = t.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringString::index_move_string(ret, {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"torque_builtins.rs".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                a,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            basic_stringstream::str(t.p(), h);
            let a = t.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringString::index_move_string(ret, {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"torque-border.h".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                a,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            basic_stringstream::str(t.p(), cc);
            let a = t.live();
            <basic_string<i8>>::assign_move(
                MapStringBasicStringString::index_move_string(ret, {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"torque-border.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                }),
                a,
            );
        }
        core::mem::forget(_files);
    }
}
