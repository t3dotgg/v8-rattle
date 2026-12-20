// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/rust-generator.cc, src/torque/rust-generator.h

use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::{CallWithContext, count_if, none_of_wrap_iter, replace};
use crate::lib::ctype::{isalnum, isdigit};
use crate::lib::hash_table::{HashNodeStringBasicStringString, __hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, setprecision};
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter, ne_wrap_iter, reverse_iterator};
use crate::lib::map::{
    MapExternMacro, MapIteratorExternMacro, MapIteratorStringConst, MapStringBasicStringExternMacro,
    MapStringBasicStringString, ne,
};
use crate::lib::memory::{UniquePtrStringValueTypeString, allocator};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseStringStack, OptionalStringBasicString, optional, optional_2};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::{SetCppInclude, SetStringString};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    add, add_copy, add_copy_copy, add_copy_copy_str, add_str, add_str_copy, add_str_string, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{TreeNodeStringConst, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::type_traits::CallWithSeed;
use crate::lib::unordered_map::{UnorderedMapStringBasicStringString, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{PairStringBasicStringExternMacro, pair};
use crate::lib::vector::{
    LabelDeclarationVector, NameVector, TypeVector, VectorDeclarable, VectorStringPairString, VectorStringVector,
    vector,
};
use crate::opaque::ValueTypeExternMacro;
use crate::src::base::contextual::{Construct, ContextualVariable, ContextualVariableScope};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::check;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::algorithm::{reverse, stable_sort};
use crate::src::torque::copies::lib::string_view::eq;
use crate::src::torque::declarable::{
    Builtin, BuiltinKind, Callable, Declarable, ExternMacro, Macro, NamespaceConstant, TorqueMacro, Value,
};
use crate::src::torque::global_context::{CppInclude, GlobalContext, TargetArchitecture};
use crate::src::torque::instructions::{
    AbortInstruction, AbortInstructionKind, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GotoExternalInstruction, GotoInstruction, Instruction,
    LoadBitFieldInstruction, LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction,
    PrintErrorInstruction, PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction,
    StoreBitFieldInstruction, StoreReferenceInstruction, UnsafeCastInstruction,
};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_code_generator::{TORQUE_CODE_GENERATOR_TYPE_INFO, TorqueCodeGenerator};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, Signature, StructType, Type, TypeBase, VisitResult,
    is_pointer_size_integral_type, lower_type, lowered_slot_count,
};
use crate::src::torque::utils::{
    BottomOffset, Call, IncludeGuardScope, NamespaceScope, Stack, camelify_string, print_comma_separated_list_string,
    print_comma_separated_list_with_transform, print_comma_separated_list_with_transform_string, report_error,
    report_error_5, report_error_i8_6, string_literal_quote,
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
    pub indent: string,
    /// What a block declares: its nodes, and variables and lazy nodes.
    pub nodes: vector<string, allocator<string>>,
    pub declarations: stringstream,
}

impl RustGenerator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(RUST_GENERATOR_VTABLE);
        stringstream::destroy(&raw mut (*this).declarations);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).nodes);
        string::destroy(&raw mut (*this).indent);
        TorqueCodeGenerator::destroy(this as *mut TorqueCodeGenerator);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        cfg: *const ControlFlowGraph,
        out: *mut ostream,
        linkage: optional<BuiltinKind>,
    ) {
        TorqueCodeGenerator::construct(this as *mut TorqueCodeGenerator, cfg, out);

        (*this).base.vptr = rt::table!(RUST_GENERATOR_VTABLE);
        (*this).linkage = linkage;
        (*this).indent = string::with_s(c"    ".as_ptr(), rt::zeroed!(allocator<i8>));

        (*this).nodes = vector::<string, allocator<string>>::new();

        stringstream::construct(&raw mut (*this).declarations);
    }

    #[inline]
    pub unsafe fn line(this: *mut Self) -> *mut ostream {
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
    pub emit_instruction: unsafe fn(*mut RustGenerator, *const PushUninitializedInstruction, *mut Stack<string>),
    pub emit_instruction_2: unsafe fn(*mut RustGenerator, *const PushBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_3: unsafe fn(*mut RustGenerator, *const LoadReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_4: unsafe fn(*mut RustGenerator, *const StoreReferenceInstruction, *mut Stack<string>),
    pub emit_instruction_5: unsafe fn(*mut RustGenerator, *const LoadBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_6: unsafe fn(*mut RustGenerator, *const StoreBitFieldInstruction, *mut Stack<string>),
    pub emit_instruction_7: unsafe fn(*mut RustGenerator, *const CallCsaMacroInstruction, *mut Stack<string>),
    pub emit_instruction_8: unsafe fn(*mut RustGenerator, *const CallIntrinsicInstruction, *mut Stack<string>),
    pub emit_instruction_9: unsafe fn(*mut RustGenerator, *const NamespaceConstantInstruction, *mut Stack<string>),
    pub emit_instruction_10: unsafe fn(*mut RustGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack<string>),
    pub emit_instruction_11: unsafe fn(*mut RustGenerator, *const CallBuiltinInstruction, *mut Stack<string>),
    pub emit_instruction_12: unsafe fn(*mut RustGenerator, *const CallRuntimeInstruction, *mut Stack<string>),
    pub emit_instruction_13: unsafe fn(*mut RustGenerator, *const CallBuiltinPointerInstruction, *mut Stack<string>),
    pub emit_instruction_14: unsafe fn(*mut RustGenerator, *const BranchInstruction, *mut Stack<string>),
    pub emit_instruction_15: unsafe fn(*mut RustGenerator, *const ConstexprBranchInstruction, *mut Stack<string>),
    pub emit_instruction_16: unsafe fn(*mut RustGenerator, *const GotoInstruction, *mut Stack<string>),
    pub emit_instruction_17: unsafe fn(*mut RustGenerator, *const GotoExternalInstruction, *mut Stack<string>),
    pub emit_instruction_18: unsafe fn(*mut RustGenerator, *const MakeLazyNodeInstruction, *mut Stack<string>),
    pub emit_instruction_19: unsafe fn(*mut RustGenerator, *const ReturnInstruction, *mut Stack<string>),
    pub emit_instruction_20: unsafe fn(*mut RustGenerator, *const PrintErrorInstruction, *mut Stack<string>),
    pub emit_instruction_21: unsafe fn(*mut RustGenerator, *const AbortInstruction, *mut Stack<string>),
    pub emit_instruction_22: unsafe fn(*mut RustGenerator, *const UnsafeCastInstruction, *mut Stack<string>),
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
        MapStringBasicStringString::destroy_6(&raw mut (*this).files);
        SetStringString::destroy_4(&raw mut (*this).used);
        MapStringBasicStringExternMacro::destroy_7(&raw mut (*this).extern_macro_names);
        MapStringBasicStringString::destroy_6(&raw mut (*this).functions);
        MapStringBasicStringString::destroy_6(&raw mut (*this).constants);
    }
}

rt::forward!(RustBorder as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(RustBorder as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for RustBorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustBorder) { RustBorder::destroy(this) }
}

pub static INDENT: rt::Const<*const i8> = rt::Const::new(c"    ".as_ptr());

pub unsafe fn join(ret: *mut string, items: *const vector<string, allocator<string>>) {
    rt::local!(s, stringstream);
    stringstream::construct(s);
    let _s = rt::guard(s);
    print_comma_separated_list_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, items);
    stringstream::str(ret, s);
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
    rt::local!(name, string);
    rt::ok!(Type::dyn_get_constexpr_generated_type_name(name, type_));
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
pub unsafe fn split_types(ret: *mut vector<string, allocator<string>>, list: *const string) {
    *ret = vector::<string, allocator<string>>::with_n_string(1);
    let _parts = rt::guard(ret);
    let mut depth: i32 = 0;
    for c in rt::values(string::begin(list).__i, string::end(list).__i) {
        if c as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b',' && depth == 0 {
            vector::<string, allocator<string>>::emplace_back_string_basic_string(ret);
        } else if c as u8 != b' ' || !string::empty(vector::<string, allocator<string>>::back_mut(ret)) {
            string::add_assign_i8(vector::<string, allocator<string>>::back_mut(ret), c);
        }
    }
    core::mem::forget(_parts);
}

/// C++'s PhiMachineRepresentationOf<T>, without the `k`.
pub unsafe fn representation_of(ret: *mut string, type_: *const string) {
    if string::starts_with_str(type_, c"Weak<".as_ptr()) {
        *ret = string::with_s(c"Tagged".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if string::starts_with_str(type_, c"Union<".as_ptr()) {
        {
            rt::local!(range, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                split_types(range, {
                    string::substr(t.p(), type_, 6, string::size(type_).wrapping_sub(7));
                    t.live()
                });
            }
            let _range = rt::guard(range);
            for part in rt::each(
                vector::<string, allocator<string>>::begin_mut(range).__i,
                vector::<string, allocator<string>>::end_mut(range).__i,
            ) {
                if {
                    rt::temp!(t, string);
                    !eq_str(
                        {
                            representation_of(t.p(), part);
                            t.live()
                        },
                        c"TaggedPointer".as_ptr(),
                    )
                } {
                    *ret = string::with_s(c"Tagged".as_ptr(), rt::zeroed!(allocator<i8>));
                    return;
                }
            }
        }
        *ret = string::with_s(c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    for at_2 in rt::each_in(REPRESENTATION_OF_REPRESENTATIONS.p()) {
        let parts = at_2;
        let name = &raw const (*parts).first;
        let representation = &raw const (*parts).second;
        if eq(*name, string::to_string_view(type_)) {
            *ret = string::with_s(*representation, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    // All others are heap objects.
    *ret = string::with_s(c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
}

pub static REPRESENTATION_OF_REPRESENTATIONS: rt::Const<[pair<string_view, *const i8>; 31]> = rt::Const::new([
    pair::<string_view, *const i8> { first: string_view::of(c"BInt"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"BoolT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"BuiltinPtr"), second: c"TaggedSigned".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"CppHeapPointerT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"ExternalPointerT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Float16RawBitsT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Float32T"), second: c"Float32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Float64T"), second: c"Float64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"I8x16T"), second: c"Simd128".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Int16T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Int32T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Int64T"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Int8T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"IntPtrT"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"JSAny"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"JSDispatchHandleT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"JSPrimitive"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"MaybeObject"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Number"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Numeric"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Object"), second: c"Tagged".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"RawPtrT"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Simd128T"), second: c"Simd128".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Smi"), second: c"TaggedSigned".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"TaggedIndex"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"TrustedPointerT"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Uint16T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Uint32T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Uint64T"), second: c"Word64".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"Uint8T"), second: c"Word32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"UintPtrT"), second: c"Word64".as_ptr() },
]);

pub unsafe fn representation_of_type(ret: *mut string, type_: *const Type) {
    {
        rt::temp!(t, string);
        representation_of(ret, {
            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
            t.live()
        });
    }
}

pub unsafe fn phi(ret: *mut string, representation: *const string, node: *const string) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_str_string(
            ret,
            {
                add_copy(
                    t_3.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"phi(Rep::".as_ptr(), representation);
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
pub unsafe fn name_for(ret: *mut string, cpp: *const string) {
    *ret = string::new();
    let _name = rt::guard(ret);
    for c in rt::values(string::begin(cpp).__i, string::end(cpp).__i) {
        if isalnum(c as u8 as i32) != 0 || c as u8 == b'_' {
            string::add_assign_i8(ret, c);
        } else if c as u8 == b'-' {
            string::add_assign_2(ret, c"minus_".as_ptr());
        } else if !string::empty(ret) && *string::back_mut(ret) as u8 != b'_' {
            string::add_assign_i8(ret, b'_' as i8);
        }
    }
    while !string::empty(ret) && *string::back_mut(ret) as u8 == b'_' {
        string::pop_back(ret);
    }
    core::mem::forget(_name);
}

/// The nodes of a parameter `name`, which has a name for each field if it is a
/// struct.
pub unsafe fn field_names(ret: *mut vector<string, allocator<string>>, type_: *const Type, name: *const string) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        *ret = {
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                initializer_list::<string>::of(&rt::scoped([string::new_copy(name)]).0),
            )
        };
        return;
    }
    *ret = vector::<string, allocator<string>>::new();
    let _names = rt::guard(ret);
    let range: *const vector<Field, allocator<Field>> = rt::ok!(AggregateType::fields(
        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
    ));
    for field in
        rt::each(vector::<Field, allocator<Field>>::begin(range).__i, vector::<Field, allocator<Field>>::end(range).__i)
    {
        {
            rt::local!(range_2, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::ok!(field_names(range_2, (*field).name_and_type.type_, {
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), name, c"_".as_ptr());
                            t.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for it in rt::each(
                vector::<string, allocator<string>>::begin_mut(range_2).__i,
                vector::<string, allocator<string>>::end_mut(range_2).__i,
            ) {
                vector::<string, allocator<string>>::push_back_move_5(ret, it);
            }
        }
    }
    core::mem::forget(_names);
}

pub unsafe fn parameters_of(
    ret: *mut VectorStringPairString,
    signature: *const Signature,
    parameter_names: *const NameVector,
) {
    *ret = {
        VectorStringPairString::from_initializer_list_string(initializer_list::<pair<string, string>>::of(
            &rt::scoped([pair::<string, string>::with_u1_i8_array_i8::<7, 24>(
                rt::literal(b"state_\0"),
                rt::literal(b"*mut CodeAssemblerState\0"),
            )])
            .0,
        ))
    };
    let _parameters = rt::guard(ret);
    let mut i: usize = 0;
    while i < TypeVector::size(Signature::types(signature)) {
        {
            let type_ = *TypeVector::index(Signature::types(signature), i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(&raw mut name, c"p_".as_ptr(), {
                    if i < NameVector::size(parameter_names) {
                        *t.p() = string::new_copy(&raw const (**NameVector::index(parameter_names, i)).value);
                    } else {
                        to_string_usize(t.p(), i);
                    }
                    t.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            {
                rt::local!(range, vector<string, allocator<string>>);
                rt::ok!(field_names(range, type_, &raw const name));
                let _range = rt::guard(range);
                for it in rt::each(
                    vector::<string, allocator<string>>::begin_mut(range).__i,
                    vector::<string, allocator<string>>::end_mut(range).__i,
                ) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, pair<string, string>);
                        VectorStringPairString::push_back_string_string(ret, {
                            *t_2.p() = pair::<string, string>::with_u1_move_3::<*mut string>(it, {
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
        LabelDeclarationVector::begin(&raw const (*signature).labels).__i,
        LabelDeclarationVector::end(&raw const (*signature).labels).__i,
    ) {
        let mut name = rt::room!(string);
        add_str_copy(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name = rt::guard(&raw mut name);
        VectorStringPairString::push_back_string_string(
            ret,
            &mut rt::scoped(pair::<string, string>::with_u1_string_i8::<*const string, 24>(
                &raw const name,
                rt::literal(b"*mut CodeAssemblerLabel\0"),
            ))
            .0,
        );
        let mut i: usize = 0;
        while i < TypeVector::size(&raw const (*label).types) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, pair<string, string>);
                VectorStringPairString::push_back_string_string(ret, {
                    *t_4.p() = pair::<string, string>::with_u1_string_i8::<*mut string, 27>(
                        {
                            add(
                                t_3.p(),
                                {
                                    add_copy_copy_str(t.p(), &raw const name, c"_parameter_".as_ptr());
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
    out: *mut ostream,
    name: *const string,
    parameters: *const VectorStringPairString,
    return_type: *const Type,
) {
    print_str(print_string(print_str(out, c"pub unsafe fn ".as_ptr()), name), c"(".as_ptr());
    print_comma_separated_list_with_transform_string(out, parameters, &mut WriteFunctionHeadClosure { _empty: 0 });
    print_str(out, c")".as_ptr());
    if !Type::is_void_or_never(return_type) {
        let count: usize = rt::ok!(lowered_slot_count(return_type));
        if Type::dyn_is_constexpr(return_type) || count == 1 {
            {
                rt::temp!(t, string);
                print_string(print_str(out, c" -> ".as_ptr()), {
                    rt::ok!(RustBorder::type_name(t.p(), return_type));
                    t.live()
                });
            }
        } else if count > 1 {
            print_str(ostream::shl_usize(print_str(out, c" -> [Node; ".as_ptr()), count), c"]".as_ptr());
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
    pub unsafe fn call(ret: *mut string, this: *const Self, it: *const pair<string, string>) {
        {
            rt::temp!(t, string);
            add_copy(
                ret,
                {
                    add_copy_copy_str(t.p(), &raw const (*it).first, c": ".as_ptr());
                    t.live()
                },
                &raw const (*it).second,
            );
        }
    }
}

/// The value that a function returns.
pub unsafe fn write_result(out: *mut ostream, result: *const VisitResult, values: *const Stack<string>) {
    if !VisitResult::is_on_stack(result) {
        print_str(print_string(print_str(out, *INDENT.p()), VisitResult::constexpr_value(result)), c"\n".as_ptr());
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, nodes = vector::<string, allocator<string>>::new());
    let mut i: BottomOffset = (*VisitResult::stack_range(result)).begin();
    while i.lt((*VisitResult::stack_range(result)).end()) {
        vector::<string, allocator<string>>::push_back_copy_string_basic_string(
            &raw mut nodes,
            Stack::<string>::peek(values, i),
        );
        BottomOffset::inc(&raw mut i);
    }
    if vector::<string, allocator<string>>::size(&raw const nodes) == 1 {
        print_str(
            print_string(
                print_str(out, *INDENT.p()),
                vector::<string, allocator<string>>::index_mut(&raw mut nodes, 0),
            ),
            c"\n".as_ptr(),
        );
    } else if !vector::<string, allocator<string>>::empty(&raw const nodes) {
        {
            rt::temp!(t, string);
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
pub unsafe fn name_of_constant(ret: *mut string, cpp: *const string) {
    rt::scoped!(string, cast = string::with_s(c"static_cast<".as_ptr(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, text = string::new_copy(cpp));
    if string::starts_with(&raw const text, string::to_string_view(&raw const cast)) {
        {
            rt::temp!(t, string);
            string::assign_move(&raw mut text, {
                string::substr(t.p(), &raw const text, string::size(&raw const cast), usize::MAX);
                t.live()
            });
        }
    }
    rt::local!(name, string);
    name_for(name, &raw const text);
    let _name = rt::guard(name);
    if crate::lib::string::eq(name, cpp) {
        add_copy_copy_str(ret, name, c"_".as_ptr());
        return;
    }
    if isdigit(*string::index(name, 0) as u8 as i32) != 0 {
        add_str_copy(ret, c"constant_".as_ptr(), name);
    } else {
        *ret = string::new_copy(name);
    }
}

impl RustGenerator {
    // ---------------------------------------------------------------------------
    // Functions.

    /// One function each.
    pub unsafe fn emit_constant(
        out: *mut ostream,
        constant: *const NamespaceConstant,
        cfg: *const ControlFlowGraph,
        result: *const VisitResult,
    ) {
        {
            rt::temp!(t, Signature);
            rt::temp!(t_2, NameVector);
            rt::temp!(t_3, VectorStringPairString);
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
                            *t_2.p() = NameVector::new();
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
            rt::temp!(t_2, Stack<string>);
            rt::temp!(t_3, optional_2<Stack<string>, OptionalMoveBaseStringStack>);
            write_result(
                out,
                result,
                optional_2::<Stack<string>, OptionalMoveBaseStringStack>::deref_move({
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
                            *t_2.p() = Stack::<string>::new();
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
        out: *mut ostream,
        macro_: *const Macro,
        cfg: *const ControlFlowGraph,
        cpp_parameters: *const Stack<string>,
        result: *const VisitResult,
    ) {
        rt::local!(parameters, VectorStringPairString);
        rt::ok!(parameters_of(
            parameters,
            Callable::signature(macro_ as *const Callable),
            Callable::parameter_names(macro_ as *const Callable)
        ));
        let _parameters = rt::guard(parameters);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        rt::ok!(write_function_head(out, Callable::external_name(macro_ as *const Callable), parameters, return_type));
        print_str(print_str(out, *INDENT.p()), c"let ca_ = Assembler::of_macro(state_);\n".as_ptr());
        rt::scoped!(Stack<string>, nodes = Stack::<string>::new());
        for at_1 in rt::each(Stack::<string>::begin(cpp_parameters), Stack::<string>::end(cpp_parameters)) {
            rt::scoped!(string, name = string::new_copy(at_1));
            replace(string::begin_mut(&raw mut name), string::end_mut(&raw mut name), &(b'.' as i8), &(b'_' as i8));
            Stack::<string>::push(&raw mut nodes, &mut rt::scoped(string::new_move(&raw mut name)).0);
        }
        rt::local!(values, optional_2<Stack<string>, OptionalMoveBaseStringStack>);
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<string>);
            rt::ok!(Self::emit_graph(
                values,
                {
                    Self::construct(t.p(), cfg, out, optional::<BuiltinKind>::from_nullopt_t_builtin_kind(NULLOPT));
                    t.live()
                },
                {
                    *t_2.p() = Stack::<string>::new_move(&raw mut nodes);
                    t_2.live()
                }
            ));
        }
        let _values = rt::guard(values);
        if !result.is_null() {
            write_result(out, result, optional_2::<Stack<string>, OptionalMoveBaseStringStack>::deref(values));
        }
        print_str(out, c"}\n\n".as_ptr());
        let torque_macro: *const TorqueMacro = TorqueMacro::dynamic_cast(macro_ as *const Declarable);
        if result.is_null()
            || torque_macro.is_null()
            || !TorqueMacro::is_exported_to_csa(torque_macro)
            || Type::dyn_is_constexpr(return_type)
            || rt::ok!(lowered_slot_count(return_type)) == 1
        {
            return;
        }
        // C++ can call this one. It can't return an array.
        VectorStringPairString::push_back_string_string(
            parameters,
            &mut rt::scoped(pair::<string, string>::with_u1_i8_array_i8::<3, 10>(
                rt::literal(b"to\0"),
                rt::literal(b"*mut Node\0"),
            ))
            .0,
        );
        {
            rt::temp!(t, string);
            rt::ok!(write_function_head(
                out,
                {
                    add_copy_copy_str(t.p(), Callable::external_name(macro_ as *const Callable), c"_to".as_ptr());
                    t.live()
                },
                parameters,
                rt::ok!(TypeOracle::get_void_type())
            ));
        }
        rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::new());
        for it in
            rt::each(VectorStringPairString::begin_mut(parameters).__i, VectorStringPairString::end_mut(parameters).__i)
        {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                &raw mut arguments,
                &raw const (*it).first,
            );
        }
        vector::<string, allocator<string>>::pop_back_2(&raw mut arguments);
        {
            rt::temp!(t, string);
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

    pub unsafe fn emit_builtin(out: *mut ostream, builtin: *const Builtin, cfg: *const ControlFlowGraph) {
        let name: *const string = Callable::external_name(builtin as *const Callable);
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
            rt::temp!(t_2, NameVector);
            rt::temp!(t_3, VectorStringPairString);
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
                            *t_2.p() = NameVector::new();
                            t_2.live()
                        }
                    ));
                    t_3.live()
                },
                rt::ok!(TypeOracle::get_void_type())
            ));
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            print_str(
                ostream::shl_i32(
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
        rt::scoped!(Stack<string>, parameters = Stack::<string>::new());
        if Builtin::is_var_args_java_script(builtin) {
            print_str(print_str(out, *INDENT.p()), c"let arguments = ca_.arguments();\n".as_ptr());
            {
                let mut t = rt::room!([*const i8; 4]);
                let range: initializer_list<*const i8> = initializer_list::<*const i8>::of({
                    *(&raw mut t as *mut *const i8) = c"frame".as_ptr();
                    *(&raw mut t as *mut *const i8).add(1) = c"base".as_ptr();
                    *(&raw mut t as *mut *const i8).add(2) = c"length".as_ptr();
                    *(&raw mut t as *mut *const i8).add(3) = c"actual_count".as_ptr();
                    &raw mut t
                });
                for field in rt::values(range.begin(), range.end()) {
                    {
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        Stack::<string>::push(&raw mut parameters, {
                            add_str_string(
                                t_3.p(),
                                {
                                    *t_2.p() = string::with_s(c"arguments.".as_ptr(), rt::zeroed!(allocator<i8>));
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
        while i < NameVector::size(&raw const (*signature).parameter_names) {
            {
                let parameter = &raw const (**NameVector::index(&raw const (*signature).parameter_names, i)).value;
                let is_implicit = i < (*signature).implicit_count;
                rt::scoped!(string, value = string::new());
                if Builtin::has_custom_interface_descriptor(builtin) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_5, string);
                        rt::temp!(t_6, string);
                        rt::temp!(t_7, string);
                        string::assign_move(&raw mut value, {
                            add_str_string(
                                t_7.p(),
                                {
                                    add_str(t_6.p(), c"ca_.parameter(".as_ptr(), {
                                        rt::ok!(RustBorder::enumerator(t_5.p(), {
                                            add(
                                                t_4.p(),
                                                {
                                                    add_str_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(t.p(), c"Builtin_".as_ptr(), name);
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
                        NameVector::size(&raw const (*signature).parameter_names).wrapping_sub(1)
                    } else {
                        let v = next;
                        next = v.wrapping_add(1);
                        v
                    };
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        string::assign_move(&raw mut value, {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"ca_.parameter(".as_ptr(), {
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
                    string::assign_str_2(&raw mut value, c"ca_.js_context()".as_ptr());
                } else if is_implicit && eq_str(parameter, c"newTarget".as_ptr()) {
                    string::assign_str_2(&raw mut value, c"ca_.js_new_target()".as_ptr());
                } else if is_implicit && eq_str(parameter, c"target".as_ptr()) {
                    string::assign_str_2(&raw mut value, c"ca_.js_target()".as_ptr());
                } else if is_implicit {
                    string::assign_str_2(
                        &raw mut value,
                        if Builtin::is_var_args_java_script(builtin) {
                            c"arguments.receiver()".as_ptr()
                        } else {
                            c"ca_.js_receiver()".as_ptr()
                        },
                    );
                } else {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        string::assign_move(&raw mut value, {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"ca_.parameter(".as_ptr(), {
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
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    Stack::<string>::push(&raw mut parameters, {
                        add_str(t_2.p(), c"parameter".as_ptr(), {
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
                                        Stack::<string>::top(&raw const parameters),
                                    ),
                                    c" = ".as_ptr(),
                                ),
                                &raw const value,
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, OptionalStringBasicString);
                rt::temp!(t_4, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(print_str(out, *INDENT.p()), c"ca_.call_runtime(".as_ptr()), {
                                rt::ok!(RustBorder::enumerator(t_2.p(), {
                                    *t.p() = string::with_s(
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
                                OptionalStringBasicString::deref_move({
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
            rt::temp!(t_2, Stack<string>);
            rt::temp!(t_3, optional_2<Stack<string>, OptionalMoveBaseStringStack>);
            rt::ok!(Self::emit_graph(
                t_3.p(),
                {
                    Self::construct(t.p(), cfg, out, optional::<BuiltinKind>::from_v(Builtin::kind(builtin)));
                    t.live()
                },
                {
                    *t_2.p() = Stack::<string>::new_move(&raw mut parameters);
                    t_2.live()
                }
            ));
            t_3.live();
        }
        print_str(out, c"} }\n\n".as_ptr());
    }

    pub unsafe fn macro_name(ret: *mut string, macro_: *const Macro) {
        let extern_macro: *const ExternMacro = ExternMacro::dynamic_cast(macro_ as *const Declarable);
        if !extern_macro.is_null() {
            {
                rt::temp!(t, string);
                add_str(ret, c"border::".as_ptr(), {
                    rt::ok!(RustBorder::extern_macro_name(t.p(), extern_macro));
                    t.live()
                });
            }
            return;
        }
        *ret = string::new_copy(Callable::external_name(macro_ as *const Callable));
    }

    // ---------------------------------------------------------------------------
    // The graph of a function.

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
        // How many phis each block has, and D, if it is deferred.
        rt::scoped!(vector<string, allocator<string>>, names = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, kinds = vector::<string, allocator<string>>::new());
        let range: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks((*this).base.cfg);
        let mut begin: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::begin(range);
        let end: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::end(range);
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
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut names, {
                        TorqueCodeGenerator::block_name(t.p(), this as *mut TorqueCodeGenerator, block);
                        t.live()
                    });
                }
                rt::local!(count, string);
                to_string_usize(count, phis);
                let _count = rt::guard(count);
                {
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_copy_string_basic_string(&raw mut kinds, {
                        if !Block::is_deferred(block) {
                            *t.p() = string::new_copy(count);
                        } else if phis == 0 {
                            *t.p() = string::with_s(c"D".as_ptr(), rt::zeroed!(allocator<i8>));
                        } else {
                            add_str_copy(t.p(), c"D | ".as_ptr(), count);
                        }
                        t.live()
                    });
                }
            }
            __wrap_iter::<*const *mut Block>::inc(&raw mut begin);
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
        let range_2: *const vector<*mut Block, allocator<*mut Block>> = ControlFlowGraph::blocks((*this).base.cfg);
        let mut begin_2: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::begin(range_2);
        let end_2: __wrap_iter<*const *mut Block> = vector::<*mut Block, allocator<*mut Block>>::end(range_2);
        while !eq_wrap_iter_wrap_iter::<*mut Block>(begin_2, end_2) {
            'next: {
                let block = *begin_2.deref() as *const Block;
                if ControlFlowGraph::end((*this).base.cfg).to_bool()
                    && *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end((*this).base.cfg)) as *const Block
                        == block
                {
                    break 'next;
                }
                if Block::is_dead(block) {
                    break 'next;
                }
                rt::ok!(Self::emit_block_with_declarations(
                    this,
                    block,
                    std::ptr::null_mut::<optional_2<Stack<string>, OptionalMoveBaseStringStack>>()
                ));
            }
            __wrap_iter::<*const *mut Block>::inc(&raw mut begin_2);
        }
        if ControlFlowGraph::end((*this).base.cfg).to_bool() {
            *ret = optional_2::<Stack<string>, OptionalMoveBaseStringStack>::new();
            let _values = rt::guard(ret);
            rt::ok!(Self::emit_block_with_declarations(
                this,
                *optional::<*mut Block>::deref_move(&mut ControlFlowGraph::end((*this).base.cfg)),
                ret
            ));
            core::mem::forget(_values);
            return;
        }
        *ret = optional_2::<Stack<string>, OptionalMoveBaseStringStack>::from_nullopt_t(NULLOPT);
    }

    /// The declarations of a block come before it, since later blocks use its nodes.
    /// `values`: this is the last block, which is always used, and these are its
    /// values.
    pub unsafe fn emit_block_with_declarations(
        this: *mut Self,
        block: *const Block,
        values: *mut optional_2<Stack<string>, OptionalMoveBaseStringStack>,
    ) {
        print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        rt::local!(code, stringstream);
        stringstream::construct(code);
        let _code = rt::guard(code);
        let old_out = (*this).base.out;
        (*this).base.out = (code as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream;
        if !values.is_null() {
            {
                rt::temp!(t, Stack<string>);
                optional_2::<Stack<string>, OptionalMoveBaseStringStack>::assign_v_2::<*mut Stack<string>>(values, {
                    rt::ok!(Self::emit_block(t.p(), this, block, /* is_last= */ true));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, Stack<string>);
                rt::ok!(Self::emit_block(t.p(), this, block, /* is_last= */ false));
                t.live();
            }
            string::assign_str_2(&raw mut (*this).indent, *INDENT.p());
            print_str(Self::line(this), c"}\n".as_ptr());
        }
        (*this).base.out = old_out;
        if vector::<string, allocator<string>>::size(&raw const (*this).nodes) == 1 {
            print_str(
                print_string(
                    print_str(Self::line(this), c"let mut ".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(&raw mut (*this).nodes, 0),
                ),
                c" = NONE;\n".as_ptr(),
            );
        } else if !vector::<string, allocator<string>>::empty(&raw const (*this).nodes) {
            print_str(Self::line(this), c"let [".as_ptr());
            print_comma_separated_list_with_transform::<string, EmitBlockWithDeclarationsClosure>(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const (*this).nodes,
                &mut EmitBlockWithDeclarationsClosure { _empty: 0 },
            );
            print_str(
                ostream::shl_usize(
                    print_str(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"] = [NONE; ".as_ptr()),
                    vector::<string, allocator<string>>::size(&raw const (*this).nodes),
                ),
                c"];\n".as_ptr(),
            );
        }
        vector::<string, allocator<string>>::clear_5(&raw mut (*this).nodes);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_string(
                print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    stringstream::str(t.p(), &raw const (*this).declarations);
                    t.live()
                }),
                {
                    stringstream::str(t_2.p(), code);
                    t_2.live()
                },
            );
        }
        stringstream::str_with_s(
            &raw mut (*this).declarations,
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitBlockWithDeclarationsClosure {
    pub _empty: u8,
}

impl EmitBlockWithDeclarationsClosure {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, it: *const string) {
        add_str_copy(ret, c"mut ".as_ptr(), it);
    }
}

rt::forward!(EmitBlockWithDeclarationsClosure as Call<string>: call(ret: *mut string, this: *const Self, it: *const string) = Self::call);

impl RustGenerator {
    pub unsafe fn emit_block(ret: *mut Stack<string>, this: *mut Self, block: *const Block, is_last: bool) {
        *ret = Stack::<string>::new();
        let _stack = rt::guard(ret);
        rt::scoped!(vector<string, allocator<string>>, phis = vector::<string, allocator<string>>::new());
        let mut i = BottomOffset { offset: 0 };
        while i.lt(Stack::<*const Type>::above_top(Block::input_types(block))) {
            let definition: *const DefinitionLocation =
                Stack::<DefinitionLocation>::peek(Block::input_definitions(block), i);
            if DefinitionLocation::is_phi_from_block(definition, block) {
                {
                    rt::temp!(t, string);
                    Stack::<string>::push(ret, {
                        Self::define_node(t.p(), this, definition);
                        t.live()
                    });
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut phis, {
                        phi(
                            t_2.p(),
                            {
                                rt::ok!(representation_of_type(
                                    t.p(),
                                    *Stack::<*const Type>::peek(Block::input_types(block), i)
                                ));
                                t.live()
                            },
                            Stack::<string>::top(ret),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, string);
                    Stack::<string>::push(ret, {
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
            string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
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
        if always_emit
            || !SourcePosition::compare_start_ignore_column(&raw const (*this).base.previous_position, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    ostream::shl_i32(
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

    pub unsafe fn define_node(ret: *mut string, this: *mut Self, location: *const DefinitionLocation) {
        {
            rt::temp!(t, string);
            vector::<string, allocator<string>>::push_back_move_5(&raw mut (*this).nodes, {
                TorqueCodeGenerator::definition_to_variable(t.p(), this as *mut TorqueCodeGenerator, location);
                t.live()
            });
        }
        *ret = string::new_copy(vector::<string, allocator<string>>::back_mut(&raw mut (*this).nodes));
    }
}

pub trait GetValueDefinition: Sized {
    unsafe fn get_value_definition(this: *const Self, index: usize) -> DefinitionLocation;
}

impl RustGenerator {
    pub unsafe fn define_nodes<T: Copy>(
        ret: *mut vector<string, allocator<string>>,
        this: *mut Self,
        instruction: *const T,
        count: usize,
    ) where
        T: GetValueDefinition,
    {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                vector::<string, allocator<string>>::push_back_move_5(ret, {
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

    pub unsafe fn assignment(ret: *mut string, results: *const vector<string, allocator<string>>) {
        if vector::<string, allocator<string>>::empty(results) {
            *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        if vector::<string, allocator<string>>::size(results) == 1 {
            add_copy_copy_str(ret, vector::<string, allocator<string>>::index(results, 0), c" = ".as_ptr());
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                ret,
                {
                    add_str(t_2.p(), c"[".as_ptr(), {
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
                let mut nodes = rt::room!(vector<string, allocator<string>>);
                Stack::<string>::pop_many(&raw mut nodes, stack, rt::ok!(lowered_slot_count(type_)));
                let _nodes = rt::guard(&raw mut nodes);
                vector::<string, allocator<string>>::insert_copy_with_last_string_reverse_iterator(
                    ret,
                    __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::end_mut(ret)),
                    vector::<string, allocator<string>>::rbegin_mut(&raw mut nodes),
                    vector::<string, allocator<string>>::rend_mut(&raw mut nodes),
                );
            }
            reverse_iterator::<__wrap_iter<*const *const Type>>::inc_2(&raw mut begin);
        }
        reverse(vector::<string, allocator<string>>::begin_mut(ret), vector::<string, allocator<string>>::end_mut(ret));
        core::mem::forget(_args);
    }

    pub unsafe fn macro_call(
        ret: *mut string,
        macro_: *const Macro,
        arguments: *const vector<string, allocator<string>>,
    ) {
        let mut call = rt::room!(string);
        {
            rt::temp!(t, string);
            add_str_string(
                &raw mut call,
                {
                    rt::ok!(Self::macro_name(t.p(), macro_));
                    t.live()
                },
                c"(state_".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        for argument in rt::each(
            vector::<string, allocator<string>>::begin(arguments).__i,
            vector::<string, allocator<string>>::end(arguments).__i,
        ) {
            {
                rt::temp!(t, string);
                string::add_assign(&raw mut call, {
                    add_str_copy(t.p(), c", ".as_ptr(), argument);
                    t.live()
                });
            }
        }
        add_copy_copy_str(ret, &raw const call, c")".as_ptr());
    }

    /// A call of a macro, as a statement.
    pub unsafe fn emit_macro_call(
        this: *mut Self,
        macro_: *const Macro,
        arguments: *mut vector<string, allocator<string>>,
        results: *const vector<string, allocator<string>>,
    ) {
        {
            rt::temp!(t, string);
            print_string(Self::line(this), {
                Self::assignment(t.p(), results);
                t.live()
            });
        }
        if vector::<string, allocator<string>>::size(results) > 1
            && Declarable::is_extern_macro(macro_ as *const Declarable)
        {
            // C++ can't return an array.
            vector::<string, allocator<string>>::push_back_move_5(
                arguments,
                &mut rt::scoped(string::with_s(c"to".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            {
                rt::temp!(t, string);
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
                rt::temp!(t, string);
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
        ret: *mut vector<string, allocator<string>>,
        destination: *const Block,
        stack: *const Stack<string>,
        more: *const vector<string, allocator<string>>,
    ) {
        let definitions: *const Stack<DefinitionLocation> = Block::input_definitions(destination);
        *ret = vector::<string, allocator<string>>::new();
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
                vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                    ret,
                    if i.lt(Stack::<string>::above_top(stack)) {
                        Stack::<string>::peek(stack, i)
                    } else {
                        vector::<string, allocator<string>>::index(
                            more,
                            i.offset.wrapping_sub(Stack::<string>::size(stack)),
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
        stack: *const Stack<string>,
        more: *const vector<string, allocator<string>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, vector<string, allocator<string>>);
            rt::temp!(t_2, string);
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
        ret: *mut string,
        this: *mut Self,
        catch_block: optional<*mut Block>,
    ) {
        if !catch_block.to_bool() {
            *ret = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        TorqueCodeGenerator::fresh_catch_name(ret, this as *mut TorqueCodeGenerator);
        let _catch_name = rt::guard(ret);
        print_str(
            print_string(print_str(Self::line(this), c"let ".as_ptr()), ret),
            c"__label = ca_.handler();\n".as_ptr(),
        );
        print_str(Self::line(this), c"{\n".as_ptr());
        string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        print_str(
            print_string(print_str(Self::line(this), c"let _handler = ca_.catch(".as_ptr()), ret),
            c"__label);\n".as_ptr(),
        );
        core::mem::forget(_catch_name);
    }

    pub unsafe fn post_callable_exception_preparation(
        this: *mut Self,
        catch_name: *const string,
        return_type: *const Type,
        mut catch_block: optional<*mut Block>,
        stack: *const Stack<string>,
        exception_object_definition: *const optional<DefinitionLocation>,
    ) {
        if !catch_block.to_bool() {
            return;
        }
        string::resize(&raw mut (*this).indent, string::size(&raw const (*this).indent).wrapping_sub(4));
        print_str(Self::line(this), c"}\n".as_ptr());
        print_str(
            print_string(print_str(Self::line(this), c"if is_handler_used(".as_ptr()), catch_name),
            c"__label) {\n".as_ptr(),
        );
        string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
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
        rt::local!(exception, string);
        Self::define_node(exception, this, optional::<DefinitionLocation>::deref_2(exception_object_definition));
        let _exception = rt::guard(exception);
        print_str(
            print_string(
                print_str(print_string(Self::line(this), exception), c" = ca_.bind_handler(".as_ptr()),
                catch_name,
            ),
            c"__label);\n".as_ptr(),
        );
        Self::emit_goto(
            this,
            *optional::<*mut Block>::deref_mut(&raw mut catch_block),
            stack,
            &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                initializer_list::<string>::of(&rt::scoped([string::new_copy(exception)]).0),
            ))
            .0,
        );
        if !Type::is_never(return_type) {
            print_str(
                print_string(print_str(Self::line(this), c"ca_.bind_label(".as_ptr()), catch_name),
                c"_skip);\n".as_ptr(),
            );
        }
        string::resize(&raw mut (*this).indent, string::size(&raw const (*this).indent).wrapping_sub(4));
        print_str(Self::line(this), c"}\n".as_ptr());
    }

    // ---------------------------------------------------------------------------
    // One function for each instruction.

    pub unsafe fn emit_instruction(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack<string>,
    ) {
        Stack::<string>::push(stack, &mut rt::scoped(string::with_s(c"NONE".as_ptr(), rt::zeroed!(allocator<i8>))).0);
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushUninitializedInstruction::get_value_definition(instruction),
            &rt::scoped(string::with_s(c"NONE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut value = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str_string(
                &raw mut value,
                {
                    add_str(t_2.p(), c"ca_.smi_constant(".as_ptr(), {
                        RustBorder::builtin_id(t.p(), &raw const (*instruction).external_name);
                        t.live()
                    });
                    t_2.live()
                },
                c" as isize)".as_ptr(),
            );
        }
        let _value = rt::guard(&raw mut value);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const value)).0);
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::get_value_definition(instruction),
            &raw const value,
        );
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<NamespaceConstantInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count(Value::type_((*instruction).constant as *const Value))),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<string>::push_many(stack, &raw const results);
        {
            rt::temp!(t, string);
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
        stack: *mut Stack<string>,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).intrinsic as *const Callable);
        let parameter_types = &raw const (*signature).parameter_types.types;
        let return_type = (*signature).return_type;
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments(
            args,
            this,
            parameter_types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<CallIntrinsicInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count(return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<string>::push_many(stack, &raw const results);
        {
            rt::temp!(t, string);
            print_string(Self::line(this), {
                Self::assignment(t.p(), &raw const results);
                t.live()
            });
        }
        // CSAGenerator has checked the types.
        let name: *const string = Callable::external_name((*instruction).intrinsic as *const Callable);
        if eq_str(name, c"%RawDownCast".as_ptr()) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        if vector::<string, allocator<string>>::size(args) == 1 {
                            *t_2.p() = string::new_copy(vector::<string, allocator<string>>::index(args, 0));
                        } else {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"[".as_ptr(), {
                                        join(t.p(), args);
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c"]".as_ptr(),
                            );
                        }
                        t_2.live()
                    }),
                    c";\n".as_ptr(),
                );
            }
        } else if eq_str(name, c"%GetClassMapConstant".as_ptr()) {
            let class_type: *const ClassType = ClassType::cast(*TypeVector::index(
                &raw const (*instruction).specialization_types,
                0,
            ) as *const TypeBase);
            // As in CSAGenerator, a class that isn't the parameter of a TNode.
            let is_known: bool = {
                rt::temp!(t, string);
                crate::lib::string::eq(AggregateType::name(class_type as *const AggregateType), {
                    rt::ok!(Type::get_generated_t_node_type_name(t.p(), class_type as *const Type));
                    t.live()
                })
            };
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_string(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                        RustBorder::typed_function(
                            t_3.p(),
                            {
                                *t.p() = string::with_s(c"GetClassMapConstant".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                *t_2.p() = if is_known {
                                    string::new_copy(AggregateType::name(class_type as *const AggregateType))
                                } else {
                                    string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>))
                                };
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
                if !Type::dyn_is_subtype_of(return_type, (*kind).type_) {
                    continue;
                }
                {
                    rt::temp!(t, string);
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
                                        *TypeVector::index(parameter_types, 0),
                                        vector::<string, allocator<string>>::index(args, 0)
                                    ));
                                } else {
                                    *t.p() = string::new_copy(vector::<string, allocator<string>>::index(args, 0));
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
                rt::temp!(t, string);
                {
                    report_error::<*mut string, string>({
                        add_str_copy(t.p(), c"no built in intrinsic with name ".as_ptr(), name);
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
        stack: *mut Stack<string>,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments(
            args,
            this,
            &raw const (*signature).parameter_types.types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<CallCsaMacroInstruction>(
            &raw mut results,
            this,
            instruction,
            rt::ok!(lowered_slot_count((*signature).return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack::<string>::push_many(stack, &raw const results);
        rt::local!(catch_name, string);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(Self::emit_macro_call(
            this,
            (*instruction).macro_,
            &mut rt::scoped(vector::<string, allocator<string>>::new_move(args)).0,
            &raw const results
        ));
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            (*signature).return_type,
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::get_exception_object_definition(instruction)),
        );
    }

    pub unsafe fn emit_instruction_call_csa_macro_and_branch_instruction(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack<string>,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        let return_type = (*signature).return_type;
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments(
            args,
            this,
            &raw const (*signature).parameter_types.types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<CallCsaMacroAndBranchInstruction>(
            &raw mut results,
            this,
            instruction,
            if Type::is_never(return_type) { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        rt::scoped!(vector<string, allocator<string>>, label_names = vector::<string, allocator<string>>::new());
        rt::scoped!(VectorStringVector, label_values = VectorStringVector::new());
        let labels = &raw const (*signature).labels;
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(labels) {
            {
                rt::temp!(t, string);
                vector::<string, allocator<string>>::push_back_move_5(&raw mut label_names, {
                    TorqueCodeGenerator::fresh_label_name(t.p(), this as *mut TorqueCodeGenerator);
                    t.live()
                });
            }
            VectorStringVector::push_back_move_5(
                &raw mut label_values,
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            );
            vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                args,
                vector::<string, allocator<string>>::index_mut(&raw mut label_names, i),
            );
            let mut j: usize = 0;
            while j < TypeVector::size(&raw const (*LabelDeclarationVector::index(labels, i)).types) {
                {
                    let mut variable = rt::room!(string);
                    TorqueCodeGenerator::fresh_node_name(&raw mut variable, this as *mut TorqueCodeGenerator);
                    let _variable = rt::guard(&raw mut variable);
                    {
                        rt::temp!(t, string);
                        vector::<string, allocator<string>>::push_back_move_5(
                            VectorStringVector::index_mut(&raw mut label_values, i),
                            {
                                add_copy_copy_str(t.p(), &raw const variable, c".value()".as_ptr());
                                t.live()
                            },
                        );
                    }
                    TorqueCodeGenerator::set_definition_variable(
                        this as *mut TorqueCodeGenerator,
                        &rt::ok!(CallCsaMacroAndBranchInstruction::get_label_value_definition(instruction, i, j)),
                        vector::<string, allocator<string>>::back_mut(VectorStringVector::index_mut(
                            &raw mut label_values,
                            i,
                        )),
                    );
                    // Until the end of the function: a variable that is still there gets a
                    // phi where blocks meet.
                    {
                        rt::temp!(t, string);
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(
                                                (&raw mut (*this).declarations as *mut u8)
                                                    .add(offset_of!(stringstream, vptr_16))
                                                    as *mut ostream,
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
                                        *TypeVector::index(
                                            &raw const (*LabelDeclarationVector::index(labels, i)).types,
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
                        rt::temp!(t, string);
                        vector::<string, allocator<string>>::push_back_move_5(args, {
                            add_copy_copy_str(t.p(), &raw const variable, c".p()".as_ptr());
                            t.live()
                        });
                    }
                }
                j += 1;
            }
            print_str(
                print_string(
                    print_str(Self::line(this), c"let ".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(&raw mut label_names, i),
                ),
                c" = ca_.label();\n".as_ptr(),
            );
            i += 1;
        }
        rt::local!(catch_name, string);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(Self::emit_macro_call(
            this,
            (*instruction).macro_,
            &mut rt::scoped(vector::<string, allocator<string>>::new_move(args)).0,
            &raw const results
        ));
        Self::post_callable_exception_preparation(
            this,
            catch_name,
            return_type,
            (*instruction).catch_block,
            &raw const pre_call_stack,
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
        while i < vector::<string, allocator<string>>::size(&raw const label_names) {
            print_str(
                print_string(
                    print_str(Self::line(this), c"if ca_.bind_label(".as_ptr()),
                    vector::<string, allocator<string>>::index_mut(&raw mut label_names, i),
                ),
                c") {\n".as_ptr(),
            );
            string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
            Self::emit_goto(
                this,
                *vector::<*mut Block, allocator<*mut Block>>::index(&raw const (*instruction).label_blocks, i),
                stack,
                VectorStringVector::index_mut(&raw mut label_values, i),
            );
            string::resize(&raw mut (*this).indent, string::size(&raw const (*this).indent).wrapping_sub(4));
            print_str(Self::line(this), c"}\n".as_ptr());
            i += 1;
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack<string>,
    ) {
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(Self::process_arguments(
            args,
            this,
            &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
            &mut rt::scoped(vector::<string, allocator<string>>::new_copy_3(
                &raw const (*instruction).constexpr_arguments
            ))
            .0,
            stack
        ));
        let _args = rt::guard(args);
        let mut result = rt::room!(string);
        TorqueCodeGenerator::definition_to_variable(
            &raw mut result,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::get_value_definition(instruction),
        );
        let _result = rt::guard(&raw mut result);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(&raw const result)).0);
        print_str(
            print_string(
                print_str(
                    print_str(
                        (&raw mut (*this).declarations as *mut u8).add(offset_of!(stringstream, vptr_16))
                            as *mut ostream,
                        *INDENT.p(),
                    ),
                    c"let mut ".as_ptr(),
                ),
                &raw const result,
            ),
            c" = NOT_LAZY;\n".as_ptr(),
        );
        {
            rt::temp!(t, string);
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
        stack: *mut Stack<string>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        if !rt::ok!(Signature::has_context_parameter(Callable::signature((*instruction).builtin as *const Callable))) {
            vector::<string, allocator<string>>::insert_string(
                &raw mut arguments,
                __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::begin_mut(
                    &raw mut arguments,
                )),
                &mut rt::scoped(string::with_s(c"NONE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        let mut call = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_str_string(
                &raw mut call,
                {
                    add(
                        t_5.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"(".as_ptr(), {
                                        RustBorder::builtin_id(
                                            t.p(),
                                            Callable::external_name((*instruction).builtin as *const Callable),
                                        );
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c", &[".as_ptr(),
                            );
                            t_2.live()
                        },
                        {
                            join(t_4.p(), &raw const arguments);
                            t_4.live()
                        },
                    );
                    t_5.live()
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
        rt::local!(result_types, TypeVector);
        rt::ok!(lower_type(
            result_types,
            (*Callable::signature((*instruction).builtin as *const Callable)).return_type
        ));
        let _result_types = rt::guard(result_types);
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<CallBuiltinInstruction>(
            &raw mut results,
            this,
            instruction,
            TypeVector::size(result_types),
        );
        let _results = rt::guard(&raw mut results);
        rt::local!(catch_name, string);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        Stack::<string>::push_many(stack, &raw const results);
        match vector::<string, allocator<string>>::size(&raw const results) {
            0 => {
                print_string(print_str(Self::line(this), c"ca_.call_builtin_void".as_ptr()), &raw const call);
            }
            1 => {
                print_string(
                    print_str(
                        print_string(
                            Self::line(this),
                            vector::<string, allocator<string>>::index(&raw const results, 0),
                        ),
                        c" = ca_.call_builtin".as_ptr(),
                    ),
                    &raw const call,
                );
            }
            _ => {
                // One node stands for all results.
                let mut pair = rt::room!(string);
                {
                    rt::temp!(t, string);
                    add_copy(
                        &raw mut pair,
                        {
                            add_copy_copy_str(
                                t.p(),
                                vector::<string, allocator<string>>::index(&raw const results, 0),
                                c"_and_".as_ptr(),
                            );
                            t.live()
                        },
                        vector::<string, allocator<string>>::index(&raw const results, 1),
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
                while i < vector::<string, allocator<string>>::size(&raw const results) {
                    print_str(
                        print_string(
                            print_str(
                                ostream::shl_usize(
                                    print_str(
                                        print_string(
                                            Self::line(this),
                                            vector::<string, allocator<string>>::index(&raw const results, i),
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
            if TypeVector::empty(result_types) {
                rt::ok!(TypeOracle::get_void_type())
            } else {
                *TypeVector::index(result_types, 0)
            },
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallBuiltinInstruction::get_exception_object_definition(instruction)),
        );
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
        if !rt::ok!(BuiltinPointerType::has_context_parameter((*instruction).type_)) {
            vector::<string, allocator<string>>::insert_string(
                &raw mut arguments,
                __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::begin_mut(
                    &raw mut arguments,
                )),
                &mut rt::scoped(string::with_s(c"NONE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        rt::local!(result, string);
        Self::define_node(result, this, &CallBuiltinPointerInstruction::get_value_definition(instruction, 0));
        let _result = rt::guard(result);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(result)).0);
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                ostream::shl_usize(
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
        stack: *mut Stack<string>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        Stack::<string>::pop_many(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        let return_type = (*Callable::signature((*instruction).runtime_function as *const Callable)).return_type;
        rt::local!(id, string);
        {
            rt::temp!(t, string);
            rt::ok!(RustBorder::enumerator(id, {
                add_str_copy(
                    t.p(),
                    c"Runtime::k".as_ptr(),
                    Callable::external_name((*instruction).runtime_function as *const Callable),
                );
                t.live()
            }));
        }
        let _id = rt::guard(id);
        let mut call = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            add_str_string(
                &raw mut call,
                {
                    add(
                        t_2.p(),
                        {
                            add_str_string(
                                t_3.p(),
                                {
                                    add_str_copy(t.p(), c"(".as_ptr(), id);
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
        let mut results = rt::room!(vector<string, allocator<string>>);
        Self::define_nodes::<CallRuntimeInstruction>(
            &raw mut results,
            this,
            instruction,
            if Type::is_never(return_type) { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        rt::local!(catch_name, string);
        Self::pre_callable_exception_preparation(catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        Stack::<string>::push_many(stack, &raw const results);
        {
            rt::temp!(t, string);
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
            &raw const pre_call_stack,
            &rt::ok!(CallRuntimeInstruction::get_exception_object_definition(instruction)),
        );
    }

    pub unsafe fn emit_instruction_branch_instruction(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack<string>,
    ) {
        let mut condition = rt::room!(string);
        Stack::<string>::pop_string(&raw mut condition, stack);
        let _condition = rt::guard(&raw mut condition);
        {
            rt::temp!(t, string);
            rt::temp!(t_7, vector<string, allocator<string>>);
            rt::temp!(t_3, vector<string, allocator<string>>);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_8, vector<string, allocator<string>>);
            rt::temp!(t_6, vector<string, allocator<string>>);
            rt::temp!(t_5, string);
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
                                                *t_7.p() = vector::<string, allocator<string>>::new();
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
                                *t_8.p() = vector::<string, allocator<string>>::new();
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
        stack: *mut Stack<string>,
    ) {
        print_str(
            print_string(print_str(Self::line(this), c"if ".as_ptr()), &raw const (*instruction).condition),
            c" {\n".as_ptr(),
        );
        string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        Self::emit_goto(this, (*instruction).if_true, stack, &rt::scoped(vector::<string, allocator<string>>::new()).0);
        string::resize(&raw mut (*this).indent, string::size(&raw const (*this).indent).wrapping_sub(4));
        print_str(Self::line(this), c"} else {\n".as_ptr());
        string::add_assign_2(&raw mut (*this).indent, *INDENT.p());
        Self::emit_goto(
            this,
            (*instruction).if_false,
            stack,
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
        );
        string::resize(&raw mut (*this).indent, string::size(&raw const (*this).indent).wrapping_sub(4));
        print_str(Self::line(this), c"}\n".as_ptr());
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
            &rt::scoped(vector::<string, allocator<string>>::new()).0,
        );
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack<string>,
    ) {
        let range: iterator_range<reverse_iterator<__wrap_iter<*const string>>> =
            reversed::<
                *const vector<string, allocator<string>>,
                reverse_iterator<__wrap_iter<*const string>>,
                vector<string, allocator<string>>,
            >(&raw const (*instruction).variable_names);
        let mut begin: reverse_iterator<__wrap_iter<*const string>> = range.begin();
        let end: reverse_iterator<__wrap_iter<*const string>> = range.end();
        while ne_wrap_iter::<*const string>(begin, end) {
            let variable: *const string = begin.deref();
            {
                rt::temp!(t, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(Self::line(this), c"set(".as_ptr()), variable),
                            c", ".as_ptr(),
                        ),
                        {
                            Stack::<string>::pop_string(t.p(), stack);
                            t.live()
                        },
                    ),
                    c");\n".as_ptr(),
                );
            }
            reverse_iterator::<__wrap_iter<*const string>>::inc_2(&raw mut begin);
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
        stack: *mut Stack<string>,
    ) {
        rt::local!(values, string);
        {
            rt::temp!(t, vector<string, allocator<string>>);
            join(values, {
                Stack::<string>::pop_many(t.p(), stack, (*instruction).count);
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
        stack: *mut Stack<string>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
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
        stack: *mut Stack<string>,
    ) {
        match (*instruction).kind {
            AbortInstructionKind::Unreachable => {
                print_str(Self::line(this), c"ca_.unreachable();\n".as_ptr());
            }
            AbortInstructionKind::DebugBreak => {
                print_str(Self::line(this), c"ca_.debug_break();\n".as_ptr());
            }
            AbortInstructionKind::AssertionFailure => {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                print_str(
                    ostream::shl_i32(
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
        stack: *mut Stack<string>,
    ) {
        TorqueCodeGenerator::set_definition_variable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::get_value_definition(instruction),
            Stack::<string>::top(stack),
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
        rt::local!(result, string);
        Self::define_node(result, this, &LoadReferenceInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut offset = rt::room!(string);
        Stack::<string>::pop_string(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack::<string>::pop_string(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(result)).0);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(print_string(Self::line(this), result), c" = ".as_ptr()), {
                                    RustBorder::typed_function(
                                        t_3.p(),
                                        {
                                            *t.p() =
                                                string::with_s(c"LoadReference".as_ptr(), rt::zeroed!(allocator<i8>));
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
                c");\n".as_ptr(),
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
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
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
                                                    *t.p() = string::with_s(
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
    pub text: string,
}

impl BitFieldPlace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn new(struct_type: *const Type, field: *const BitField) -> Self {
        let mut this = Self {
            is_smi: Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic()))
                .base
                .base
                .base
                .base
                .base
                .has_value(),
            is_word: false,
            is_field_word: false,
            text: rt::room!(string),
        };
        this.is_word = this.is_smi || rt::ok!(is_pointer_size_integral_type(struct_type));
        this.is_field_word = rt::ok!(is_pointer_size_integral_type((*field).name_and_type.type_));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add(
                &raw mut this.text,
                {
                    add_str_string(
                        t_2.p(),
                        {
                            to_string(
                                t.p(),
                                (*field).offset.wrapping_add(if this.is_smi {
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
        this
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
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            BitFieldPlace,
            place =
                rt::ok!(BitFieldPlace::new((*instruction).bit_field_struct_type, &raw const (*instruction).bit_field))
        );
        rt::local!(result, string);
        Self::define_node(result, this, &LoadBitFieldInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut word = rt::room!(string);
        Stack::<string>::pop_string(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(result)).0);
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut word, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_smi_to_word(".as_ptr(), &raw const word);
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
                                if place.is_word {
                                    if place.is_field_word {
                                        c"decode_word".as_ptr()
                                    } else {
                                        c"decode_word32_from_word".as_ptr()
                                    }
                                } else if place.is_field_word {
                                    c"decode_word_from_word32".as_ptr()
                                } else {
                                    c"decode_word32".as_ptr()
                                },
                            ),
                            c"(".as_ptr(),
                        ),
                        &raw const place.text,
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
        stack: *mut Stack<string>,
    ) {
        rt::scoped!(
            BitFieldPlace,
            place =
                rt::ok!(BitFieldPlace::new((*instruction).bit_field_struct_type, &raw const (*instruction).bit_field))
        );
        rt::local!(result, string);
        Self::define_node(result, this, &StoreBitFieldInstruction::get_value_definition(instruction));
        let _result = rt::guard(result);
        let mut value = rt::room!(string);
        Stack::<string>::pop_string(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut word = rt::room!(string);
        Stack::<string>::pop_string(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        Stack::<string>::push(stack, &mut rt::scoped(string::new_copy(result)).0);
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut word, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_smi_to_word(".as_ptr(), &raw const word);
                            t.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                });
            }
        }
        let mut update = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            add_str_string(
                &raw mut update,
                {
                    add_str_string(
                        t_3.p(),
                        {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_copy(
                                        t_5.p(),
                                        {
                                            add_str_string(
                                                t_6.p(),
                                                {
                                                    add_copy(
                                                        t_7.p(),
                                                        {
                                                            add_str_string(
                                                                t_8.p(),
                                                                {
                                                                    add_copy(
                                                                        t_9.p(),
                                                                        {
                                                                            add_str_string(
                                                                                t_10.p(),
                                                                                {
                                                                                    add_str_string(
                                                                                        t_2.p(),
                                                                                        {
                                                                                            *t.p() = string::with_s(
                                                                                                c"ca_.".as_ptr(),
                                                                                                rt::zeroed!(
                                                                                                    allocator<i8>
                                                                                                ),
                                                                                            );
                                                                                            t.live()
                                                                                        },
                                                                                        if place.is_word {
                                                                                            if place.is_field_word {
                                                                                                c"update_word".as_ptr()
                                                                                            } else {
                                                                                                c"update_word32_in_word"
                                                                                                    .as_ptr()
                                                                                            }
                                                                                        } else if place.is_field_word {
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
                                                                            t_10.live()
                                                                        },
                                                                        &raw const place.text,
                                                                    );
                                                                    t_9.live()
                                                                },
                                                                c", ".as_ptr(),
                                                            );
                                                            t_8.live()
                                                        },
                                                        &raw const word,
                                                    );
                                                    t_7.live()
                                                },
                                                c", ".as_ptr(),
                                            );
                                            t_6.live()
                                        },
                                        &raw const value,
                                    );
                                    t_5.live()
                                },
                                c", ".as_ptr(),
                            );
                            t_4.live()
                        },
                        if (*instruction).starts_as_zero { c"true".as_ptr() } else { c"false".as_ptr() },
                    );
                    t_3.live()
                },
                c")".as_ptr(),
            );
        }
        let _update = rt::guard(&raw mut update);
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(&raw mut update, {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_word_to_smi(".as_ptr(), &raw const update);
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
    pub parameters: vector<string, allocator<string>>,
    pub count: usize,
}

impl BorderSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: vector::<string, allocator<string>>::new(), count: 0 } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).parameters);
    }

    /// Adds the parameters for one of C++'s, and returns the value of that.
    #[inline]
    pub unsafe fn add_parameter(ret: *mut string, this: *mut Self, type_: *const Type) {
        if Type::dyn_is_constexpr(type_) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::ok!(Self::from_rust(ret, type_, {
                    Self::add(
                        t_3.p(),
                        this,
                        {
                            *t.p() = string::with_s(rt::ok!(c_type_type(type_)), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
            let mut name = rt::room!(string);
            Self::add(
                &raw mut name,
                this,
                &rt::scoped(string::with_s(c"const torque_runtime::LazyNode*".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            let _name = rt::guard(&raw mut name);
            rt::local!(type_name, string);
            rt::ok!(Type::get_generated_t_node_type_name(
                type_name,
                *optional::<*const Type>::deref_mut(&raw mut result)
            ));
            let _type_name = rt::guard(type_name);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                add_str_string(
                    ret,
                    {
                        add_copy(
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
                                                            t_3.p(),
                                                            {
                                                                add_str_string(
                                                                    t_2.p(),
                                                                    {
                                                                        add_str_copy(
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
                                                t_7.live()
                                            },
                                            &raw const name,
                                        );
                                        t_6.live()
                                    },
                                    c"->run(".as_ptr(),
                                );
                                t_5.live()
                            },
                            &raw const name,
                        );
                        t_4.live()
                    },
                    c")); })".as_ptr(),
                );
            }
            return;
        }
        let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
        if struct_type.to_bool() {
            rt::scoped!(vector<string, allocator<string>>, fields = vector::<string, allocator<string>>::new());
            let range: *const vector<Field, allocator<Field>> =
                rt::ok!(AggregateType::fields(
                    *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
                ));
            for field in rt::each(
                vector::<Field, allocator<Field>>::begin(range).__i,
                vector::<Field, allocator<Field>>::end(range).__i,
            ) {
                {
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut fields, {
                        rt::ok!(Self::add_parameter(t.p(), this, (*field).name_and_type.type_));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                add_str_string(
                    ret,
                    {
                        add(
                            t_4.p(),
                            {
                                add_str_string(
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::ok!(Self::typed(ret, type_, {
                Self::add(
                    t_3.p(),
                    this,
                    {
                        *t.p() = string::with_s(*NODE.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        *t_2.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
        labels: *const LabelDeclarationVector,
        arguments: *mut vector<string, allocator<string>>,
    ) {
        for label in rt::each(LabelDeclarationVector::begin(labels).__i, LabelDeclarationVector::end(labels).__i) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                vector::<string, allocator<string>>::push_back_move_5(arguments, {
                    Self::add(
                        t_3.p(),
                        this,
                        {
                            *t.p() =
                                string::with_s(c"compiler::CodeAssemblerLabel*".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
            for type_ in rt::values(
                TypeVector::begin(&raw const (*label).types).__i,
                TypeVector::end(&raw const (*label).types).__i,
            ) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    vector::<string, allocator<string>>::push_back_move_5(arguments, {
                        add_str_string(
                            t_4.p(),
                            {
                                add(
                                    t_5.p(),
                                    {
                                        add_str_string(
                                            t_3.p(),
                                            {
                                                add_str(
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
                                                *t_6.p() = string::with_s(
                                                    c"compiler::CodeAssemblerVariable*".as_ptr(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                *t_7.p() =
                                                    string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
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
    pub unsafe fn add(ret: *mut string, this: *mut Self, type_: *const string, name: *mut string) {
        if string::empty(name) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                string::assign_move(name, {
                    add_str(t_2.p(), c"p_".as_ptr(), {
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            vector::<string, allocator<string>>::push_back_move_5(&raw mut (*this).parameters, {
                add_copy(
                    t_2.p(),
                    {
                        add_copy_copy_str(t.p(), type_, c" ".as_ptr());
                        t.live()
                    },
                    name,
                );
                t_2.live()
            });
        }
        *ret = string::new_move(name);
    }

    #[inline]
    pub unsafe fn text(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_str_string(
                ret,
                {
                    add_str(t_3.p(), c"(compiler::CodeAssemblerState* state_".as_ptr(), {
                        if vector::<string, allocator<string>>::empty(&raw const (*this).parameters) {
                            *t_2.p() = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                        } else {
                            add_str(t_2.p(), c", ".as_ptr(), {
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
    pub unsafe fn typed(ret: *mut string, type_: *const Type, node: *const string) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_str_string(
                ret,
                {
                    add_copy(
                        t_4.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"TNode<".as_ptr(), {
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
    pub unsafe fn from_rust(ret: *mut string, type_: *const Type, value: *const string) {
        rt::local!(name, string);
        rt::ok!(Type::tagglified_cpp_type_name(name, type_));
        let _name = rt::guard(name);
        if eq_str(name, rt::ok!(c_type_type(type_))) {
            *ret = string::new_copy(value);
            return;
        }
        if eq_str(name, c"int31_t".as_ptr()) {
            {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"int31_t(static_cast<int>(".as_ptr(), value);
                        t.live()
                    },
                    c"))".as_ptr(),
                );
            }
            return;
        }
        if matches!(rt::ok!(kind_of(type_)), ConstexprKind::Literal) {
            {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"torque_runtime::ToLiteral(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_str_string(
                ret,
                {
                    add_copy(
                        t_3.p(),
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"static_cast<".as_ptr(), name);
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
    pub unsafe fn to_rust(ret: *mut string, kind: ConstexprKind, value: *const string) {
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"static_cast<intptr_t>(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"torque_runtime::ToInt128(".as_ptr(), value);
                        t.live()
                    },
                    c")".as_ptr(),
                );
            }
            _ => {
                *ret = string::new_copy(value);
            }
        }
    }

    #[inline]
    pub unsafe fn to_rust_type(ret: *mut string, type_: *const Type, value: *const string) {
        Self::to_rust(ret, rt::ok!(kind_of(type_)), value);
    }
}

impl rt::Destroy for BorderSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut BorderSignature) { BorderSignature::destroy(this) }
}

/// The nodes of a struct `value`.
pub unsafe fn nodes_of(ret: *mut vector<string, allocator<string>>, type_: *const Type, value: *const string) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        *ret = {
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                initializer_list::<string>::of(&rt::scoped([string::new_copy(value)]).0),
            )
        };
        return;
    }
    *ret = vector::<string, allocator<string>>::new();
    let _nodes = rt::guard(ret);
    let range: *const vector<Field, allocator<Field>> = rt::ok!(AggregateType::fields(
        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
    ));
    for field in
        rt::each(vector::<Field, allocator<Field>>::begin(range).__i, vector::<Field, allocator<Field>>::end(range).__i)
    {
        {
            rt::local!(range_2, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::ok!(nodes_of(range_2, (*field).name_and_type.type_, {
                    add_copy(
                        t_2.p(),
                        {
                            add_copy_copy_str(t.p(), value, c".".as_ptr());
                            t.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for node in rt::each(
                vector::<string, allocator<string>>::begin_mut(range_2).__i,
                vector::<string, allocator<string>>::end_mut(range_2).__i,
            ) {
                vector::<string, allocator<string>>::push_back_move_5(ret, node);
            }
        }
    }
    core::mem::forget(_nodes);
}

/// A struct of the next nodes in an array `nodes`.
pub unsafe fn struct_of(ret: *mut string, type_: *const Type, next: *mut usize) {
    let mut struct_type: optional<*const StructType> = Type::struct_supertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::ok!(BorderSignature::typed(ret, type_, {
                add_str_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"nodes[".as_ptr(), {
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
    rt::scoped!(vector<string, allocator<string>>, fields = vector::<string, allocator<string>>::new());
    let range: *const vector<Field, allocator<Field>> = rt::ok!(AggregateType::fields(
        *optional::<*const StructType>::deref_mut(&raw mut struct_type) as *const AggregateType
    ));
    for field in
        rt::each(vector::<Field, allocator<Field>>::begin(range).__i, vector::<Field, allocator<Field>>::end(range).__i)
    {
        {
            rt::temp!(t, string);
            vector::<string, allocator<string>>::push_back_move_5(&raw mut fields, {
                rt::ok!(struct_of(t.p(), (*field).name_and_type.type_, next));
                t.live()
            });
        }
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        add_str_string(
            ret,
            {
                add(
                    t_4.p(),
                    {
                        add_str_string(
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
pub unsafe fn extern_macro_function(ret: *mut string, name: *const string, macro_: *const ExternMacro) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    rt::scoped!(BorderSignature, border = BorderSignature::new());
    rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::new());
    let range: *const TypeVector = Signature::types(signature);
    for type_ in rt::values(TypeVector::begin(range).__i, TypeVector::end(range).__i) {
        {
            rt::temp!(t, string);
            vector::<string, allocator<string>>::push_back_move_5(&raw mut arguments, {
                rt::ok!(BorderSignature::add_parameter(t.p(), &raw mut border, type_));
                t.live()
            });
        }
    }
    rt::ok!(BorderSignature::add_labels(&raw mut border, &raw const (*signature).labels, &raw mut arguments));
    let mut call = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, string);
        add_str_string(
            &raw mut call,
            {
                add(
                    t_2.p(),
                    {
                        add_str_string(
                            t_3.p(),
                            {
                                add_copy(
                                    t_4.p(),
                                    {
                                        add_copy_copy_str(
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
    rt::local!(cc, stringstream);
    stringstream::construct(cc);
    let _cc = rt::guard(cc);
    if Type::is_void_or_never(type_) {
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_string(
                                print_str(
                                    (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
    } else if Type::dyn_is_constexpr(type_) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_string(
                                print_str(
                                    print_str(
                                        (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            rt::local!(nodes, vector<string, allocator<string>>);
            rt::ok!(nodes_of(
                nodes,
                type_,
                &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ));
            let _nodes = rt::guard(nodes);
            if vector::<string, allocator<string>>::size(nodes) > 1 {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    BorderSignature::add(
                        t_3.p(),
                        &raw mut border,
                        {
                            *t.p() = string::with_s(c"compiler::Node**".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p() = string::with_s(c"to".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live();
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
                                        print_string(
                                            print_str(
                                                print_str(
                                                    (cc as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
                                                    if vector::<string, allocator<string>>::size(nodes) == 1 {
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
            if vector::<string, allocator<string>>::size(nodes) == 1 {
                print_str(
                    print_string(
                        print_str(
                            (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"  return ".as_ptr(),
                        ),
                        vector::<string, allocator<string>>::index(nodes, 0),
                    ),
                    c";\n".as_ptr(),
                );
            } else {
                let mut i: usize = 0;
                while i < vector::<string, allocator<string>>::size(nodes) {
                    print_str(
                        print_string(
                            print_str(
                                ostream::shl_usize(
                                    print_str(
                                        (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                        c"  to[".as_ptr(),
                                    ),
                                    i,
                                ),
                                c"] = ".as_ptr(),
                            ),
                            vector::<string, allocator<string>>::index(nodes, i),
                        ),
                        c";\n".as_ptr(),
                    );
                    i += 1;
                }
            }
            print_str((cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"}\n".as_ptr());
        } else {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_string(
                                            print_str(
                                                print_str(
                                                    (cc as *mut u8).add(offset_of!(stringstream, vptr_16))
                                                        as *mut ostream,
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
    stringstream::str(ret, cc);
}

/// A member template of CodeStubAssembler for one type.
pub unsafe fn typed_function_definition(
    ret: *mut string,
    full_name: *const string,
    name: *const string,
    type_: *const string,
) {
    let mut callee = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_str_string(
            &raw mut callee,
            {
                add_copy(
                    t_3.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"CodeStubAssembler(state_).".as_ptr(), name);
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
    rt::scoped!(string, reference = string::with_s(c"CodeStubAssembler::Reference{TNode<Object>::UncheckedCast(object), TNode<IntPtrT>::UncheckedCast(offset)}".as_ptr(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(
        string,
        place =
            string::with_s(c", compiler::Node* object, compiler::Node* offset".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    let mut head = rt::room!(string);
    add_copy_copy_str(&raw mut head, full_name, c"(compiler::CodeAssemblerState* state_".as_ptr());
    let _head = rt::guard(&raw mut head);
    if eq_str(name, c"LoadReference".as_ptr()) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add_str_string(
                ret,
                {
                    add_copy(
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
                                                            add_copy(
                                                                t_3.p(),
                                                                {
                                                                    add_str_string(
                                                                        t_2.p(),
                                                                        {
                                                                            *t.p() = string::with_s(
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
                                                        &raw const place,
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
                        &raw const reference,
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
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            add_str_string(
                ret,
                {
                    add_copy(
                        t_8.p(),
                        {
                            add_str_string(
                                t_7.p(),
                                {
                                    add_copy(
                                        t_6.p(),
                                        {
                                            add_str_string(
                                                t_5.p(),
                                                {
                                                    add_copy(
                                                        t_4.p(),
                                                        {
                                                            add_str_string(
                                                                t_3.p(),
                                                                {
                                                                    add_copy(
                                                                        t_2.p(),
                                                                        {
                                                                            add_str_copy(
                                                                                t.p(),
                                                                                c"void ".as_ptr(),
                                                                                &raw const head,
                                                                            );
                                                                            t.live()
                                                                        },
                                                                        &raw const place,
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
                                        &raw const reference,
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        add_str_string(
            ret,
            {
                add_copy(
                    t_5.p(),
                    {
                        add_str_string(
                            t_4.p(),
                            {
                                add_copy(
                                    t_3.p(),
                                    {
                                        add_str_string(
                                            t_2.p(),
                                            {
                                                *t.p() = if eq_str(name, c"ClassHasMapConstant".as_ptr()) {
                                                    string::with_s(c"bool".as_ptr(), rt::zeroed!(allocator<i8>))
                                                } else {
                                                    string::with_s(*NODE.p(), rt::zeroed!(allocator<i8>))
                                                };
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

pub unsafe fn constant_definition(ret: *mut string, kind: ConstexprKind, name: *const string, cpp: *const string) {
    {
        rt::temp!(t, string);
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        add_str_string(
            ret,
            {
                add(
                    t_7.p(),
                    {
                        add_str_string(
                            t_2.p(),
                            {
                                add_copy(
                                    t_3.p(),
                                    {
                                        add_str_string(
                                            t_4.p(),
                                            {
                                                add_str_string(
                                                    t_5.p(),
                                                    {
                                                        *t.p() = string::with_s(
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
pub unsafe fn constant_function(ret: *mut string, kind: ConstexprKind, name: *const string, cpp: *const string) {
    {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        add_str_string(
            ret,
            {
                add(
                    t_6.p(),
                    {
                        add_str_string(t_2.p(), {
                    add_copy(t_3.p(), {
                        add_str_string(t_4.p(), {
                            *t.p() = string::with_s(c_type(kind), rt::zeroed!(allocator<i8>));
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
pub unsafe fn write_exported_macro(cc: *mut ostream, macro_: *const TorqueMacro) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    // `declared`: the Rust function, as C++ sees it.
    rt::scoped!(vector<string, allocator<string>>, declared = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of(&rt::scoped([string::with_s(c"compiler::CodeAssemblerState*".as_ptr(), rt::zeroed!(allocator<i8>))]).0)));
    rt::scoped!(vector<string, allocator<string>>, parameters = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of(&rt::scoped([string::with_s(c"state_".as_ptr(), rt::zeroed!(allocator<i8>))]).0)));
    let mut i: usize = 0;
    while i < TypeVector::size(Signature::types(signature)) {
        {
            let type_ = *TypeVector::index(Signature::types(signature), i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(&raw mut name, c"p_".as_ptr(), {
                    to_string_usize(t.p(), i);
                    t.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            if Type::dyn_is_constexpr(type_) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut parameters, {
                        add_copy(
                            t_2.p(),
                            {
                                add_str_string(
                                    t_3.p(),
                                    {
                                        rt::ok!(Type::tagglified_cpp_type_name(t.p(), type_));
                                        t.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_3.live()
                            },
                            &raw const name,
                        );
                        t_2.live()
                    });
                }
                vector::<string, allocator<string>>::push_back_move_5(
                    &raw mut declared,
                    &mut rt::scoped(string::with_s(rt::ok!(c_type_type(type_)), rt::zeroed!(allocator<i8>))).0,
                );
                {
                    rt::temp!(t, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut arguments, {
                        rt::ok!(BorderSignature::to_rust_type(t.p(), type_, &raw const name));
                        t.live()
                    });
                }
            } else {
                let mut result: optional<*const Type> = rt::ok!(match_lazy(type_));
                if result.to_bool() {
                    rt::local!(type_name, string);
                    rt::ok!(Type::get_generated_t_node_type_name(
                        type_name,
                        *optional::<*const Type>::deref_mut(&raw mut result)
                    ));
                    let _type_name = rt::guard(type_name);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        vector::<string, allocator<string>>::push_back_move_5(&raw mut parameters, {
                            add_copy(
                                t_3.p(),
                                {
                                    add_str_string(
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
                    vector::<string, allocator<string>>::push_back_move_5(
                        &raw mut declared,
                        &mut rt::scoped(string::with_s(
                            c"const torque_runtime::LazyNode*".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    );
                    // It lives until the call is over.
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        vector::<string, allocator<string>>::push_back_move_5(&raw mut arguments, {
                            add_str_string(
                                t_4.p(),
                                {
                                    add_copy(
                                        t_3.p(),
                                        {
                                            add_str_string(
                                                t_2.p(),
                                                {
                                                    add_str_copy(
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
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        vector::<string, allocator<string>>::push_back_move_5(&raw mut parameters, {
                            add_copy(
                                t_3.p(),
                                {
                                    add_str_string(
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
                        rt::local!(range, vector<string, allocator<string>>);
                        rt::ok!(nodes_of(range, type_, &raw const name));
                        let _range = rt::guard(range);
                        for node in rt::each(
                            vector::<string, allocator<string>>::begin_mut(range).__i,
                            vector::<string, allocator<string>>::end_mut(range).__i,
                        ) {
                            vector::<string, allocator<string>>::push_back_move_5(
                                &raw mut declared,
                                &mut rt::scoped(string::with_s(*NODE.p(), rt::zeroed!(allocator<i8>))).0,
                            );
                            vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                                &raw mut arguments,
                                node,
                            );
                        }
                    }
                }
            }
        }
        i += 1;
    }
    for label in rt::each(
        LabelDeclarationVector::begin(&raw const (*signature).labels).__i,
        LabelDeclarationVector::end(&raw const (*signature).labels).__i,
    ) {
        let mut name = rt::room!(string);
        add_str_copy(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name = rt::guard(&raw mut name);
        {
            rt::temp!(t, string);
            vector::<string, allocator<string>>::push_back_move_5(&raw mut parameters, {
                add_str_copy(t.p(), c"compiler::CodeAssemblerLabel* ".as_ptr(), &raw const name);
                t.live()
            });
        }
        vector::<string, allocator<string>>::push_back_move_5(
            &raw mut declared,
            &mut rt::scoped(string::with_s(c"compiler::CodeAssemblerLabel*".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        vector::<string, allocator<string>>::push_back_copy_string_basic_string(&raw mut arguments, &raw const name);
        let mut i: usize = 0;
        while i < TypeVector::size(&raw const (*label).types) {
            {
                let mut variable = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add(
                        &raw mut variable,
                        {
                            add_copy_copy_str(t.p(), &raw const name, c"_parameter_".as_ptr());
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
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    vector::<string, allocator<string>>::push_back_move_5(&raw mut parameters, {
                        add_copy(
                            t_4.p(),
                            {
                                add_str_string(
                                    t_3.p(),
                                    {
                                        add_str(t_2.p(), c"compiler::TypedCodeAssemblerVariable<".as_ptr(), {
                                            rt::ok!(Type::get_generated_t_node_type_name(
                                                t.p(),
                                                *TypeVector::index(&raw const (*label).types, i)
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
                vector::<string, allocator<string>>::push_back_move_5(
                    &raw mut declared,
                    &mut rt::scoped(string::with_s(
                        c"compiler::CodeAssemblerVariable*".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                vector::<string, allocator<string>>::push_back_copy_string_basic_string(
                    &raw mut arguments,
                    &raw const variable,
                );
            }
            i += 1;
        }
    }
    let type_ = (*signature).return_type;
    rt::scoped!(string, rust_name = string::new_copy(Callable::external_name(macro_ as *const Callable)));
    rt::scoped!(string, rust_type = string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, return_type = string::with_s(c"void".as_ptr(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, body = string::new());
    if Type::is_void_or_never(type_) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            string::assign_move(&raw mut body, {
                add_str_string(
                    t_5.p(),
                    {
                        add(
                            t_4.p(),
                            {
                                add_str_string(
                                    t_2.p(),
                                    {
                                        add_str_copy(t.p(), c"  torque_rust::".as_ptr(), &raw const rust_name);
                                        t.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_2.live()
                            },
                            {
                                join(t_3.p(), &raw const arguments);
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
    } else if Type::dyn_is_constexpr(type_) {
        string::assign_str_2(&raw mut rust_type, rt::ok!(c_type_type(type_)));
        {
            rt::temp!(t, string);
            string::assign_move(&raw mut return_type, {
                rt::ok!(Type::tagglified_cpp_type_name(t.p(), type_));
                t.live()
            });
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            string::assign_move(&raw mut body, {
                add_str_string(
                    t_8.p(),
                    {
                        add_str(t_7.p(), c"  return ".as_ptr(), {
                            rt::ok!(BorderSignature::from_rust(t_6.p(), type_, {
                                add_str_string(
                                    t_5.p(),
                                    {
                                        add(
                                            t_4.p(),
                                            {
                                                add_str_string(
                                                    t_2.p(),
                                                    {
                                                        add_str_copy(
                                                            t.p(),
                                                            c"torque_rust::".as_ptr(),
                                                            &raw const rust_name,
                                                        );
                                                        t.live()
                                                    },
                                                    c"(".as_ptr(),
                                                );
                                                t_2.live()
                                            },
                                            {
                                                join(t_3.p(), &raw const arguments);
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
            rt::temp!(t, string);
            string::assign_move(&raw mut return_type, {
                rt::ok!(Type::get_generated_type_name(t.p(), type_));
                t.live()
            });
        }
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        if TypeVector::size(lowered) > 1 {
            string::add_assign_2(&raw mut rust_name, c"_to".as_ptr());
            vector::<string, allocator<string>>::push_back_move_5(
                &raw mut declared,
                &mut rt::scoped(string::with_s(c"compiler::Node**".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            vector::<string, allocator<string>>::push_back_move_5(
                &raw mut arguments,
                &mut rt::scoped(string::with_s(c"nodes".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                string::assign_move(&raw mut body, {
                    add_str_string(
                        t_8.p(),
                        {
                            add(
                                t_7.p(),
                                {
                                    add_str_string(
                                        t_5.p(),
                                        {
                                            add_copy(
                                                t_4.p(),
                                                {
                                                    add_str_string(
                                                        t_3.p(),
                                                        {
                                                            add_str(t_2.p(), c"  compiler::Node* nodes[".as_ptr(), {
                                                                to_string_usize(t.p(), TypeVector::size(lowered));
                                                                t.live()
                                                            });
                                                            t_2.live()
                                                        },
                                                        c"];\n  torque_rust::".as_ptr(),
                                                    );
                                                    t_3.live()
                                                },
                                                &raw const rust_name,
                                            );
                                            t_4.live()
                                        },
                                        c"(".as_ptr(),
                                    );
                                    t_5.live()
                                },
                                {
                                    join(t_6.p(), &raw const arguments);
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
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                string::add_assign(&raw mut body, {
                    add_str_string(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"  return ".as_ptr(), {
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
            string::assign_str_2(&raw mut rust_type, *NODE.p());
            let mut next: usize = 0;
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                string::assign_move(&raw mut body, {
                    add_str_string(
                        t_8.p(),
                        {
                            add(
                                t_7.p(),
                                {
                                    add_str_string(
                                        t_5.p(),
                                        {
                                            add(
                                                t_4.p(),
                                                {
                                                    add_str_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(
                                                                t.p(),
                                                                c"  compiler::Node* nodes[] = {torque_rust::".as_ptr(),
                                                                &raw const rust_name,
                                                            );
                                                            t.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), &raw const arguments);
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
            string::assign_str_2(&raw mut rust_type, *NODE.p());
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                string::assign_move(&raw mut body, {
                    add_str_string(
                        t_8.p(),
                        {
                            add_str(t_7.p(), c"  return ".as_ptr(), {
                                rt::ok!(BorderSignature::typed(t_6.p(), type_, {
                                    add_str_string(
                                        t_5.p(),
                                        {
                                            add(
                                                t_4.p(),
                                                {
                                                    add_str_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(
                                                                t.p(),
                                                                c"torque_rust::".as_ptr(),
                                                                &raw const rust_name,
                                                            );
                                                            t.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), &raw const arguments);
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
                                                            print_string(
                                                                print_str(cc, c"namespace torque_rust {\n".as_ptr()),
                                                                &raw const rust_type,
                                                            ),
                                                            c" ".as_ptr(),
                                                        ),
                                                        &raw const rust_name,
                                                    ),
                                                    c"(".as_ptr(),
                                                ),
                                                {
                                                    join(t.p(), &raw const declared);
                                                    t.live()
                                                },
                                            ),
                                            c");\n}\n".as_ptr(),
                                        ),
                                        &raw const return_type,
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
                &raw const body,
            ),
            c"}\n".as_ptr(),
        );
    }
}

impl RustBorder {
    // ---------------------------------------------------------------------------
    // Constexpr values.

    pub unsafe fn type_name(ret: *mut string, type_: *const Type) {
        if !Type::dyn_is_constexpr(type_) {
            *ret = string::with_s(
                if rt::ok!(match_lazy(type_)).to_bool() { rt::literal(b"Lazy\0") } else { rt::literal(b"Node\0") }
                    as *const i8,
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        match rt::ok!(kind_of(type_)) {
            ConstexprKind::Integer => {
                *ret = string::with_s(c"isize".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Literal => {
                *ret = string::with_s(c"i128".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Bool => {
                *ret = string::with_s(c"bool".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Float => {
                *ret = string::with_s(c"f64".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::String => {
                *ret = string::with_s(c"Str".as_ptr(), rt::zeroed!(allocator<i8>));
            }
        }
    }

    /// Rust text for a constexpr value that is given as C++.
    pub unsafe fn constant(ret: *mut string, type_: *const Type, cpp: *const string) {
        if eq_str(cpp, c"true".as_ptr()) || eq_str(cpp, c"false".as_ptr()) {
            *ret = string::new_copy(cpp);
            return;
        }
        let kind: ConstexprKind = rt::ok!(kind_of(type_));
        if matches!(kind, ConstexprKind::Integer | ConstexprKind::Literal)
            && string::find_first_not_of(cpp, c"0123456789".as_ptr(), 0) == usize::MAX
        {
            *ret = string::new_copy(cpp);
            return;
        }
        // Rust can't name a constant that points to a string, and C++ has no
        // constexpr IntegerLiteral.
        let is_function = matches!(kind, ConstexprKind::String | ConstexprKind::Literal)
            || string::find_str(cpp, c"ca_".as_ptr(), 0) != usize::MAX
            || string::find_str(cpp, c"state_".as_ptr(), 0) != usize::MAX;
        rt::local!(base_name, string);
        name_of_constant(base_name, cpp);
        let _base_name = rt::guard(base_name);
        rt::scoped!(string, name = string::new_copy(base_name));
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        let mut i: i32 = 2;
        loop {
            {
                let mut definition = rt::room!(string);
                if is_function {
                    constant_function(&raw mut definition, kind, &raw const name, cpp);
                } else {
                    constant_definition(&raw mut definition, kind, &raw const name, cpp);
                }
                let _definition = rt::guard(&raw mut definition);
                let pair { first: it, second: is_new } =
                    MapStringBasicStringString::insert::<UniquePtrStringValueTypeString>(
                        if is_function { &raw mut (*border).functions } else { &raw mut (*border).constants },
                        &mut rt::scoped(pair::<string, string>::with_u1_string_ref_string_ref(
                            &raw mut name,
                            &raw mut definition,
                        ))
                        .0,
                    );
                if is_new
                    || crate::lib::string::eq(
                        &raw const (*MapIteratorStringConst::arrow(&raw const it)).second,
                        &raw const definition,
                    )
                {
                    break;
                }
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_2, string);
                    string::assign_move(&raw mut name, {
                        add(
                            t_2.p(),
                            {
                                add_copy_copy_str(t_3.p(), base_name, c"_".as_ptr());
                                t_3.live()
                            },
                            {
                                to_string(t_4.p(), i);
                                t_4.live()
                            },
                        );
                        t_2.live()
                    });
                }
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t, string);
            add_str_string(
                ret,
                {
                    add_str_copy(t.p(), c"border::".as_ptr(), &raw const name);
                    t.live()
                },
                if is_function { c"(state_)".as_ptr() } else { rt::EMPTY.as_ptr() },
            );
        }
    }

    pub unsafe fn enumerator(ret: *mut string, cpp: *const string) {
        rt::ok!(Self::constant(ret, rt::ok!(TypeOracle::get_const_int31_type()), cpp));
    }

    pub unsafe fn builtin_id(ret: *mut string, name: *const string) { add_str_copy(ret, c"builtin::".as_ptr(), name); }

    pub unsafe fn literal(ret: *mut string, value: *const IntegerLiteral) {
        {
            rt::temp!(t, string);
            add_str(ret, if (*value).is_negative() { c"-".as_ptr() } else { rt::EMPTY.as_ptr() }, {
                to_string_usize(t.p(), (*value).absolute_value());
                t.live()
            });
        }
    }

    pub unsafe fn literal_f64(ret: *mut string, value: f64) {
        rt::local!(s, stringstream);
        stringstream::construct(s);
        let _s = rt::guard(s);
        ostream::shl_f64(
            print___iom_t5((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, setprecision(15 + 1)),
            value,
        );
        stringstream::str(ret, s);
        let _text = rt::guard(ret);
        if string::find_first_of(ret, c".e".as_ptr(), 0) == usize::MAX {
            string::add_assign_2(ret, c".0".as_ptr());
        }
        core::mem::forget(_text);
    }

    pub unsafe fn string_literal(ret: *mut string, quoted: *const string) {
        {
            rt::temp!(t, string);
            add_str_string(
                ret,
                {
                    add_str_copy(t.p(), c"c".as_ptr(), quoted);
                    t.live()
                },
                c".as_ptr()".as_ptr(),
            );
        }
    }

    /// The C++ literal in the Rust one.
    pub unsafe fn quoted_string(ret: *mut string, rust: *const string) {
        let begin: usize = string::find_2(rust, b'"' as i8, 0);
        let end: usize = string::rfind_2(rust, b'"' as i8, usize::MAX);
        check!(begin != usize::MAX && begin < end, c"begin != std::string::npos && begin < end");
        string::substr(ret, rust, begin, end.wrapping_sub(begin).wrapping_add(1));
    }

    pub unsafe fn convert(ret: *mut string, to: *const Type, from: *const Type, rust: *const string) {
        let kind: ConstexprKind = rt::ok!(kind_of(to));
        if kind == rt::ok!(kind_of(from)) {
            *ret = string::new_copy(rust);
            return;
        }
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" as isize)".as_ptr(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" as i128)".as_ptr(),
                );
            }
            ConstexprKind::Bool => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".as_ptr(), rust);
                        t.live()
                    },
                    c" != 0)".as_ptr(),
                );
            }
            ConstexprKind::Float => {
                rt::temp!(t, string);
                add_str_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".as_ptr(), rust);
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

    pub unsafe fn static_cast(ret: *mut string, to: *const Type, from: *const Type, rust: *const string) {
        rt::local!(converted, string);
        rt::ok!(Self::convert(converted, to, from, rust));
        let _converted = rt::guard(converted);
        for at_1 in rt::each_in(STATIC_CAST_NARROW.p()) {
            let parts = at_1;
            let name = &raw const (*parts).first;
            let rust_name = &raw const (*parts).second;
            if {
                rt::temp!(t, string);
                eq(
                    *name,
                    string::to_string_view({
                        rt::ok!(Type::dyn_get_constexpr_generated_type_name(t.p(), to));
                        t.live()
                    }),
                )
            } {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    add_str_string(
                        ret,
                        {
                            add_str_string(
                                t_2.p(),
                                {
                                    add_str_string(
                                        t_3.p(),
                                        {
                                            add_str_copy(t.p(), c"(".as_ptr(), converted);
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
        *ret = string::new_copy(converted);
    }
}

pub static STATIC_CAST_NARROW: rt::Const<[pair<string_view, *const i8>; 8]> = rt::Const::new([
    pair::<string_view, *const i8> { first: string_view::of(c"int8_t"), second: c"i8".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"uint8_t"), second: c"u8".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"int16_t"), second: c"i16".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"uint16_t"), second: c"u16".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"char16_t"), second: c"u16".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"int32_t"), second: c"i32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"int31_t"), second: c"i32".as_ptr() },
    pair::<string_view, *const i8> { first: string_view::of(c"uint32_t"), second: c"u32".as_ptr() },
]);

// ---------------------------------------------------------------------------
// The border and the files.

/// Of several macros with one name, the one with the fewest parameters keeps it.
/// Others say how many they have, or if that isn't enough, of which types those
/// are that differ: `Allocate_2`, `IntPtrConstant_constexpr_int32`. So a new one
/// hardly ever changes another's name. Two declarations of the same macro are
/// one function.
pub unsafe fn name_overloads(
    name: *const string,
    macros: *mut vector<*const ExternMacro, allocator<*const ExternMacro>>,
    names: *mut MapStringBasicStringExternMacro,
) {
    let mut types = NameOverloadsClosure_3 { _empty: 0 };
    let mut are_same = NameOverloadsClosure_5 { types: &raw mut types };
    let name_of = NameOverloadsClosure_6 { _empty: 0 };
    rt::scoped!(
        vector<*const ExternMacro, allocator<*const ExternMacro>>,
        overloads = vector::<*const ExternMacro, allocator<*const ExternMacro>>::new()
    );
    for mut macro_ in rt::values(
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(macros).__i,
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(macros).__i,
    ) {
        if none_of_wrap_iter::<*mut *const ExternMacro, NameOverloadsClosure_4>(
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(&raw mut overloads),
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(&raw mut overloads),
            NameOverloadsClosure_4 { are_same: &raw mut are_same, macro_: &raw mut macro_ },
        ) {
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::push_back_copy_5(&raw mut overloads, macro_);
        }
    }
    stable_sort(
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(&raw mut overloads),
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(&raw mut overloads),
        NameOverloadsClosure { types: &raw mut types },
    );
    let first: *const TypeVector = NameOverloadsClosure_3::call(
        &raw const types,
        *vector::<*const ExternMacro, allocator<*const ExternMacro>>::index_mut(&raw mut overloads, 0),
    );
    rt::scoped!(UnorderedSetString, taken = UnorderedSetString::new());
    for overload in rt::values(
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(&raw mut overloads).__i,
        vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(&raw mut overloads).__i,
    ) {
        let own: *const TypeVector = NameOverloadsClosure_3::call(&raw const types, overload);
        rt::scoped!(string, other_types = string::new());
        rt::scoped!(string, all_types = string::new());
        let mut i: usize = 0;
        while i < TypeVector::size(own) {
            if i >= TypeVector::size(first) || *TypeVector::index(own, i) != *TypeVector::index(first, i) {
                {
                    rt::temp!(t, string);
                    string::add_assign(&raw mut other_types, {
                        rt::ok!(NameOverloadsClosure_6::call(t.p(), &raw const name_of, *TypeVector::index(own, i)));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                string::add_assign(&raw mut all_types, {
                    rt::ok!(NameOverloadsClosure_6::call(t.p(), &raw const name_of, *TypeVector::index(own, i)));
                    t.live()
                });
            }
            i += 1;
        }
        let is_only_one_of_its_size = count_if::<*const ExternMacro, NameOverloadsClosure_2>(
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(&raw mut overloads),
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(&raw mut overloads),
            NameOverloadsClosure_2 { types: &raw mut types, own },
        ) == 1;
        rt::scoped!(string, full_name = string::new());
        {
            rt::temp!(t, [string; 3]);
            let range: initializer_list<string> = {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                initializer_list::<string>::of({
                    {
                        let a = t.p() as *mut string;
                        if is_only_one_of_its_size
                            && overload
                                != *vector::<*const ExternMacro, allocator<*const ExternMacro>>::index_mut(
                                    &raw mut overloads,
                                    0,
                                )
                        {
                            add_str(a, c"_".as_ptr(), {
                                to_string_usize(t_2.p(), TypeVector::size(own));
                                t_2.live()
                            });
                        } else {
                            *a = string::new_copy(&raw const other_types);
                        }
                        let _part = rt::part(a);
                        *a.add(1) = string::new_copy(&raw const all_types);
                        let _part_2 = rt::part(a.add(1));
                        add(
                            a.add(2),
                            {
                                add_copy_copy_str(t_3.p(), &raw const all_types, c"_to".as_ptr());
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
                    t.live()
                })
            };
            for what in rt::each(range.begin(), range.end()) {
                {
                    rt::temp!(t_2, string);
                    string::assign_move(&raw mut full_name, {
                        add_copy_copy(t_2.p(), name, what);
                        t_2.live()
                    });
                }
                if UnorderedSetString::insert_copy_3(&raw mut taken, &raw const full_name).second {
                    break;
                }
            }
        }
        for macro_ in rt::values(
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::begin_mut(macros).__i,
            vector::<*const ExternMacro, allocator<*const ExternMacro>>::end_mut(macros).__i,
        ) {
            if NameOverloadsClosure_5::call(&raw const are_same, macro_, overload) {
                string::assign_str_str_2(
                    MapStringBasicStringExternMacro::index_copy_3(names, &raw const macro_),
                    &raw const full_name,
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
    pub unsafe fn call(this: *const Self, macro_: *const ExternMacro) -> *const TypeVector {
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
        crate::src::torque::copies::lib::vector::eq(
            NameOverloadsClosure_3::call((*this).types, a),
            NameOverloadsClosure_3::call((*this).types, b),
        ) && (*Callable::signature(a as *const Callable)).return_type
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
    pub unsafe fn call(ret: *mut string, this: *const Self, type_: *const Type) {
        // Not every constexpr type has a simple name.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(ret, c"_".as_ptr(), {
                name_for(t_2.p(), {
                    if Type::dyn_is_constexpr(type_) {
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
        TypeVector::size(NameOverloadsClosure_3::call((*this).types, a))
            < TypeVector::size(NameOverloadsClosure_3::call((*this).types, b))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_2 {
    pub types: *mut NameOverloadsClosure_3,
    pub own: *const TypeVector,
}

impl NameOverloadsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool {
        TypeVector::size(NameOverloadsClosure_3::call((*this).types, it)) == TypeVector::size((*this).own)
    }
}

rt::forward!(NameOverloadsClosure_4 as CallWithSeed<*const ExternMacro, bool, 0, 0>: call(this: *const Self, it: *const ExternMacro) -> bool = Self::call);
rt::forward!(NameOverloadsClosure as CallWithContext<*const ExternMacro, *const ExternMacro, bool>: call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool = Self::call);
rt::forward!(NameOverloadsClosure_2 as CallWithSeed<*const ExternMacro, bool, 0, 0>: call(this: *const Self, it: *const ExternMacro) -> bool = Self::call);

impl RustBorder {
    /// Functions of the border.
    pub unsafe fn extern_macro_name(ret: *mut string, macro_: *const ExternMacro) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        if MapStringBasicStringExternMacro::empty(&raw const (*border).extern_macro_names) {
            rt::local!(overloads, MapExternMacro);
            MapExternMacro::construct(overloads);
            let _overloads = rt::guard(overloads);
            let range: *const VectorDeclarable = GlobalContext::all_declarables();
            for declarable in rt::each(VectorDeclarable::begin(range).__i, VectorDeclarable::end(range).__i) {
                let it: *mut ExternMacro = ExternMacro::dynamic_cast_mut((*declarable).get());
                if !it.is_null() {
                    vector::<*const ExternMacro, allocator<*const ExternMacro>>::push_back_copy_5(
                        MapExternMacro::index_copy_string(overloads, Callable::external_name(it as *const Callable)),
                        it,
                    );
                }
            }
            let mut begin: MapIteratorExternMacro = MapExternMacro::begin_mut(overloads);
            let end: MapIteratorExternMacro = MapExternMacro::end_mut(overloads);
            while ne::<
                string,
                vector<*const ExternMacro, allocator<*const ExternMacro>>,
                __tree_node<ValueTypeExternMacro, PairStringBasicStringExternMacro>,
            >(begin, end)
            {
                let parts: *mut PairStringBasicStringExternMacro = MapIteratorExternMacro::deref(&raw const begin);
                let name = &raw const (*parts).first;
                let macros = &raw mut (*parts).second;
                rt::ok!(name_overloads(name, macros, &raw mut (*border).extern_macro_names));
                MapIteratorExternMacro::inc(&raw mut begin);
            }
        }
        let name = MapStringBasicStringExternMacro::at_k(&raw mut (*border).extern_macro_names, &raw const macro_)
            as *const string;
        if !MapStringBasicStringString::contains(&raw const (*border).functions, name) {
            {
                rt::temp!(t, string);
                rt::ok!(extern_macro_function(t.p(), name, macro_));
                let a = t.live();
                string::assign_move(
                    MapStringBasicStringString::index_copy_string_basic_string_string(
                        &raw mut (*border).functions,
                        name,
                    ),
                    a,
                );
            }
        }
        *ret = string::new_copy(name);
    }

    pub unsafe fn typed_function(ret: *mut string, name: *const string, type_: *const string) {
        let mut full_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add(
                &raw mut full_name,
                {
                    add_copy_copy_str(t.p(), name, c"_".as_ptr());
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
            rt::temp!(t, string);
            typed_function_definition(t.p(), &raw const full_name, name, type_);
            let a = t.live();
            string::assign_move(
                MapStringBasicStringString::index_copy_string_basic_string_string(
                    &raw mut (*ContextualVariable::<Self, Self>::get()).functions,
                    &raw const full_name,
                ),
                a,
            );
        }
        add_str_copy(ret, c"border::".as_ptr(), &raw const full_name);
    }
}

/// `src/builtins/array-at.tq` is `builtins/array_at.rs`, the module
/// `builtins::array_at`.
pub unsafe fn module_path(ret: *mut vector<string, allocator<string>>, source: SourceId) {
    rt::local!(path, string);
    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(path, source));
    let _path = rt::guard(path);
    if string::starts_with_str(path, c"src/".as_ptr()) {
        {
            rt::temp!(t, string);
            string::assign_move(path, {
                string::substr(t.p(), path, 4, usize::MAX);
                t.live()
            });
        }
    }
    replace(string::begin_mut(path), string::end_mut(path), &(b'-' as i8), &(b'_' as i8));
    *ret = vector::<string, allocator<string>>::new();
    let _parts = rt::guard(ret);
    rt::local!(s, stringstream);
    stringstream::construct_with_s_copy(s, path, ios_base::IN | ios_base::OUT);
    let _s = rt::guard(s);
    {
        rt::scoped!(string, part = string::new());
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            rt::ok!(getline_with_dlm(s as *mut istream, &raw mut part, b'/' as i8)),
            -3,
        )) {
            // The keywords of Rust that are no keywords of Torque.
            if MODULE_PATH_KEYWORDS_GUARD.begin() {
                {
                    rt::temp!(t, [string; 23]);
                    UnorderedSetString::construct(
                        MODULE_PATH_KEYWORDS.start(),
                        initializer_list::<string>::of({
                            {
                                let a = t.p() as *mut string;
                                *a = string::with_s(c"async".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(1) = string::with_s(c"await".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(2) = string::with_s(c"crate".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(3) = string::with_s(c"dyn".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(4) = string::with_s(c"enum".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(5) = string::with_s(c"fn".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(6) = string::with_s(c"impl".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(7) = string::with_s(c"in".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(8) = string::with_s(c"loop".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(9) = string::with_s(c"match".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(10) = string::with_s(c"mod".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(11) = string::with_s(c"move".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(12) = string::with_s(c"mut".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(13) = string::with_s(c"pub".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(14) = string::with_s(c"ref".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(15) = string::with_s(c"self".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(16) = string::with_s(c"static".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(17) = string::with_s(c"struct".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(18) = string::with_s(c"super".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(19) = string::with_s(c"trait".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(20) = string::with_s(c"unsafe".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(21) = string::with_s(c"use".as_ptr(), rt::zeroed!(allocator<i8>));

                                *a.add(22) = string::with_s(c"where".as_ptr(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        }),
                    );
                }
                rt::at_exit!(MODULE_PATH_KEYWORDS.start());
                MODULE_PATH_KEYWORDS_GUARD.end();
            }
            {
                rt::temp!(t, string);
                vector::<string, allocator<string>>::push_back_move_5(ret, {
                    if UnorderedSetString::contains_string(MODULE_PATH_KEYWORDS.p(), &raw const part) {
                        add_copy_copy_str(t.p(), &raw const part, c"_".as_ptr());
                    } else {
                        *t.p() = string::new_copy(&raw const part);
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
    ret: *mut string,
    parts: *const vector<string, allocator<string>>,
    count: usize,
    separator: *const string,
) {
    *ret = string::new();
    let _text = rt::guard(ret);
    for i in 0..count {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            string::add_assign(ret, {
                add_copy_copy(
                    t_2.p(),
                    {
                        *t.p() = if i != 0 {
                            string::new_copy(separator)
                        } else {
                            string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))
                        };
                        t.live()
                    },
                    vector::<string, allocator<string>>::index(parts, i),
                );
                t_2.live()
            });
        }
    }
    core::mem::forget(_text);
}

impl RustBorder {
    /// The code for a .tq file.
    pub unsafe fn add_file(source: SourceId, code: *const string) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        rt::local!(path, vector<string, allocator<string>>);
        rt::ok!(module_path(path, source));
        let _path = rt::guard(path);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            add_copy(
                t_3.p(),
                {
                    add_str_string(
                        t_2.p(),
                        {
                            add_str_copy(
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
            string::assign_move(
                MapStringBasicStringString::index_string(&raw mut (*border).files, {
                    add_str_string(
                        t_5.p(),
                        {
                            joined(t_6.p(), path, vector::<string, allocator<string>>::size(path), {
                                *t_4.p() = string::with_s(c"/".as_ptr(), rt::zeroed!(allocator<i8>));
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
        let mut i: usize = vector::<string, allocator<string>>::size(path);
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            let parent: *mut string = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                MapStringBasicStringString::index_string(&raw mut (*border).files, {
                    add_str_string(
                        t_3.p(),
                        {
                            joined(t_2.p(), path, i, {
                                *t.p() = string::with_s(c"/".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        if i != 0 { c"/mod.rs".as_ptr() } else { c"mod.rs".as_ptr() },
                    );
                    t_3.live()
                })
            };
            let mut declaration = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str_string(
                    &raw mut declaration,
                    {
                        add_str_copy(t.p(), c"pub mod ".as_ptr(), vector::<string, allocator<string>>::index(path, i));
                        t.live()
                    },
                    c";\n".as_ptr(),
                );
            }
            let _declaration = rt::guard(&raw mut declaration);
            if string::find(parent, &raw const declaration, 0) != usize::MAX {
                break;
            }
            string::add_assign(parent, &raw const declaration);
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_str_string(
                t_4.p(),
                {
                    add_str(t_3.p(), c"pub use ".as_ptr(), {
                        joined(t_2.p(), path, vector::<string, allocator<string>>::size(path), {
                            *t.p() = string::with_s(c"::".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                },
                c"::*;\n".as_ptr(),
            );
            let a = t_4.live() as *const string;
            string::add_assign(
                MapStringBasicStringString::index_string(&raw mut (*border).files, {
                    *t_5.p() = string::with_s(c"mod.rs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                }),
                a,
            );
        }
        rt::scoped!(string, prefix = string::with_s(c"border::".as_ptr(), rt::zeroed!(allocator<i8>)));
        let mut at: usize = string::find(code, &raw const prefix, 0);
        while at != usize::MAX {
            at = at.wrapping_add(string::size(&raw const prefix));
            let mut end = at;
            while isalnum(*string::index(code, end) as u8 as i32) != 0 || *string::index(code, end) as u8 == b'_' {
                end = end.wrapping_add(1);
            }
            {
                rt::temp!(t, string);
                SetStringString::insert(&raw mut (*border).used, {
                    string::substr(t.p(), code, at, end.wrapping_sub(at));
                    t.live()
                });
            }
            at = string::find(code, &raw const prefix, at);
        }
    }
}

/// A list for a macro in port/modules/: it puts its lines behind those that it
/// is given, and calls the next macro with all of them.
pub unsafe fn write_rust_list(out: *mut ostream, name: *const string, lines: *const string) {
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
pub unsafe fn machine_type_name(ret: *mut string, type_: *const Type) {
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_smi_type())) {
        *ret = string::with_s(c"TaggedSigned".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_heap_object_type())) {
        *ret = string::with_s(c"TaggedPointer".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if Type::dyn_is_subtype_of(type_, rt::ok!(TypeOracle::get_tagged_type())) {
        *ret = string::with_s(c"AnyTagged".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if MACHINE_TYPE_NAME_UNTAGGED_GUARD.begin() {
        {
            rt::temp!(t, [pair<string, string>; 17]);
            UnorderedMapStringBasicStringString::construct(
                MACHINE_TYPE_NAME_UNTAGGED.start(),
                initializer_list::<pair<string, string>>::of({
                    {
                        let a = t.p() as *mut pair<string, string>;
                        *a = pair::<string, string>::with_u1_i8_array_i8::<6, 6>(
                            rt::literal(b"BoolT\0"),
                            rt::literal(b"Int32\0"),
                        );

                        *a.add(1) = pair::<string, string>::with_u1_i8_array_i8::<6, 5>(
                            rt::literal(b"Int8T\0"),
                            rt::literal(b"Int8\0"),
                        );

                        *a.add(2) = pair::<string, string>::with_u1_i8_array_i8::<7, 6>(
                            rt::literal(b"Uint8T\0"),
                            rt::literal(b"Uint8\0"),
                        );

                        *a.add(3) = pair::<string, string>::with_u1_i8_array_i8::<7, 6>(
                            rt::literal(b"Int16T\0"),
                            rt::literal(b"Int16\0"),
                        );

                        *a.add(4) = pair::<string, string>::with_u1_i8_array_i8::<8, 7>(
                            rt::literal(b"Uint16T\0"),
                            rt::literal(b"Uint16\0"),
                        );

                        *a.add(5) = pair::<string, string>::with_u1_i8_array_i8::<7, 6>(
                            rt::literal(b"Int32T\0"),
                            rt::literal(b"Int32\0"),
                        );

                        *a.add(6) = pair::<string, string>::with_u1_i8_array_i8::<8, 7>(
                            rt::literal(b"Uint32T\0"),
                            rt::literal(b"Uint32\0"),
                        );

                        *a.add(7) = pair::<string, string>::with_u1_i8_array_i8::<7, 6>(
                            rt::literal(b"Int64T\0"),
                            rt::literal(b"Int64\0"),
                        );

                        *a.add(8) = pair::<string, string>::with_u1_i8_array_i8::<8, 7>(
                            rt::literal(b"Uint64T\0"),
                            rt::literal(b"Uint64\0"),
                        );

                        *a.add(9) = pair::<string, string>::with_u1_i8_array_i8::<21, 6>(
                            rt::literal(b"AdditiveSafeIntegerT\0"),
                            rt::literal(b"Int64\0"),
                        );

                        *a.add(10) = pair::<string, string>::with_u1_i8_array_i8::<8, 7>(
                            rt::literal(b"IntPtrT\0"),
                            rt::literal(b"IntPtr\0"),
                        );

                        *a.add(11) = pair::<string, string>::with_u1_i8_array_i8::<9, 8>(
                            rt::literal(b"UintPtrT\0"),
                            rt::literal(b"UintPtr\0"),
                        );

                        *a.add(12) = pair::<string, string>::with_u1_i8_array_i8::<8, 8>(
                            rt::literal(b"RawPtrT\0"),
                            rt::literal(b"Pointer\0"),
                        );

                        *a.add(13) = pair::<string, string>::with_u1_i8_array_i8::<16, 7>(
                            rt::literal(b"Float16RawBitsT\0"),
                            rt::literal(b"Uint16\0"),
                        );

                        *a.add(14) = pair::<string, string>::with_u1_i8_array_i8::<9, 8>(
                            rt::literal(b"Float32T\0"),
                            rt::literal(b"Float32\0"),
                        );

                        *a.add(15) = pair::<string, string>::with_u1_i8_array_i8::<9, 8>(
                            rt::literal(b"Float64T\0"),
                            rt::literal(b"Float64\0"),
                        );

                        *a.add(16) = pair::<string, string>::with_u1_i8_array_i8::<9, 8>(
                            rt::literal(b"Simd128T\0"),
                            rt::literal(b"Simd128\0"),
                        );
                    }
                    t.live()
                }),
            );
        }
        rt::at_exit!(MACHINE_TYPE_NAME_UNTAGGED.start());
        MACHINE_TYPE_NAME_UNTAGGED_GUARD.end();
    }
    let it: __hash_map_const_iterator<__hash_const_iterator<*mut HashNodeStringBasicStringString>> = {
        rt::temp!(t, string);
        UnorderedMapStringBasicStringString::find_string(MACHINE_TYPE_NAME_UNTAGGED.p(), {
            rt::ok!(Type::get_generated_t_node_type_name(t.p(), type_));
            t.live()
        })
    };
    if eq_hash_const_iterator::<string, string>(
        it,
        UnorderedMapStringBasicStringString::end(MACHINE_TYPE_NAME_UNTAGGED.p()),
    ) {
        {
            report_error_5::<[i8; 48], Type>(rt::literal(b"no MachineType in Rust for a parameter of type \0"), type_);
            return rt::nothing();
        };
    }
    *ret = string::new_copy(&raw const (*it.arrow()).second);
}

pub static MACHINE_TYPE_NAME_UNTAGGED: rt::Late<UnorderedMapStringBasicStringString> = rt::Late::zeroed();

pub static MACHINE_TYPE_NAME_UNTAGGED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// What Torque adds to the lists of all builtins and all descriptors, like
/// builtin-definitions.h.
pub unsafe fn builtin_lists(ret: *mut string) {
    rt::local!(builtins, stringstream);
    stringstream::construct(builtins);
    let _builtins = rt::guard(builtins);
    rt::local!(descriptors, stringstream);
    stringstream::construct(descriptors);
    let _descriptors = rt::guard(descriptors);
    let mut line = rt::room!(string);
    add_str_string(
        &raw mut line,
        &mut rt::scoped(string::with_s(*INDENT.p(), rt::zeroed!(allocator<i8>))).0,
        *INDENT.p(),
    );
    let _k_line = rt::guard(&raw mut line);
    let range: *const VectorDeclarable = GlobalContext::all_declarables();
    for declarable in rt::each(VectorDeclarable::begin(range).__i, VectorDeclarable::end(range).__i) {
        let builtin = Builtin::dynamic_cast((*declarable).get()) as *const Builtin;
        if builtin.is_null() || Callable::is_external(builtin as *const Callable) {
            continue;
        }
        let name: *const string = Callable::external_name(builtin as *const Callable);
        print_str(
            print_string(
                print_str(
                    print_string(
                        (builtins as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
            print_string((builtins as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, name);
            print_string(
                print_string(
                    (descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    &raw const line,
                ),
                name,
            );
            if !Builtin::has_custom_interface_descriptor(builtin) {
                let signature: *const Signature = Callable::signature(builtin as *const Callable);
                let has_context: bool = rt::ok!(Signature::has_context_parameter(signature));
                rt::local!(results, TypeVector);
                rt::ok!(lower_type(results, (*signature).return_type));
                let _results = rt::guard(results);
                print_str(
                    print_str(
                        print_str(
                            ostream::shl_usize(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                    c"(".as_ptr(),
                                ),
                                TypeVector::size(results),
                            ),
                            c", ".as_ptr(),
                        ),
                        if has_context { c"true".as_ptr() } else { c"false".as_ptr() },
                    ),
                    c",".as_ptr(),
                );
                {
                    for type_ in rt::values(TypeVector::begin(results).__i, TypeVector::end(results).__i) {
                        {
                            rt::temp!(t, string);
                            print_string(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
                    while i < TypeVector::size(parameters) {
                        {
                            rt::temp!(t, string);
                            print_string(
                                print_str(
                                    (descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                    c" ".as_ptr(),
                                ),
                                {
                                    rt::ok!(machine_type_name(t.p(), *TypeVector::index(parameters, i)));
                                    t.live()
                                },
                            );
                        }
                        i += 1;
                    }
                }
                print_str(
                    (descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c")".as_ptr(),
                );
            }
            print_str((descriptors as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"\n".as_ptr());
        } else if Builtin::is_var_args_java_script(builtin) {
            print_str(
                (builtins as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"kDontAdaptArgumentsSentinel".as_ptr(),
            );
        } else {
            print_str(
                ostream::shl_usize(
                    print_str(
                        (builtins as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"JSParameterCount(".as_ptr(),
                    ),
                    Signature::explicit_count(Callable::signature(builtin as *const Callable)),
                ),
                c")".as_ptr(),
            );
        }
        print_str((builtins as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c")\n".as_ptr());
    }
    rt::local!(out, stringstream);
    stringstream::construct(out);
    let _out = rt::guard(out);
    print_str((out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"//! The builtins that are written in Torque, and the descriptors of those that JavaScript\n//! can't call. Written by Torque.\n".as_ptr());
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        write_rust_list(
            (out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            {
                *t.p() = string::with_s(c"torque_list".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                stringstream::str(t_2.p(), builtins);
                t_2.live()
            },
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        write_rust_list(
            (out as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            {
                *t.p() = string::with_s(c"torque_descriptor_list".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                stringstream::str(t_2.p(), descriptors);
                t_2.live()
            },
        );
    }
    stringstream::str(ret, out);
}

impl RustBorder {
    /// All files to write, by name.
    pub unsafe fn files(ret: *mut MapStringBasicStringString) {
        let border: *mut Self = ContextualVariable::<Self, Self>::get();
        rt::local!(h, stringstream);
        stringstream::construct(h);
        let _h = rt::guard(h);
        rt::local!(cc, stringstream);
        stringstream::construct(cc);
        let _cc = rt::guard(cc);
        print_str(
            (h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            c"// The constants of V8 that Torque's Rust code names, and the functions that it calls.\n".as_ptr(),
        );
        {
            rt::local!(include_guard, IncludeGuardScope);
            IncludeGuardScope::construct(
                include_guard,
                (h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &mut rt::scoped(string::with_s(c"torque-border.h".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
            let _include_guard = rt::guard(include_guard);
            {
                let range: *const SetCppInclude = GlobalContext::cpp_includes();
                let mut begin: __tree_const_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>> =
                    SetCppInclude::begin(range);
                let end: __tree_const_iterator<CppInclude, *mut __tree_node<CppInclude, CppInclude>> =
                    SetCppInclude::end(range);
                while ne_tree_const_iterator::<CppInclude, __tree_node<CppInclude, CppInclude>>(begin, end) {
                    let include: *const CppInclude = __tree_const_iterator::<
                        CppInclude,
                        *mut __tree_node<CppInclude, CppInclude>,
                    >::deref::<CppInclude>(&raw const begin);
                    if CppInclude::csa_selected(include) {
                        {
                            rt::temp!(t, string);
                            print_str(
                                print_string(
                                    print_str(
                                        (h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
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
                    __tree_const_iterator::<CppInclude, *mut __tree_node<CppInclude, CppInclude>>::inc(&raw mut begin);
                }
            }
            print_str((h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"#include \"src/builtins/torque-runtime.h\"\n#include \"src/codegen/code-stub-assembler-inl.h\"\n#include \"torque-generated/csa-types.h\"\n#include \"torque-generated/exported-macros-assembler.h\"\n\n".as_ptr());
            rt::local!(namespaces, NamespaceScope);
            NamespaceScope::construct(
                namespaces,
                (h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_s(c"v8".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"internal".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"torque_border".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let mut begin: MapIteratorStringConst =
                MapStringBasicStringString::begin_mut_3(&raw mut (*border).constants);
            let end: MapIteratorStringConst = MapStringBasicStringString::end_mut_2(&raw mut (*border).constants);
            while ne::<string, string, TreeNodeStringConst>(begin, end) {
                let parts = MapIteratorStringConst::deref(&raw const begin) as *const pair<string, string>;
                let name = &raw const (*parts).first;
                let definition = &raw const (*parts).second;
                if SetStringString::contains_string(&raw const (*border).used, name) {
                    print_string((h as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, definition);
                }
                MapIteratorStringConst::inc(&raw mut begin);
            }
        }
        print_str((cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"// The functions of V8 that Torque's Rust code calls.\n#include \"torque_generated/torque-border.h\"\n\n#include \"src/builtins/builtins.h\"\n\n".as_ptr());
        {
            rt::local!(namespaces, NamespaceScope);
            NamespaceScope::construct(
                namespaces,
                (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_s(c"v8".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"internal".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"torque_border".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let mut begin: MapIteratorStringConst =
                MapStringBasicStringString::begin_mut_3(&raw mut (*border).functions);
            let end: MapIteratorStringConst = MapStringBasicStringString::end_mut_2(&raw mut (*border).functions);
            while ne::<string, string, TreeNodeStringConst>(begin, end) {
                let parts = MapIteratorStringConst::deref(&raw const begin) as *const pair<string, string>;
                let name = &raw const (*parts).first;
                let definition = &raw const (*parts).second;
                if SetStringString::contains_string(&raw const (*border).used, name) {
                    print_string((cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, definition);
                }
                MapIteratorStringConst::inc(&raw mut begin);
            }
        }
        {
            rt::local!(namespaces, NamespaceScope);
            NamespaceScope::construct(
                namespaces,
                (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_s(c"v8".as_ptr(), rt::zeroed!(allocator<i8>)),
                        string::with_s(c"internal".as_ptr(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let range: *const VectorDeclarable = GlobalContext::all_declarables();
            for declarable in rt::each(VectorDeclarable::begin(range).__i, VectorDeclarable::end(range).__i) {
                let macro_: *mut TorqueMacro = TorqueMacro::dynamic_cast_mut((*declarable).get());
                if !macro_.is_null() && TorqueMacro::is_exported_to_csa(macro_) {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                        position_activator,
                        &mut Declarable::position(macro_ as *const Declarable),
                    );
                    let _position_activator = rt::guard(position_activator);
                    rt::ok!(write_exported_macro(
                        (cc as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        macro_
                    ));
                }
            }
        }
        MapStringBasicStringString::construct_copy(ret, &raw const (*border).files);
        let _files = rt::guard(ret);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::ok!(builtin_lists(t.p()));
            let a = t.live();
            string::assign_move(
                MapStringBasicStringString::index_string(ret, {
                    *t_2.p() = string::with_s(c"torque_builtins.rs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            stringstream::str(t.p(), h);
            let a = t.live();
            string::assign_move(
                MapStringBasicStringString::index_string(ret, {
                    *t_2.p() = string::with_s(c"torque-border.h".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            stringstream::str(t.p(), cc);
            let a = t.live();
            string::assign_move(
                MapStringBasicStringString::index_string(ret, {
                    *t_2.p() = string::with_s(c"torque-border.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                }),
                a,
            );
        }
        core::mem::forget(_files);
    }
}
