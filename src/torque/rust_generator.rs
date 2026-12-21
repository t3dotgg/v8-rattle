// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/rust-generator.cc, src/torque/rust-generator.h

use crate::copies::lib::istream::{getline_with_dlm, istream};
use crate::lib::algorithm::{count_if_ptr___wrap_iter, none_of_2, replace, reverse_ptr___wrap_iter};
use crate::lib::ctype::{isalnum, isdigit};
use crate::lib::hash_table::{HashNodeStringBasicStringString, __hash_const_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iomanip::{print___iom_t5, setprecision};
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::map::{
    MapExternMacro, MapIteratorExternMacro, MapIteratorStringConst, MapStringBasicStringExternMacro,
    MapStringBasicStringString, ne,
};
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseStringStack, OptionalStringBasicString, optional, optional_2, optional_3,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::{SetCppInclude, SetStringString};
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    BasicStringShortI8, CharTraitsI8, add, add_str, add_str_copy, add_string, add_string_copy, add_string_string,
    add_string_string_copy, eq_str, string,
};
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::unordered_map::{UnorderedMapStringBasicStringString, __hash_map_const_iterator, eq_hash_const_iterator};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{PairStringBasicStringExternMacro, pair};
use crate::lib::vector::{
    LabelDeclarationVector, NameVector, TypeVector, VectorDeclarable, VectorStringPairString, VectorStringVector,
    vector,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::iterator::{iterator_range, reversed_vector};
use crate::src::base::logging::check;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::algorithm::stable_sort;
use crate::src::torque::copies::lib::string_view::eq;
use crate::src::torque::declarable::{Builtin, BuiltinKind, ExternMacro, Macro, NamespaceConstant, TorqueMacro};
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
    BitField, ClassType, Field, Signature, StructType, Type, VisitResult, is_pointer_size_integral_type, lower_type,
    lowered_slot_count,
};
use crate::src::torque::utils::{
    BottomOffset, IncludeGuardScope, NamespaceScope, Stack, camelify_string, print_comma_separated_list_string,
    print_comma_separated_list_with_transform, report_error_i8_3, report_error_with_2_args, report_error_with_arg,
    string_literal_quote,
};
use crate::third_party::libc__::src::src::string::{to_string, to_string_usize};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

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
    pub linkage: optional_2<BuiltinKind>,
    pub indent: string,
    /// What a block declares: its nodes, and variables and lazy nodes.
    pub nodes: vector<string, allocator<string>>,
    pub declarations: stringstream,
}

rt::derives!(RustGenerator, base: TorqueCodeGenerator);

impl RustGenerator {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(RUST_GENERATOR_VTABLE));
        self.declarations.destroy();
        self.nodes.destroy_4();
        self.indent.destroy();
        TorqueCodeGenerator::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, cfg: Ptr<ControlFlowGraph>, out: Ptr<ostream>, linkage: optional_2<BuiltinKind>) {
        TorqueCodeGenerator::construct(self, cfg, out);

        self.m().vptr = Ptr::new(rt::table!(RUST_GENERATOR_VTABLE));
        self.m().linkage = linkage;
        self.m().indent = string::with_value(c"    ".p(), rt::zeroed!(allocator<i8>));

        self.m().nodes = vector::<string, allocator<string>>::new();

        self.declarations.construct();
    }

    #[inline]
    pub unsafe fn line(&self) -> Ptr<ostream> { print_string(self.out(), self.indent.p()) }
}

pub static RUST_GENERATOR_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque13RustGeneratorE",
        TORQUE_CODE_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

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
    unsafe fn destroy(this: *mut RustGenerator) { RustGenerator::destroy(&*this) }
}

pub static RUST_GENERATOR_VTABLE: rt::Const<(rt::VTable<RustGeneratorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RUST_GENERATOR_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: RustGeneratorVtable {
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
    pub unsafe fn construct(&self) {
        self.constants.construct();
        self.functions.construct();
        self.extern_macro_names.construct();
        self.used.construct();
        self.files.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.files.destroy_2();
        self.used.destroy_4();
        self.extern_macro_names.destroy_2();
        self.functions.destroy_2();
        self.constants.destroy_2();
    }
}

impl rt::Destroy for RustBorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustBorder) { RustBorder::destroy(&*this) }
}

pub static INDENT: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"    ".as_ptr()));

pub unsafe fn join(ret: Ptr<string>, items: Ptr<vector<string, allocator<string>>>) {
    rt::local!(s, stringstream);
    s.construct();
    let _s = rt::guard(s);
    print_comma_separated_list_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), items);
    s.str(ret);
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

pub unsafe fn kind_of(type_: Ptr<Type>) -> ConstexprKind {
    rt::local!(name, string);
    rt::ok!(type_.dyn_get_constexpr_generated_type_name(name));
    let _name = rt::guard(name);
    if eq_str(name, c"bool".p()) {
        return ConstexprKind::Bool;
    }
    if eq_str(name, c"IntegerLiteral".p()) {
        return ConstexprKind::Literal;
    }
    if eq_str(name, c"double".p()) || eq_str(name, c"float".p()) {
        return ConstexprKind::Float;
    }
    if eq_str(name, c"const char*".p()) {
        return ConstexprKind::String;
    }
    ConstexprKind::Integer
}

pub unsafe fn match_lazy(type_: Ptr<Type>) -> optional_2<Ptr<Type>> {
    Type::match_unary_generic(type_, rt::ok!(TypeOracle::get_lazy_generic()))
}

/// The parts of `A, B<C, D>`.
pub unsafe fn split_types(ret: Ptr<vector<string, allocator<string>>>, list: Ptr<string>) {
    *ret.m() = vector::with_n_3(1);
    let _parts = rt::guard(ret);
    let mut depth: i32 = 0;
    for c in rt::values(list.begin().__i, list.end().__i) {
        if c as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b',' && depth == 0 {
            ret.emplace_back_i8();
        } else if c as u8 != b' ' || !ret.back_mut().empty() {
            ret.back_mut().add_assign_i8(c);
        }
    }
    core::mem::forget(_parts);
}

/// C++'s PhiMachineRepresentationOf<T>, without the `k`.
pub unsafe fn representation_of(ret: Ptr<string>, type_: Ptr<string>) {
    if type_.starts_with_str(c"Weak<".p()) {
        *ret.m() = string::with_value(c"Tagged".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if type_.starts_with_str(c"Union<".p()) {
        {
            rt::local!(range, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                split_types(range, {
                    type_.substr(t.p(), 6, type_.size().wrapping_sub(7));
                    t.live()
                });
            }
            let _range = rt::guard(range);
            for part in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                if {
                    rt::temp!(t, string);
                    !eq_str(
                        {
                            representation_of(t.p(), part);
                            t.live()
                        },
                        c"TaggedPointer".p(),
                    )
                } {
                    *ret.m() = string::with_value(c"Tagged".p(), rt::zeroed!(allocator<i8>));
                    return;
                }
            }
        }
        *ret.m() = string::with_value(c"TaggedPointer".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    for at_2 in rt::each_in(REPRESENTATION_OF_REPRESENTATIONS.p()) {
        let parts = at_2;
        let name = parts.first.p();
        let representation = parts.second.p();
        if eq(*name, type_.to_basic_string_view()) {
            *ret.m() = string::with_value(*representation, rt::zeroed!(allocator<i8>));
            return;
        }
    }
    // All others are heap objects.
    *ret.m() = string::with_value(c"TaggedPointer".p(), rt::zeroed!(allocator<i8>));
}

pub static REPRESENTATION_OF_REPRESENTATIONS: rt::Const<[pair<string_view, Ptr<i8>>; 31]> = rt::Const::new([
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"BInt"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"BoolT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"BuiltinPtr"), second: Ptr::new(c"TaggedSigned".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"CppHeapPointerT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"ExternalPointerT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Float16RawBitsT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Float32T"), second: Ptr::new(c"Float32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Float64T"), second: Ptr::new(c"Float64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"I8x16T"), second: Ptr::new(c"Simd128".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Int16T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Int32T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Int64T"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Int8T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"IntPtrT"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"JSAny"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"JSDispatchHandleT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"JSPrimitive"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"MaybeObject"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Number"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Numeric"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Object"), second: Ptr::new(c"Tagged".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"RawPtrT"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Simd128T"), second: Ptr::new(c"Simd128".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Smi"), second: Ptr::new(c"TaggedSigned".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"TaggedIndex"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"TrustedPointerT"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Uint16T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Uint32T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Uint64T"), second: Ptr::new(c"Word64".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"Uint8T"), second: Ptr::new(c"Word32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"UintPtrT"), second: Ptr::new(c"Word64".as_ptr()) },
]);

pub unsafe fn representation_of_type(ret: Ptr<string>, type_: Ptr<Type>) {
    {
        rt::temp!(t, string);
        representation_of(ret, {
            rt::ok!(type_.get_generated_t_node_type_name(t.p()));
            t.live()
        });
    }
}

pub unsafe fn phi(ret: Ptr<string>, representation: Ptr<string>, node: Ptr<string>) {
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_string(
            ret,
            {
                add_string_string_copy(
                    t_3.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"phi(Rep::".p(), representation);
                                t.live()
                            },
                            c", &raw mut ".p(),
                        );
                        t_2.live()
                    },
                    node,
                );
                t_3.live()
            },
            c")".p(),
        );
    }
}

/// A name from the text of a C++ expression or type.
pub unsafe fn name_for(ret: Ptr<string>, cpp: Ptr<string>) {
    *ret.m() = string::new();
    let _name = rt::guard(ret);
    for c in rt::values(cpp.begin().__i, cpp.end().__i) {
        if isalnum(c as u8 as i32) != 0 || c as u8 == b'_' {
            ret.add_assign_i8(c);
        } else if c as u8 == b'-' {
            ret.add_assign_2(c"minus_".p());
        } else if !ret.empty() && *ret.back_mut() as u8 != b'_' {
            ret.add_assign_i8(b'_' as i8);
        }
    }
    while !ret.empty() && *ret.back_mut() as u8 == b'_' {
        ret.pop_back();
    }
    core::mem::forget(_name);
}

/// The nodes of a parameter `name`, which has a name for each field if it is a
/// struct.
pub unsafe fn field_names(ret: Ptr<vector<string, allocator<string>>>, type_: Ptr<Type>, name: Ptr<string>) {
    let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
    if !struct_type.to_bool() {
        *ret.m() = {
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(&rt::scoped([string::new_copy(name)]).0),
            )
        };
        return;
    }
    *ret.m() = vector::new();
    let _names = rt::guard(ret);
    let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
    for field in rt::each(range.begin().__i, range.end().__i) {
        {
            rt::local!(range_2, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::ok!(field_names(range_2, field.name_and_type.type_, {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), name, c"_".p());
                            t.live()
                        },
                        field.name_and_type.name.p(),
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for it in rt::each(range_2.begin_mut().__i, range_2.end_mut().__i) {
                ret.push_back_move_3(it);
            }
        }
    }
    core::mem::forget(_names);
}

pub unsafe fn parameters_of(
    ret: Ptr<VectorStringPairString>,
    signature: Ptr<Signature>,
    parameter_names: Ptr<NameVector>,
) {
    *ret.m() = {
        VectorStringPairString::from_initializer_list_initializer_list_2(initializer_list::<pair<string, string>>::of(
            &rt::scoped([pair::<string, string>::with_u1_i8_i8::<7, 24>(
                Ptr::new(rt::literal(b"state_\0")),
                Ptr::new(rt::literal(b"*mut CodeAssemblerState\0")),
            )])
            .0,
        ))
    };
    let _parameters = rt::guard(ret);
    let mut i: usize = 0;
    while i < signature.types().size() {
        {
            let type_ = *signature.types().index(i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(name.p(), c"p_".p(), {
                    if i < parameter_names.size() {
                        *t.p().m() = string::new_copy((*parameter_names.index(i)).value.p());
                    } else {
                        to_string_usize(t.p().raw(), i);
                    }
                    t.live()
                });
            }
            let _name = rt::guard(name.p());
            {
                rt::local!(range, vector<string, allocator<string>>);
                rt::ok!(field_names(range, type_, name.p()));
                let _range = rt::guard(range);
                for it in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, pair<string, string>);
                        ret.push_back_move_3({
                            *t_2.p().m() = pair::with_u1_6(it, {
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
    for label in rt::each(signature.labels.begin().__i, signature.labels.end().__i) {
        let mut name = rt::room!(string);
        add_str_copy(name.p(), c"label_".p(), label.name.value.p());
        let _name = rt::guard(name.p());
        ret.push_back_move_3(Ptr::to(
            &mut rt::scoped(pair::<string, string>::with_u1_string_basic_string_i8(
                name.p(),
                Ptr::new(rt::literal(b"*mut CodeAssemblerLabel\0")),
            ))
            .0,
        ));
        let mut i: usize = 0;
        while i < label.types.size() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, pair<string, string>);
                ret.push_back_move_3({
                    *t_4.p().m() = pair::<string, string>::with_u1_string_basic_string_i8_basic_string(
                        {
                            add_string_string(
                                t_3.p(),
                                {
                                    add_string_copy(t.p(), name.p(), c"_parameter_".p());
                                    t.live()
                                },
                                {
                                    to_string_usize(t_2.p().raw(), i);
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        },
                        Ptr::new(rt::literal(b"*mut CodeAssemblerVariable\0")),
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
    out: Ptr<ostream>,
    name: Ptr<string>,
    parameters: Ptr<VectorStringPairString>,
    return_type: Ptr<Type>,
) {
    print_str(print_string(print_str(out, c"pub unsafe fn ".p()), name), c"(".p());
    print_comma_separated_list_with_transform(out, parameters, Ptr::to(&mut WriteFunctionHeadClosure { _empty: 0 }));
    print_str(out, c")".p());
    if !return_type.is_void_or_never() {
        let count: usize = rt::ok!(lowered_slot_count(return_type));
        if return_type.dyn_is_constexpr() || count == 1 {
            {
                rt::temp!(t, string);
                print_string(print_str(out, c" -> ".p()), {
                    rt::ok!(RustBorder::type_name(t.p(), return_type));
                    t.live()
                });
            }
        } else if count > 1 {
            print_str(print_str(out, c" -> [Node; ".p()).shl_usize(count), c"]".p());
        }
    }
    print_str(out, c" {\n".p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteFunctionHeadClosure {
    pub _empty: u8,
}

impl WriteFunctionHeadClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, it: Ptr<pair<string, string>>) {
        {
            rt::temp!(t, string);
            add_string_string_copy(
                ret,
                {
                    add_string_copy(t.p(), it.first.p(), c": ".p());
                    t.live()
                },
                it.second.p(),
            );
        }
    }
}

/// The value that a function returns.
pub unsafe fn write_result(out: Ptr<ostream>, result: Ptr<VisitResult>, values: Ptr<Stack<string>>) {
    if !result.is_on_stack() {
        print_str(print_string(print_str(out, *INDENT.p()), result.constexpr_value()), c"\n".p());
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, nodes = vector::<string, allocator<string>>::new());
    let i: BottomOffset = result.stack_range().begin();
    while i.lt(result.stack_range().end()) {
        nodes.push_back_copy_5(values.peek(i));
        i.inc();
    }
    if nodes.size() == 1 {
        print_str(print_string(print_str(out, *INDENT.p()), nodes.index_mut(0)), c"\n".p());
    } else if !nodes.empty() {
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(print_str(out, *INDENT.p()), c"[".p()), {
                    join(t.p(), nodes.p());
                    t.live()
                }),
                c"]\n".p(),
            );
        }
    }
}

/// A name for a constant that C++ knows by the expression `cpp`. It must not be
/// a name that this expression, or another one, uses itself.
pub unsafe fn name_of_constant(ret: Ptr<string>, cpp: Ptr<string>) {
    rt::scoped!(string, cast = string::with_value(c"static_cast<".p(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, text = string::new_copy(cpp));
    if text.starts_with(cast.to_basic_string_view()) {
        {
            rt::temp!(t, string);
            text.assign_move({
                text.substr(t.p(), cast.size(), usize::MAX);
                t.live()
            });
        }
    }
    rt::local!(name, string);
    name_for(name, text.p());
    let _name = rt::guard(name);
    if crate::lib::string::eq(name, cpp) {
        add_string_copy(ret, name, c"_".p());
        return;
    }
    if isdigit(*name.index(0) as u8 as i32) != 0 {
        add_str_copy(ret, c"constant_".p(), name);
    } else {
        *ret.m() = string::new_copy(name);
    }
}

impl RustGenerator {
    // ---------------------------------------------------------------------------
    // Functions.

    /// One function each.
    pub unsafe fn emit_constant(
        out: Ptr<ostream>,
        constant: Ptr<NamespaceConstant>,
        cfg: Ptr<ControlFlowGraph>,
        result: Ptr<VisitResult>,
    ) {
        {
            rt::temp!(t, Signature);
            rt::temp!(t_2, NameVector);
            rt::temp!(t_3, VectorStringPairString);
            rt::ok!(write_function_head(
                out,
                constant.external_name(),
                {
                    rt::ok!(parameters_of(
                        t_3.p(),
                        {
                            *t.p().m() = rt::zeroed!(Signature);
                            t.p().construct();
                            t.live()
                        },
                        {
                            *t_2.p().m() = NameVector::new();
                            t_2.live()
                        }
                    ));
                    t_3.live()
                },
                constant.type_()
            ));
        }
        print_str(print_str(out, *INDENT.p()), c"let ca_ = Assembler::of_constant(state_);\n".p());
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<string>);
            rt::temp!(t_3, optional<Stack<string>, OptionalMoveBaseStringStack>);
            write_result(
                out,
                result,
                (*{
                    rt::ok!(
                        ({
                            t.p().construct(cfg, out, optional_2::from_nullopt_t(NULLOPT));
                            t.live()
                        })
                        .emit_graph(t_3.p(), {
                            *t_2.p().m() = Stack::new();
                            t_2.live()
                        })
                    );
                    t_3.live()
                })
                .deref_move(),
            );
        }
        print_str(out, c"}\n\n".p());
    }

    /// `cpp_parameters`: where C++ has a struct `p_x` with a field `y`, Rust has a
    /// node `p_x_y`.
    pub unsafe fn emit_macro(
        out: Ptr<ostream>,
        macro_: Ptr<Macro>,
        cfg: Ptr<ControlFlowGraph>,
        cpp_parameters: Ptr<Stack<string>>,
        result: Ptr<VisitResult>,
    ) {
        rt::local!(parameters, VectorStringPairString);
        rt::ok!(parameters_of(parameters, macro_.signature(), macro_.parameter_names()));
        let _parameters = rt::guard(parameters);
        let return_type = macro_.signature().return_type;
        rt::ok!(write_function_head(out, macro_.external_name(), parameters, return_type));
        print_str(print_str(out, *INDENT.p()), c"let ca_ = Assembler::of_macro(state_);\n".p());
        rt::scoped!(Stack<string>, nodes = Stack::<string>::new());
        for at_1 in rt::each(cpp_parameters.begin(), cpp_parameters.end()) {
            rt::scoped!(string, name = string::new_copy(at_1));
            replace(name.begin_mut(), name.end_mut(), Ptr::to(&mut (b'.' as i8)), Ptr::to(&mut (b'_' as i8)));
            nodes.push(Ptr::to(&mut rt::scoped(string::new_move(name.p())).0));
        }
        rt::local!(values, optional<Stack<string>, OptionalMoveBaseStringStack>);
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<string>);
            rt::ok!(
                ({
                    t.p().construct(cfg, out, optional_2::from_nullopt_t(NULLOPT));
                    t.live()
                })
                .emit_graph(values, {
                    *t_2.p().m() = Stack::new_move(nodes.p());
                    t_2.live()
                })
            );
        }
        let _values = rt::guard(values);
        if !result.is_null() {
            write_result(out, result, (*values).deref());
        }
        print_str(out, c"}\n\n".p());
        let torque_macro: Ptr<TorqueMacro> = TorqueMacro::dynamic_cast(macro_.cast());
        if result.is_null()
            || torque_macro.is_null()
            || !torque_macro.is_exported_to_csa()
            || return_type.dyn_is_constexpr()
            || rt::ok!(lowered_slot_count(return_type)) == 1
        {
            return;
        }
        // C++ can call this one. It can't return an array.
        parameters.push_back_move_3(Ptr::to(
            &mut rt::scoped(pair::<string, string>::with_u1_i8_i8::<3, 10>(
                Ptr::new(rt::literal(b"to\0")),
                Ptr::new(rt::literal(b"*mut Node\0")),
            ))
            .0,
        ));
        {
            rt::temp!(t, string);
            rt::ok!(write_function_head(
                out,
                {
                    add_string_copy(t.p(), macro_.external_name(), c"_to".p());
                    t.live()
                },
                parameters,
                rt::ok!(TypeOracle::get_void_type())
            ));
        }
        rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::new());
        for it in rt::each(parameters.begin_mut().__i, parameters.end_mut().__i) {
            arguments.push_back_copy_5(it.first.p());
        }
        arguments.pop_back_2();
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(print_str(out, *INDENT.p()), c"set_nodes(to, ".p()),
                            macro_.external_name(),
                        ),
                        c"(".p(),
                    ),
                    {
                        join(t.p(), arguments.p());
                        t.live()
                    },
                ),
                c"));\n}\n\n".p(),
            );
        }
    }

    pub unsafe fn emit_builtin(out: Ptr<ostream>, builtin: Ptr<Builtin>, cfg: Ptr<ControlFlowGraph>) {
        let name: Ptr<string> = builtin.external_name();
        let signature: Ptr<Signature> = builtin.signature();
        let position: SourcePosition =
            if builtin.identifier_position().is_valid() { builtin.identifier_position() } else { builtin.position() };
        // The list of all builtins finds it there by its name.
        print_str(out, c"impl Generate { ".p());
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
                            *t.p().m() = rt::zeroed!(Signature);
                            t.p().construct();
                            t.live()
                        },
                        {
                            *t_2.p().m() = NameVector::new();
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
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(out, *INDENT.p()),
                                            c"let ca_ = Assembler::of_builtin(state_, ".p(),
                                        ),
                                        {
                                            RustBorder::builtin_id(t.p(), builtin.external_name());
                                            t.live()
                                        },
                                    ),
                                    c", ".p(),
                                ),
                                {
                                    RustBorder::string_literal(t_3.p(), {
                                        string_literal_quote(t_2.p(), name);
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                            ),
                            c", ".p(),
                        ),
                        {
                            RustBorder::string_literal(t_5.p(), {
                                string_literal_quote(t_4.p(), SourceFileMap::path_from_v8_root(position.source));
                                t_4.live()
                            });
                            t_5.live()
                        },
                    ),
                    c", ".p(),
                )
                .shl_i32(position.start.line.wrapping_add(1)),
                c");\n".p(),
            );
        }
        rt::scoped!(Stack<string>, parameters = Stack::<string>::new());
        if builtin.is_var_args_java_script() {
            print_str(print_str(out, *INDENT.p()), c"let arguments = ca_.arguments();\n".p());
            {
                let mut t = rt::room!([Ptr<i8>; 4]);
                let range: initializer_list<Ptr<i8>> = initializer_list::<Ptr<i8>>::of(
                    ({
                        *t.p().cast::<Ptr<i8>>().m() = c"frame".p();
                        *t.p().cast::<Ptr<i8>>().add(1).m() = c"base".p();
                        *t.p().cast::<Ptr<i8>>().add(2).m() = c"length".p();
                        *t.p().cast::<Ptr<i8>>().add(3).m() = c"actual_count".p();
                        t.p()
                    })
                    .raw(),
                );
                for field in rt::values(range.begin(), range.end()) {
                    {
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        parameters.push({
                            add_string(
                                t_3.p(),
                                {
                                    *t_2.p().m() = string::with_value(c"arguments.".p(), rt::zeroed!(allocator<i8>));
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
        let mut next = if builtin.is_stub() { 0i32 } else { 1i32 } as usize;
        let mut i: usize = 0;
        while i < signature.parameter_names.size() {
            {
                let parameter = (*signature.parameter_names.index(i)).value.p();
                let is_implicit = i < signature.implicit_count;
                rt::scoped!(string, value = string::new());
                if builtin.has_custom_interface_descriptor() {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        rt::temp!(t_5, string);
                        rt::temp!(t_6, string);
                        rt::temp!(t_7, string);
                        value.assign_move({
                            add_string(
                                t_7.p(),
                                {
                                    add_str(t_6.p(), c"ca_.parameter(".p(), {
                                        rt::ok!(RustBorder::enumerator(t_5.p(), {
                                            add_string_string(
                                                t_4.p(),
                                                {
                                                    add_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(t.p(), c"Builtin_".p(), name);
                                                            t.live()
                                                        },
                                                        c"_InterfaceDescriptor::k".p(),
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
                                c")".p(),
                            );
                            t_7.live()
                        });
                    }
                } else if builtin.is_stub() {
                    let index: usize = if eq_str(parameter, c"context".p()) {
                        signature.parameter_names.size().wrapping_sub(1)
                    } else {
                        let v = next;
                        next = v.wrapping_add(1);
                        v
                    };
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        value.assign_move({
                            add_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"ca_.parameter(".p(), {
                                        to_string_usize(t.p().raw(), index);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c")".p(),
                            );
                            t_3.live()
                        });
                    }
                } else if is_implicit && eq_str(parameter, c"context".p()) {
                    value.assign_str_2(c"ca_.js_context()".p());
                } else if is_implicit && eq_str(parameter, c"newTarget".p()) {
                    value.assign_str_2(c"ca_.js_new_target()".p());
                } else if is_implicit && eq_str(parameter, c"target".p()) {
                    value.assign_str_2(c"ca_.js_target()".p());
                } else if is_implicit {
                    rt::dcheck!(eq_str(parameter, c"receiver".p()));
                    value.assign_str_2(if builtin.is_var_args_java_script() {
                        c"arguments.receiver()".p()
                    } else {
                        c"ca_.js_receiver()".p()
                    });
                } else {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        value.assign_move({
                            add_string(
                                t_3.p(),
                                {
                                    add_str(t_2.p(), c"ca_.parameter(".p(), {
                                        to_string_usize(t.p().raw(), next);
                                        t.live()
                                    });
                                    t_2.live()
                                },
                                c")".p(),
                            );
                            t_3.live()
                        });
                    }
                    next = next.wrapping_add(1);
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    parameters.push({
                        add_str(t_2.p(), c"parameter".p(), {
                            to_string_usize(t.p().raw(), i);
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
                                    print_string(print_str(print_str(out, *INDENT.p()), c"let ".p()), parameters.top()),
                                    c" = ".p(),
                                ),
                                value.p(),
                            ),
                            c"; // ".p(),
                        ),
                        parameter,
                    ),
                    c"\n".p(),
                );
            }
            i += 1;
        }
        if {
            rt::temp!(t, OptionalStringBasicString);
            ({
                builtin.use_counter_name(t.p());
                t.live()
            })
            .to_bool()
        } {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, OptionalStringBasicString);
                rt::temp!(t_4, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(print_str(print_str(out, *INDENT.p()), c"ca_.call_runtime(".p()), {
                                rt::ok!(RustBorder::enumerator(t_2.p(), {
                                    *t.p().m() = string::with_value(
                                        c"Runtime::kIncrementUseCounter".p(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                }));
                                t_2.live()
                            }),
                            c", &[parameter0, ca_.smi_constant(".p(),
                        ),
                        {
                            rt::ok!(RustBorder::enumerator(
                                t_4.p(),
                                (*{
                                    builtin.use_counter_name(t_3.p());
                                    t_3.live()
                                })
                                .deref_move()
                            ));
                            t_4.live()
                        },
                    ),
                    c")]);\n".p(),
                );
            }
        }
        {
            rt::temp!(t, Self);
            rt::temp!(t_2, Stack<string>);
            rt::temp!(t_3, optional<Stack<string>, OptionalMoveBaseStringStack>);
            rt::ok!(
                ({
                    t.p().construct(cfg, out, optional_2::<BuiltinKind>::from_value(builtin.kind()));
                    t.live()
                })
                .emit_graph(t_3.p(), {
                    *t_2.p().m() = Stack::new_move(parameters.p());
                    t_2.live()
                })
            );
            t_3.live();
        }
        print_str(out, c"} }\n\n".p());
    }

    pub unsafe fn macro_name(ret: Ptr<string>, macro_: Ptr<Macro>) {
        let extern_macro: Ptr<ExternMacro> = ExternMacro::dynamic_cast(macro_.cast());
        if !extern_macro.is_null() {
            {
                rt::temp!(t, string);
                add_str(ret, c"border::".p(), {
                    rt::ok!(RustBorder::extern_macro_name(t.p(), extern_macro));
                    t.live()
                });
            }
            return;
        }
        *ret.m() = string::new_copy(macro_.external_name());
    }

    // ---------------------------------------------------------------------------
    // The graph of a function.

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
        // How many phis each block has, and D, if it is deferred.
        rt::scoped!(vector<string, allocator<string>>, names = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, kinds = vector::<string, allocator<string>>::new());
        let range: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        let begin: __wrap_iter<Ptr<Ptr<Block>>> = range.begin();
        let end: __wrap_iter<Ptr<Ptr<Block>>> = range.end();
        while !eq_wrap_iter(begin, end) {
            'next: {
                let block = *begin.deref();
                if block.is_dead() {
                    break 'next;
                }
                let mut phis: usize = 0;
                let i = BottomOffset { offset: 0 };
                while i.lt(block.input_types().above_top()) {
                    if block.input_definitions().peek(i).is_phi_from_block(block) {
                        phis = phis.wrapping_add(1);
                    }
                    i.inc();
                }
                {
                    rt::temp!(t, string);
                    names.push_back_move_3({
                        self.block_name(t.p(), block);
                        t.live()
                    });
                }
                rt::local!(count, string);
                to_string_usize(count.raw(), phis);
                let _count = rt::guard(count);
                {
                    rt::temp!(t, string);
                    kinds.push_back_copy_5({
                        if !block.is_deferred() {
                            *t.p().m() = string::new_copy(count);
                        } else if phis == 0 {
                            *t.p().m() = string::with_value(c"D".p(), rt::zeroed!(allocator<i8>));
                        } else {
                            add_str_copy(t.p(), c"D | ".p(), count);
                        }
                        t.live()
                    });
                }
            }
            begin.inc();
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.line(), c"let [".p()), {
                            join(t.p(), names.p());
                            t.live()
                        }),
                        c"] = ca_.blocks([".p(),
                    ),
                    {
                        join(t_2.p(), kinds.p());
                        t_2.live()
                    },
                ),
                c"]);\n".p(),
            );
        }
        self.emit_instruction_goto_instruction(
            Ptr::to(&mut rt::scoped(GotoInstruction::new(self.cfg.start())).0),
            parameters,
        );
        let range_2: Ptr<vector<Ptr<Block>, allocator<Ptr<Block>>>> = self.cfg.blocks();
        let begin_2: __wrap_iter<Ptr<Ptr<Block>>> = range_2.begin();
        let end_2: __wrap_iter<Ptr<Ptr<Block>>> = range_2.end();
        while !eq_wrap_iter(begin_2, end_2) {
            'next: {
                let block = *begin_2.deref();
                if self.cfg.end().to_bool() && *(*Ptr::to(&mut self.cfg.end())).deref_move() == block {
                    break 'next;
                }
                if block.is_dead() {
                    break 'next;
                }
                rt::ok!(self.emit_block_with_declarations(block, Ptr::null()));
            }
            begin_2.inc();
        }
        if self.cfg.end().to_bool() {
            *ret.m() = optional::new();
            let _values = rt::guard(ret);
            rt::ok!(self.emit_block_with_declarations(*(*Ptr::to(&mut self.cfg.end())).deref_move(), ret));
            core::mem::forget(_values);
            return;
        }
        *ret.m() = optional::from_nullopt_t(NULLOPT);
    }

    /// The declarations of a block come before it, since later blocks use its nodes.
    /// `values`: this is the last block, which is always used, and these are its
    /// values.
    pub unsafe fn emit_block_with_declarations(
        &self,
        block: Ptr<Block>,
        values: Ptr<optional<Stack<string>, OptionalMoveBaseStringStack>>,
    ) {
        print_str(self.out(), c"\n".p());
        rt::local!(code, stringstream);
        code.construct();
        let _code = rt::guard(code);
        let old_out = self.out;
        self.m().out = code.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast();
        if !values.is_null() {
            {
                rt::temp!(t, Stack<string>);
                values.assign_value_string_stack({
                    rt::ok!(self.emit_block(t.p(), block, /* is_last= */ true));
                    t.live()
                });
            }
        } else {
            {
                rt::temp!(t, Stack<string>);
                rt::ok!(self.emit_block(t.p(), block, /* is_last= */ false));
                t.live();
            }
            self.indent.assign_str_2(*INDENT.p());
            print_str(self.line(), c"}\n".p());
        }
        self.m().out = old_out;
        if self.nodes.size() == 1 {
            print_str(
                print_string(print_str(self.line(), c"let mut ".p()), self.nodes.index_mut(0)),
                c" = NONE;\n".p(),
            );
        } else if !self.nodes.empty() {
            print_str(self.line(), c"let [".p());
            print_comma_separated_list_with_transform(
                self.out(),
                self.nodes.p(),
                Ptr::to(&mut EmitBlockWithDeclarationsClosure { _empty: 0 }),
            );
            print_str(print_str(self.out(), c"] = [NONE; ".p()).shl_usize(self.nodes.size()), c"];\n".p());
        }
        self.nodes.clear_3();
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_string(
                print_string(self.out(), {
                    self.declarations.str(t.p());
                    t.live()
                }),
                {
                    code.str(t_2.p());
                    t_2.live()
                },
            );
        }
        self.declarations.str_with_string(Ptr::to(
            &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmitBlockWithDeclarationsClosure {
    pub _empty: u8,
}

impl EmitBlockWithDeclarationsClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, it: Ptr<string>) { add_str_copy(ret, c"mut ".p(), it); }
}

impl RustGenerator {
    pub unsafe fn emit_block(&self, ret: Ptr<Stack<string>>, block: Ptr<Block>, is_last: bool) {
        *ret.m() = Stack::new();
        let _stack = rt::guard(ret);
        rt::scoped!(vector<string, allocator<string>>, phis = vector::<string, allocator<string>>::new());
        let i = BottomOffset { offset: 0 };
        while i.lt(block.input_types().above_top()) {
            let definition: Ptr<DefinitionLocation> = block.input_definitions().peek(i);
            if definition.is_phi_from_block(block) {
                {
                    rt::temp!(t, string);
                    ret.push({
                        self.define_node(t.p(), definition);
                        t.live()
                    });
                }
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    phis.push_back_move_3({
                        phi(
                            t_2.p(),
                            {
                                rt::ok!(representation_of_type(t.p(), *block.input_types().peek(i)));
                                t.live()
                            },
                            ret.top(),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t, string);
                    ret.push({
                        self.definition_to_variable(t.p(), definition);
                        t.live()
                    });
                }
            }
            i.inc();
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
                                        self.line(),
                                        if is_last { Ptr::new(rt::EMPTY.as_ptr()) } else { c"if ".p() },
                                    ),
                                    c"ca_.bind(".p(),
                                ),
                                {
                                    self.block_name(t.p(), block);
                                    t.live()
                                },
                            ),
                            c", &[".p(),
                        ),
                        {
                            join(t_2.p(), phis.p());
                            t_2.live()
                        },
                    ),
                    c"])".p(),
                ),
                if is_last { c";\n".p() } else { c" {\n".p() },
            );
        }
        if !is_last {
            self.indent.add_assign_2(*INDENT.p());
        }
        let range: Ptr<vector<Instruction, allocator<Instruction>>> = block.instructions();
        for instruction in rt::each(range.begin().__i, range.end().__i) {
            rt::ok!(TorqueCodeGenerator::emit_instruction_instruction(self, instruction, ret));
        }
        core::mem::forget(_stack);
    }

    pub unsafe fn emit_source_position(&self, pos: SourcePosition, always_emit: bool) {
        if always_emit || !self.previous_position.compare_start_ignore_column(pos.p()) {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_str(
                        print_string(print_str(self.line(), c"ca_.set_source_position(".p()), {
                            RustBorder::string_literal(t_3.p(), {
                                string_literal_quote(t_2.p(), {
                                    SourceFileMap::absolute_path(t.p(), pos.source);
                                    t.live()
                                });
                                t_2.live()
                            });
                            t_3.live()
                        }),
                        c", ".p(),
                    )
                    .shl_i32(pos.start.line.wrapping_add(1)),
                    c");\n".p(),
                );
            }
            self.m().previous_position = pos;
        }
    }

    pub unsafe fn define_node(&self, ret: Ptr<string>, location: Ptr<DefinitionLocation>) {
        {
            rt::temp!(t, string);
            self.nodes.push_back_move_3({
                self.definition_to_variable(t.p(), location);
                t.live()
            });
        }
        *ret.m() = string::new_copy(self.nodes.back_mut());
    }

    pub unsafe fn define_nodes_call_builtin_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<CallBuiltinInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn define_nodes_call_csa_macro_and_branch_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<CallCsaMacroAndBranchInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn define_nodes_call_csa_macro_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<CallCsaMacroInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn define_nodes_call_intrinsic_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<CallIntrinsicInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn define_nodes_call_runtime_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<CallRuntimeInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn define_nodes_namespace_constant_instruction(
        &self,
        ret: Ptr<vector<string, allocator<string>>>,
        instruction: Ptr<NamespaceConstantInstruction>,
        count: usize,
    ) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t = rt::room!(DefinitionLocation);
                rt::temp!(t_2, string);
                ret.push_back_move_3({
                    self.define_node(t_2.p(), {
                        t = instruction.get_value_definition(i);
                        t.p()
                    });
                    t_2.live()
                });
            }
        }
        core::mem::forget(_names);
    }

    pub unsafe fn assignment(ret: Ptr<string>, results: Ptr<vector<string, allocator<string>>>) {
        if results.empty() {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        if results.size() == 1 {
            add_string_copy(ret, results.index(0), c" = ".p());
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                ret,
                {
                    add_str(t_2.p(), c"[".p(), {
                        join(t.p(), results);
                        t.live()
                    });
                    t_2.live()
                },
                c"] = ".p(),
            );
        }
    }

    pub unsafe fn process_arguments(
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
                let mut nodes = rt::room!(vector<string, allocator<string>>);
                stack.pop_many(nodes.p(), rt::ok!(lowered_slot_count(type_)));
                let _nodes = rt::guard(nodes.p());
                ret.insert_copy_with_last_string(
                    __wrap_iter::from_ptr(ret.end_mut()),
                    nodes.rbegin_mut(),
                    nodes.rend_mut(),
                );
            }
            begin.inc();
        }
        reverse_ptr___wrap_iter::<string>(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_args);
    }

    pub unsafe fn macro_call(ret: Ptr<string>, macro_: Ptr<Macro>, arguments: Ptr<vector<string, allocator<string>>>) {
        let mut call = rt::room!(string);
        {
            rt::temp!(t, string);
            add_string(
                call.p(),
                {
                    rt::ok!(Self::macro_name(t.p(), macro_));
                    t.live()
                },
                c"(state_".p(),
            );
        }
        let _call = rt::guard(call.p());
        for argument in rt::each(arguments.begin().__i, arguments.end().__i) {
            {
                rt::temp!(t, string);
                call.add_assign({
                    add_str_copy(t.p(), c", ".p(), argument);
                    t.live()
                });
            }
        }
        add_string_copy(ret, call.p(), c")".p());
    }

    /// A call of a macro, as a statement.
    pub unsafe fn emit_macro_call(
        &self,
        macro_: Ptr<Macro>,
        arguments: Ptr<vector<string, allocator<string>>>,
        results: Ptr<vector<string, allocator<string>>>,
    ) {
        {
            rt::temp!(t, string);
            print_string(self.line(), {
                Self::assignment(t.p(), results);
                t.live()
            });
        }
        if results.size() > 1 && macro_.is_extern_macro() {
            // C++ can't return an array.
            arguments.push_back_move_3(Ptr::to(
                &mut rt::scoped(string::with_value(c"to".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(self.out(), c"nodes(|to| ".p()), {
                        rt::ok!(Self::macro_call(t.p(), macro_, arguments));
                        t.live()
                    }),
                    c");\n".p(),
                );
            }
        } else {
            {
                rt::temp!(t, string);
                print_str(
                    print_string(self.out(), {
                        rt::ok!(Self::macro_call(t.p(), macro_, arguments));
                        t.live()
                    }),
                    c";\n".p(),
                );
            }
        }
    }

    /// The values that a jump gives to the phis of a block.
    pub unsafe fn phi_inputs(
        ret: Ptr<vector<string, allocator<string>>>,
        destination: Ptr<Block>,
        stack: Ptr<Stack<string>>,
        more: Ptr<vector<string, allocator<string>>>,
    ) {
        let definitions: Ptr<Stack<DefinitionLocation>> = destination.input_definitions();
        // DCHECK_EQ(stack.Size() + more.size(), definitions.Size());
        *ret.m() = vector::new();
        let _inputs = rt::guard(ret);
        let i = BottomOffset { offset: 0 };
        while i.lt(definitions.above_top()) {
            'next: {
                if !definitions.peek(i).is_phi_from_block(destination) {
                    break 'next;
                }
                ret.push_back_copy_5(if i.lt(stack.above_top()) {
                    stack.peek(i)
                } else {
                    more.index(i.offset.wrapping_sub(stack.size()))
                });
            }
            i.inc();
        }
        core::mem::forget(_inputs);
    }

    pub unsafe fn emit_goto(
        &self,
        destination: Ptr<Block>,
        stack: Ptr<Stack<string>>,
        more: Ptr<vector<string, allocator<string>>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, vector<string, allocator<string>>);
            rt::temp!(t_2, string);
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(self.line(), c"ca_.goto(".p()), {
                            self.block_name(t.p(), destination);
                            t.live()
                        }),
                        c", &[".p(),
                    ),
                    {
                        join(t_2.p(), {
                            Self::phi_inputs(t_3.p(), destination, stack, more);
                            t_3.live()
                        });
                        t_2.live()
                    },
                ),
                c"]);\n".p(),
            );
        }
    }

    pub unsafe fn pre_callable_exception_preparation(&self, ret: Ptr<string>, catch_block: optional_2<Ptr<Block>>) {
        if !catch_block.to_bool() {
            *ret.m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
            return;
        }
        self.fresh_catch_name(ret);
        let _catch_name = rt::guard(ret);
        print_str(print_string(print_str(self.line(), c"let ".p()), ret), c"__label = ca_.handler();\n".p());
        print_str(self.line(), c"{\n".p());
        self.indent.add_assign_2(*INDENT.p());
        print_str(print_string(print_str(self.line(), c"let _handler = ca_.catch(".p()), ret), c"__label);\n".p());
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
        if !catch_block.to_bool() {
            return;
        }
        // DCHECK(exception_object_definition);
        self.indent.resize(self.indent.size().wrapping_sub(4));
        print_str(self.line(), c"}\n".p());
        print_str(print_string(print_str(self.line(), c"if is_handler_used(".p()), catch_name), c"__label) {\n".p());
        self.indent.add_assign_2(*INDENT.p());
        if !return_type.is_never() {
            print_str(print_string(print_str(self.line(), c"let ".p()), catch_name), c"_skip = ca_.label();\n".p());
            print_str(print_string(print_str(self.line(), c"ca_.goto_label(".p()), catch_name), c"_skip);\n".p());
        }
        rt::local!(exception, string);
        self.define_node(exception, (*exception_object_definition).deref_2());
        let _exception = rt::guard(exception);
        print_str(
            print_string(print_str(print_string(self.line(), exception), c" = ca_.bind_handler(".p()), catch_name),
            c"__label);\n".p(),
        );
        self.emit_goto(
            *catch_block.deref_mut(),
            stack,
            Ptr::to(
                &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                    initializer_list::<string>::of(&rt::scoped([string::new_copy(exception)]).0),
                ))
                .0,
            ),
        );
        if !return_type.is_never() {
            print_str(print_string(print_str(self.line(), c"ca_.bind_label(".p()), catch_name), c"_skip);\n".p());
        }
        self.indent.resize(self.indent.size().wrapping_sub(4));
        print_str(self.line(), c"}\n".p());
    }

    // ---------------------------------------------------------------------------
    // One function for each instruction.

    pub unsafe fn emit_instruction(&self, instruction: Ptr<PushUninitializedInstruction>, stack: Ptr<Stack<string>>) {
        stack.push(Ptr::to(&mut rt::scoped(string::with_value(c"NONE".p(), rt::zeroed!(allocator<i8>))).0));
        self.set_definition_variable(
            Ptr::to(&mut instruction.get_value_definition()),
            Ptr::to(&mut rt::scoped(string::with_value(c"NONE".p(), rt::zeroed!(allocator<i8>))).0),
        );
    }

    pub unsafe fn emit_instruction_push_builtin_pointer_instruction(
        &self,
        instruction: Ptr<PushBuiltinPointerInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut value = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string(
                value.p(),
                {
                    add_str(t_2.p(), c"ca_.smi_constant(".p(), {
                        RustBorder::builtin_id(t.p(), instruction.external_name.p());
                        t.live()
                    });
                    t_2.live()
                },
                c" as isize)".p(),
            );
        }
        let _value = rt::guard(value.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(value.p())).0));
        self.set_definition_variable(Ptr::to(&mut instruction.get_value_definition()), value.p());
    }

    pub unsafe fn emit_instruction_namespace_constant_instruction(
        &self,
        instruction: Ptr<NamespaceConstantInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_namespace_constant_instruction(
            results.p(),
            instruction,
            rt::ok!(lowered_slot_count(instruction.constant.type_())),
        );
        let _results = rt::guard(results.p());
        stack.push_many(results.p());
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_string(self.line(), {
                        Self::assignment(t.p(), results.p());
                        t.live()
                    }),
                    instruction.constant.external_name(),
                ),
                c"(state_);\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_call_intrinsic_instruction(
        &self,
        instruction: Ptr<CallIntrinsicInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let signature: Ptr<Signature> = instruction.intrinsic.signature();
        let parameter_types = signature.parameter_types.types.p();
        let return_type = signature.return_type;
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments(
            args,
            parameter_types,
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_call_intrinsic_instruction(
            results.p(),
            instruction,
            rt::ok!(lowered_slot_count(return_type)),
        );
        let _results = rt::guard(results.p());
        stack.push_many(results.p());
        {
            rt::temp!(t, string);
            print_string(self.line(), {
                Self::assignment(t.p(), results.p());
                t.live()
            });
        }
        // CSAGenerator has checked the types.
        let name: Ptr<string> = instruction.intrinsic.external_name();
        if eq_str(name, c"%RawDownCast".p()) {
            {
                rt::temp!(t, string);
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                print_str(
                    print_string(self.out(), {
                        if args.size() == 1 {
                            *t_2.p().m() = string::new_copy(args.index(0));
                        } else {
                            add_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"[".p(), {
                                        join(t.p(), args);
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c"]".p(),
                            );
                        }
                        t_2.live()
                    }),
                    c";\n".p(),
                );
            }
        } else if eq_str(name, c"%GetClassMapConstant".p()) {
            let class_type: Ptr<ClassType> = ClassType::cast((*instruction.specialization_types.index(0)).cast());
            // As in CSAGenerator, a class that isn't the parameter of a TNode.
            let is_known: bool = {
                rt::temp!(t, string);
                crate::lib::string::eq(class_type.name(), {
                    rt::ok!(class_type.get_generated_t_node_type_name(t.p()));
                    t.live()
                })
            };
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_string(self.out(), {
                        RustBorder::typed_function(
                            t_3.p(),
                            {
                                *t.p().m() = string::with_value(c"GetClassMapConstant".p(), rt::zeroed!(allocator<i8>));
                                t.live()
                            },
                            {
                                *t_2.p().m() = if is_known {
                                    string::new_copy(class_type.name())
                                } else {
                                    string::with_value(c"void".p(), rt::zeroed!(allocator<i8>))
                                };
                                t_2.live()
                            },
                        );
                        t_3.live()
                    }),
                    c"(state_);\n".p(),
                );
            }
        } else if eq_str(name, c"%FromConstexpr".p()) {
            let mut kinds: [EmitInstructionStruct; 11] = [
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_smi_type()),
                    function: c"smi".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_number_type()),
                    function: c"number".p(),
                    constexpr_type: rt::ok!(TypeOracle::get_const_float64_type()),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_string_type()),
                    function: c"string".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int_ptr_type()),
                    function: c"int_ptr".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint_ptr_type()),
                    function: c"uint_ptr".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int32_type()),
                    function: c"int32".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint8_type()),
                    function: c"uint32".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint32_type()),
                    function: c"uint32".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_int64_type()),
                    function: c"int64".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_uint64_type()),
                    function: c"uint64".p(),
                    constexpr_type: Ptr::null(),
                },
                EmitInstructionStruct {
                    type_: rt::ok!(TypeOracle::get_bool_type()),
                    function: c"bool".p(),
                    constexpr_type: rt::ok!(TypeOracle::get_constexpr_bool_type()),
                },
            ];
            for kind in rt::each_in(kinds.p()) {
                if !return_type.dyn_is_subtype_of(kind.type_) {
                    continue;
                }
                {
                    rt::temp!(t, string);
                    print_str(
                        print_string(
                            print_str(print_str(print_str(self.out(), c"ca_.".p()), kind.function), c"_constant(".p()),
                            {
                                if !kind.constexpr_type.is_null() {
                                    rt::ok!(RustBorder::convert(
                                        t.p(),
                                        kind.constexpr_type,
                                        *parameter_types.index(0),
                                        args.index(0)
                                    ));
                                } else {
                                    *t.p().m() = string::new_copy(args.index(0));
                                }
                                t.live()
                            },
                        ),
                        c");\n".p(),
                    );
                }
                return;
            }
            {
                report_error_with_2_args::<[i8; 45], _>(
                    Ptr::new(rt::literal(b"%FromConstexpr does not support return type \0")),
                    return_type,
                );
                return rt::nothing();
            };
        } else {
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        add_str_copy(t.p(), c"no built in intrinsic with name ".p(), name);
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
    pub type_: Ptr<Type>,
    pub function: Ptr<i8>,
    pub constexpr_type: Ptr<Type>,
}

impl RustGenerator {
    pub unsafe fn emit_instruction_call_csa_macro_instruction(
        &self,
        instruction: Ptr<CallCsaMacroInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let signature: Ptr<Signature> = instruction.macro_.signature();
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments(
            args,
            signature.parameter_types.types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_call_csa_macro_instruction(
            results.p(),
            instruction,
            rt::ok!(lowered_slot_count(signature.return_type)),
        );
        let _results = rt::guard(results.p());
        stack.push_many(results.p());
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(self.emit_macro_call(
            instruction.macro_,
            Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
            results.p()
        ));
        self.post_callable_exception_preparation(
            catch_name,
            signature.return_type,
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
        let signature: Ptr<Signature> = instruction.macro_.signature();
        let return_type = signature.return_type;
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments(
            args,
            signature.parameter_types.types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_call_csa_macro_and_branch_instruction(
            results.p(),
            instruction,
            if return_type.is_never() { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(results.p());
        rt::scoped!(vector<string, allocator<string>>, label_names = vector::<string, allocator<string>>::new());
        rt::scoped!(VectorStringVector, label_values = VectorStringVector::new());
        let labels = signature.labels.p();
        // DCHECK_EQ(labels.size(), instruction.label_blocks.size());
        let mut i: usize = 0;
        while i < labels.size() {
            {
                rt::temp!(t, string);
                label_names.push_back_move_3({
                    self.fresh_label_name(t.p());
                    t.live()
                });
            }
            label_values.push_back_move_3(Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0));
            args.push_back_copy_5(label_names.index_mut(i));
            let mut j: usize = 0;
            while j < labels.index(i).types.size() {
                {
                    let mut variable = rt::room!(string);
                    self.fresh_node_name(variable.p());
                    let _variable = rt::guard(variable.p());
                    {
                        rt::temp!(t, string);
                        label_values.index_mut(i).push_back_move_3({
                            add_string_copy(t.p(), variable.p(), c".value()".p());
                            t.live()
                        });
                    }
                    self.set_definition_variable(
                        Ptr::to(&mut rt::ok!(instruction.get_label_value_definition(i, j))),
                        label_values.index_mut(i).back_mut(),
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
                                                self.declarations
                                                    .p()
                                                    .cast::<u8>()
                                                    .add(offset_of!(stringstream, vptr_16))
                                                    .cast(),
                                                *INDENT.p(),
                                            ),
                                            c"let ".p(),
                                        ),
                                        variable.p(),
                                    ),
                                    c" = ca_.variable(Rep::".p(),
                                ),
                                {
                                    rt::ok!(representation_of_type(t.p(), *labels.index(i).types.index(j)));
                                    t.live()
                                },
                            ),
                            c");\n".p(),
                        );
                    }
                    {
                        rt::temp!(t, string);
                        args.push_back_move_3({
                            add_string_copy(t.p(), variable.p(), c".p()".p());
                            t.live()
                        });
                    }
                }
                j += 1;
            }
            print_str(
                print_string(print_str(self.line(), c"let ".p()), label_names.index_mut(i)),
                c" = ca_.label();\n".p(),
            );
            i += 1;
        }
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::ok!(self.emit_macro_call(
            instruction.macro_,
            Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
            results.p()
        ));
        self.post_callable_exception_preparation(
            catch_name,
            return_type,
            instruction.catch_block,
            pre_call_stack.p(),
            Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
        );
        if instruction.return_continuation.to_bool() {
            self.emit_goto(*instruction.return_continuation.deref(), stack, results.p());
        }
        let mut i: usize = 0;
        while i < label_names.size() {
            print_str(
                print_string(print_str(self.line(), c"if ca_.bind_label(".p()), label_names.index_mut(i)),
                c") {\n".p(),
            );
            self.indent.add_assign_2(*INDENT.p());
            self.emit_goto(*instruction.label_blocks.index(i), stack, label_values.index_mut(i));
            self.indent.resize(self.indent.size().wrapping_sub(4));
            print_str(self.line(), c"}\n".p());
            i += 1;
        }
    }

    pub unsafe fn emit_instruction_make_lazy_node_instruction(
        &self,
        instruction: Ptr<MakeLazyNodeInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::local!(args, vector<string, allocator<string>>);
        rt::ok!(self.process_arguments(
            args,
            instruction.macro_.signature().parameter_types.types.p(),
            Ptr::to(&mut rt::scoped(vector::new_copy_3(instruction.constexpr_arguments.p())).0),
            stack
        ));
        let _args = rt::guard(args);
        let mut result = rt::room!(string);
        self.definition_to_variable(result.p(), Ptr::to(&mut instruction.get_value_definition()));
        let _result = rt::guard(result.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result.p())).0));
        print_str(
            print_string(
                print_str(
                    print_str(
                        self.declarations.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        *INDENT.p(),
                    ),
                    c"let mut ".p(),
                ),
                result.p(),
            ),
            c" = NOT_LAZY;\n".p(),
        );
        {
            rt::temp!(t, string);
            print_str(
                print_string(print_str(print_string(self.line(), result.p()), c" = lazy(move || ".p()), {
                    rt::ok!(Self::macro_call(t.p(), instruction.macro_, args));
                    t.live()
                }),
                c");\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_call_builtin_instruction(
        &self,
        instruction: Ptr<CallBuiltinInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut arguments = rt::room!(vector<string, allocator<string>>);
        stack.pop_many(arguments.p(), instruction.argc);
        let _arguments = rt::guard(arguments.p());
        if !rt::ok!(instruction.builtin.signature().has_context_parameter()) {
            arguments.insert_string(
                __wrap_iter::from_ptr(arguments.begin_mut()),
                Ptr::to(&mut rt::scoped(string::with_value(c"NONE".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        let mut call = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_string(
                call.p(),
                {
                    add_string_string(
                        t_5.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"(".p(), {
                                        RustBorder::builtin_id(t.p(), instruction.builtin.external_name());
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c", &[".p(),
                            );
                            t_2.live()
                        },
                        {
                            join(t_4.p(), arguments.p());
                            t_4.live()
                        },
                    );
                    t_5.live()
                },
                c"]);\n".p(),
            );
        }
        let _call = rt::guard(call.p());
        if instruction.is_tailcall {
            print_string(
                print_str(
                    self.line(),
                    if instruction.builtin.is_java_script() {
                        c"ca_.tail_call_js_builtin".p()
                    } else {
                        c"ca_.tail_call_builtin".p()
                    },
                ),
                call.p(),
            );
            return;
        }
        rt::local!(result_types, TypeVector);
        rt::ok!(lower_type(result_types, instruction.builtin.signature().return_type));
        let _result_types = rt::guard(result_types);
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_call_builtin_instruction(results.p(), instruction, result_types.size());
        let _results = rt::guard(results.p());
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        stack.push_many(results.p());
        match results.size() {
            0 => {
                print_string(print_str(self.line(), c"ca_.call_builtin_void".p()), call.p());
            }
            1 => {
                print_string(
                    print_str(print_string(self.line(), results.index(0)), c" = ca_.call_builtin".p()),
                    call.p(),
                );
            }
            _ => {
                // One node stands for all results.
                let mut pair = rt::room!(string);
                {
                    rt::temp!(t, string);
                    add_string_string_copy(
                        pair.p(),
                        {
                            add_string_copy(t.p(), results.index(0), c"_and_".p());
                            t.live()
                        },
                        results.index(1),
                    );
                }
                let _pair = rt::guard(pair.p());
                print_string(
                    print_str(print_string(print_str(self.line(), c"let ".p()), pair.p()), c" = ca_.call_builtin".p()),
                    call.p(),
                );
                let mut i: usize = 0;
                while i < results.size() {
                    print_str(
                        print_string(
                            print_str(
                                print_str(print_string(self.line(), results.index(i)), c" = ca_.projection(".p())
                                    .shl_usize(i),
                                c", ".p(),
                            ),
                            pair.p(),
                        ),
                        c");\n".p(),
                    );
                    i += 1;
                }
            }
        }
        self.post_callable_exception_preparation(
            catch_name,
            if result_types.empty() { rt::ok!(TypeOracle::get_void_type()) } else { *result_types.index(0) },
            instruction.catch_block,
            pre_call_stack.p(),
            Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
        );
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
        if !rt::ok!(instruction.type_.has_context_parameter()) {
            arguments.insert_string(
                __wrap_iter::from_ptr(arguments.begin_mut()),
                Ptr::to(&mut rt::scoped(string::with_value(c"NONE".p(), rt::zeroed!(allocator<i8>))).0),
            );
        }
        rt::local!(result, string);
        self.define_node(result, Ptr::to(&mut instruction.get_value_definition(0)));
        let _result = rt::guard(result);
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result)).0));
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_str(print_string(self.line(), result), c" = ca_.call_builtin_pointer(".p())
                                    .shl_usize(instruction.type_.function_pointer_type_id()),
                                c", ".p(),
                            ),
                            function.p(),
                        ),
                        c", &[".p(),
                    ),
                    {
                        join(t.p(), arguments.p());
                        t.live()
                    },
                ),
                c"]);\n".p(),
            );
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
        rt::local!(id, string);
        {
            rt::temp!(t, string);
            rt::ok!(RustBorder::enumerator(id, {
                add_str_copy(t.p(), c"Runtime::k".p(), instruction.runtime_function.external_name());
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
            add_string(
                call.p(),
                {
                    add_string_string(
                        t_2.p(),
                        {
                            add_string(
                                t_3.p(),
                                {
                                    add_str_copy(t.p(), c"(".p(), id);
                                    t.live()
                                },
                                c", &[".p(),
                            );
                            t_3.live()
                        },
                        {
                            join(t_4.p(), arguments.p());
                            t_4.live()
                        },
                    );
                    t_2.live()
                },
                c"]);\n".p(),
            );
        }
        let _call = rt::guard(call.p());
        if instruction.is_tailcall {
            print_string(print_str(self.line(), c"ca_.tail_call_runtime".p()), call.p());
            return;
        }
        let mut results = rt::room!(vector<string, allocator<string>>);
        self.define_nodes_call_runtime_instruction(
            results.p(),
            instruction,
            if return_type.is_never() { 0 } else { rt::ok!(lowered_slot_count(return_type)) },
        );
        let _results = rt::guard(results.p());
        rt::local!(catch_name, string);
        self.pre_callable_exception_preparation(catch_name, instruction.catch_block);
        let _catch_name = rt::guard(catch_name);
        rt::scoped!(Stack<string>, pre_call_stack = Stack::<string>::new_copy_string(stack));
        stack.push_many(results.p());
        {
            rt::temp!(t, string);
            print_string(
                print_str(
                    print_string(self.line(), {
                        Self::assignment(t.p(), results.p());
                        t.live()
                    }),
                    c"ca_.call_runtime".p(),
                ),
                call.p(),
            );
        }
        if return_type.is_never() {
            print_str(self.line(), c"ca_.unreachable();\n".p());
        }
        self.post_callable_exception_preparation(
            catch_name,
            return_type,
            instruction.catch_block,
            pre_call_stack.p(),
            Ptr::to(&mut rt::ok!(instruction.get_exception_object_definition())),
        );
    }

    pub unsafe fn emit_instruction_branch_instruction(
        &self,
        instruction: Ptr<BranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let mut condition = rt::room!(string);
        stack.pop_string(condition.p());
        let _condition = rt::guard(condition.p());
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
                                                print_string(print_str(self.line(), c"ca_.branch(".p()), condition.p()),
                                                c", ".p(),
                                            ),
                                            {
                                                self.block_name(t.p(), instruction.if_true);
                                                t.live()
                                            },
                                        ),
                                        c", &[".p(),
                                    ),
                                    {
                                        join(t_2.p(), {
                                            Self::phi_inputs(t_3.p(), instruction.if_true, stack, {
                                                *t_7.p().m() = vector::new();
                                                t_7.live()
                                            });
                                            t_3.live()
                                        });
                                        t_2.live()
                                    },
                                ),
                                c"], ".p(),
                            ),
                            {
                                self.block_name(t_4.p(), instruction.if_false);
                                t_4.live()
                            },
                        ),
                        c", &[".p(),
                    ),
                    {
                        join(t_5.p(), {
                            Self::phi_inputs(t_6.p(), instruction.if_false, stack, {
                                *t_8.p().m() = vector::new();
                                t_8.live()
                            });
                            t_6.live()
                        });
                        t_5.live()
                    },
                ),
                c"]);\n".p(),
            );
        }
    }

    pub unsafe fn emit_instruction_constexpr_branch_instruction(
        &self,
        instruction: Ptr<ConstexprBranchInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        print_str(print_string(print_str(self.line(), c"if ".p()), instruction.condition.p()), c" {\n".p());
        self.indent.add_assign_2(*INDENT.p());
        self.emit_goto(
            instruction.if_true,
            stack,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
        self.indent.resize(self.indent.size().wrapping_sub(4));
        print_str(self.line(), c"} else {\n".p());
        self.indent.add_assign_2(*INDENT.p());
        self.emit_goto(
            instruction.if_false,
            stack,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
        self.indent.resize(self.indent.size().wrapping_sub(4));
        print_str(self.line(), c"}\n".p());
    }

    pub unsafe fn emit_instruction_goto_instruction(
        &self,
        instruction: Ptr<GotoInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        self.emit_goto(
            instruction.destination,
            stack,
            Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
        );
    }

    pub unsafe fn emit_instruction_goto_external_instruction(
        &self,
        instruction: Ptr<GotoExternalInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        let range: iterator_range<reverse_iterator<__wrap_iter<Ptr<string>>>> =
            reversed_vector(instruction.variable_names.p());
        let begin: reverse_iterator<__wrap_iter<Ptr<string>>> = range.begin_2();
        let end: reverse_iterator<__wrap_iter<Ptr<string>>> = range.end_2();
        while ne_ptr___wrap_iter(begin, end) {
            let variable: Ptr<string> = begin.deref();
            {
                rt::temp!(t, string);
                print_str(
                    print_string(print_str(print_string(print_str(self.line(), c"set(".p()), variable), c", ".p()), {
                        stack.pop_string(t.p());
                        t.live()
                    }),
                    c");\n".p(),
                );
            }
            begin.inc();
        }
        print_str(
            print_string(print_str(self.line(), c"ca_.goto_label(".p()), instruction.destination.p()),
            c");\n".p(),
        );
    }

    pub unsafe fn emit_instruction_return_instruction(
        &self,
        instruction: Ptr<ReturnInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::local!(values, string);
        {
            rt::temp!(t, vector<string, allocator<string>>);
            join(values, {
                stack.pop_many(t.p(), instruction.count);
                t.live()
            });
        }
        let _values = rt::guard(values);
        if matches!(*self.linkage.deref_mut(), BuiltinKind::VarArgsJavaScript) {
            print_str(print_string(print_str(self.line(), c"arguments.pop_and_return(".p()), values), c");\n".p());
        } else {
            print_str(print_string(print_str(self.line(), c"ca_.return_(&[".p()), values), c"]);\n".p());
        }
    }

    pub unsafe fn emit_instruction_print_error_instruction(
        &self,
        instruction: Ptr<PrintErrorInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            print_str(
                print_string(print_str(self.line(), c"ca_.print_error(".p()), {
                    RustBorder::string_literal(t_2.p(), {
                        string_literal_quote(t.p(), instruction.message.p());
                        t.live()
                    });
                    t_2.live()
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
                print_str(self.line(), c"ca_.unreachable();\n".p());
            }
            AbortInstructionKind::DebugBreak => {
                print_str(self.line(), c"ca_.debug_break();\n".p());
            }
            AbortInstructionKind::AssertionFailure => {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                print_str(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(self.line(), c"ca_.fail_assert(".p()), {
                                    RustBorder::string_literal(t_2.p(), {
                                        string_literal_quote(t.p(), instruction.message.p());
                                        t.live()
                                    });
                                    t_2.live()
                                }),
                                c", ".p(),
                            ),
                            {
                                RustBorder::string_literal(t_3.p(), {
                                    string_literal_quote(
                                        t_4.p(),
                                        SourceFileMap::path_from_v8_root(instruction.pos.source),
                                    );
                                    t_4.live()
                                });
                                t_3.live()
                            },
                        ),
                        c", ".p(),
                    )
                    .shl_i32(instruction.pos.start.line.wrapping_add(1)),
                    c");\n".p(),
                );
            }
        }
    }

    pub unsafe fn emit_instruction_unsafe_cast_instruction(
        &self,
        instruction: Ptr<UnsafeCastInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        self.set_definition_variable(Ptr::to(&mut instruction.get_value_definition()), stack.top());
    }

    pub unsafe fn emit_instruction_load_reference_instruction(
        &self,
        instruction: Ptr<LoadReferenceInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        // We should never load or store builtin pointers because the heap may be
        // corrupted.
        check!(!instruction.type_.is_builtin_pointer_type(), c"!instruction.type->IsBuiltinPointerType()");
        rt::local!(result, string);
        self.define_node(result, Ptr::to(&mut instruction.get_value_definition()));
        let _result = rt::guard(result);
        let mut offset = rt::room!(string);
        stack.pop_string(offset.p());
        let _offset = rt::guard(offset.p());
        let mut object = rt::room!(string);
        stack.pop_string(object.p());
        let _object = rt::guard(object.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result)).0));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(print_str(print_string(self.line(), result), c" = ".p()), {
                                    RustBorder::typed_function(
                                        t_3.p(),
                                        {
                                            *t.p().m() =
                                                string::with_value(c"LoadReference".p(), rt::zeroed!(allocator<i8>));
                                            t.live()
                                        },
                                        {
                                            rt::ok!(instruction.type_.get_generated_t_node_type_name(t_2.p()));
                                            t_2.live()
                                        },
                                    );
                                    t_3.live()
                                }),
                                c"(state_, ".p(),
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
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        print_string(self.line(), {
                                            RustBorder::typed_function(
                                                t_3.p(),
                                                {
                                                    *t.p().m() = string::with_value(
                                                        c"StoreReference".p(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                },
                                                {
                                                    rt::ok!(instruction.type_.get_generated_t_node_type_name(t_2.p()));
                                                    t_2.live()
                                                },
                                            );
                                            t_3.live()
                                        }),
                                        c"(state_, ".p(),
                                    ),
                                    object.p(),
                                ),
                                c", ".p(),
                            ),
                            offset.p(),
                        ),
                        c", ".p(),
                    ),
                    value.p(),
                ),
                c");\n".p(),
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
    pub unsafe fn destroy(&self) { self.text.destroy(); }

    #[inline]
    pub unsafe fn new(struct_type: Ptr<Type>, field: Ptr<BitField>) -> Self {
        let mut this = Self {
            is_smi: Type::match_unary_generic(struct_type, rt::ok!(TypeOracle::get_smi_tagged_generic())).has_value(),
            is_word: false,
            is_field_word: false,
            text: rt::room!(string),
        };
        this.is_word = this.is_smi || rt::ok!(is_pointer_size_integral_type(struct_type));
        this.is_field_word = rt::ok!(is_pointer_size_integral_type(field.name_and_type.type_));
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_string_string(
                this.text.p(),
                {
                    add_string(
                        t_2.p(),
                        {
                            to_string(
                                t.p().raw(),
                                field.offset.wrapping_add(if this.is_smi {
                                    TargetArchitecture::smi_tag_and_shift_size()
                                } else {
                                    0
                                }),
                            );
                            t.live()
                        },
                        c", ".p(),
                    );
                    t_2.live()
                },
                {
                    to_string(t_3.p().raw(), field.num_bits);
                    t_3.live()
                },
            );
        }
        this
    }
}

impl rt::Destroy for BitFieldPlace {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFieldPlace) { BitFieldPlace::destroy(&*this) }
}

impl RustGenerator {
    pub unsafe fn emit_instruction_load_bit_field_instruction(
        &self,
        instruction: Ptr<LoadBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            BitFieldPlace,
            place = rt::ok!(BitFieldPlace::new(instruction.bit_field_struct_type, instruction.bit_field.p()))
        );
        rt::local!(result, string);
        self.define_node(result, Ptr::to(&mut instruction.get_value_definition()));
        let _result = rt::guard(result);
        let mut word = rt::room!(string);
        stack.pop_string(word.p());
        let _word = rt::guard(word.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result)).0));
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                word.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_smi_to_word(".p(), word.p());
                            t.live()
                        },
                        c")".p(),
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
                                print_str(print_string(self.line(), result), c" = ca_.".p()),
                                if place.is_word {
                                    if place.is_field_word {
                                        c"decode_word".p()
                                    } else {
                                        c"decode_word32_from_word".p()
                                    }
                                } else if place.is_field_word {
                                    c"decode_word_from_word32".p()
                                } else {
                                    c"decode_word32".p()
                                },
                            ),
                            c"(".p(),
                        ),
                        place.text.p(),
                    ),
                    c", ".p(),
                ),
                word.p(),
            ),
            c");\n".p(),
        );
    }

    pub unsafe fn emit_instruction_store_bit_field_instruction(
        &self,
        instruction: Ptr<StoreBitFieldInstruction>,
        stack: Ptr<Stack<string>>,
    ) {
        rt::scoped!(
            BitFieldPlace,
            place = rt::ok!(BitFieldPlace::new(instruction.bit_field_struct_type, instruction.bit_field.p()))
        );
        rt::local!(result, string);
        self.define_node(result, Ptr::to(&mut instruction.get_value_definition()));
        let _result = rt::guard(result);
        let mut value = rt::room!(string);
        stack.pop_string(value.p());
        let _value = rt::guard(value.p());
        let mut word = rt::room!(string);
        stack.pop_string(word.p());
        let _word = rt::guard(word.p());
        stack.push(Ptr::to(&mut rt::scoped(string::new_copy(result)).0));
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                word.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_smi_to_word(".p(), word.p());
                            t.live()
                        },
                        c")".p(),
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
            add_string(
                update.p(),
                {
                    add_string(
                        t_3.p(),
                        {
                            add_string(
                                t_4.p(),
                                {
                                    add_string_string_copy(
                                        t_5.p(),
                                        {
                                            add_string(
                                                t_6.p(),
                                                {
                                                    add_string_string_copy(
                                                        t_7.p(),
                                                        {
                                                            add_string(
                                                                t_8.p(),
                                                                {
                                                                    add_string_string_copy(
                                                                        t_9.p(),
                                                                        {
                                                                            add_string(
                                                                                t_10.p(),
                                                                                {
                                                                                    add_string(
                                                                                        t_2.p(),
                                                                                        {
                                                                                            *t.p().m() =
                                                                                                string::with_value(
                                                                                                    c"ca_.".p(),
                                                                                                    rt::zeroed!(
                                                                                                        allocator<i8>
                                                                                                    ),
                                                                                                );
                                                                                            t.live()
                                                                                        },
                                                                                        if place.is_word {
                                                                                            if place.is_field_word {
                                                                                                c"update_word".p()
                                                                                            } else {
                                                                                                c"update_word32_in_word"
                                                                                                    .p()
                                                                                            }
                                                                                        } else if place.is_field_word {
                                                                                            c"update_word_in_word32".p()
                                                                                        } else {
                                                                                            c"update_word32".p()
                                                                                        },
                                                                                    );
                                                                                    t_2.live()
                                                                                },
                                                                                c"(".p(),
                                                                            );
                                                                            t_10.live()
                                                                        },
                                                                        place.text.p(),
                                                                    );
                                                                    t_9.live()
                                                                },
                                                                c", ".p(),
                                                            );
                                                            t_8.live()
                                                        },
                                                        word.p(),
                                                    );
                                                    t_7.live()
                                                },
                                                c", ".p(),
                                            );
                                            t_6.live()
                                        },
                                        value.p(),
                                    );
                                    t_5.live()
                                },
                                c", ".p(),
                            );
                            t_4.live()
                        },
                        if instruction.starts_as_zero { c"true".p() } else { c"false".p() },
                    );
                    t_3.live()
                },
                c")".p(),
            );
        }
        let _update = rt::guard(update.p());
        if place.is_smi {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                update.assign_move({
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(t.p(), c"ca_.bitcast_word_to_smi(".p(), update.p());
                            t.live()
                        },
                        c")".p(),
                    );
                    t_2.live()
                });
            }
        }
        print_str(print_string(print_str(print_string(self.line(), result), c" = ".p()), update.p()), c";\n".p());
    }
}

// ---------------------------------------------------------------------------
// C++ for the border.

pub static NODE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"compiler::Node*".as_ptr()));

pub unsafe fn c_type(kind: ConstexprKind) -> Ptr<i8> {
    match kind {
        ConstexprKind::Integer => c"intptr_t".p(),
        ConstexprKind::Literal => c"__int128".p(),
        ConstexprKind::Bool => c"bool".p(),
        ConstexprKind::Float => c"double".p(),
        ConstexprKind::String => c"const char*".p(),
    }
}

pub unsafe fn c_type_type(type_: Ptr<Type>) -> Ptr<i8> { c_type(rt::ok!(kind_of(type_))) }

/// Functions of the border have parameters that C has too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BorderSignature {
    pub parameters: vector<string, allocator<string>>,
    pub count: usize,
}

impl BorderSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: vector::new(), count: 0 } }

    #[inline]
    pub unsafe fn destroy(&self) { self.parameters.destroy_4(); }

    /// Adds the parameters for one of C++'s, and returns the value of that.
    #[inline]
    pub unsafe fn add_parameter(&self, ret: Ptr<string>, type_: Ptr<Type>) {
        if type_.dyn_is_constexpr() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::ok!(Self::from_rust(ret, type_, {
                    self.add(
                        t_3.p(),
                        {
                            *t.p().m() = string::with_value(rt::ok!(c_type_type(type_)), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live()
                }));
            }
            return;
        }
        let result: optional_2<Ptr<Type>> = rt::ok!(match_lazy(type_));
        if result.to_bool() {
            let mut name = rt::room!(string);
            self.add(
                name.p(),
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"const torque_runtime::LazyNode*".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                Ptr::to(
                    &mut rt::scoped(string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))).0,
                ),
            );
            let _name = rt::guard(name.p());
            rt::local!(type_name, string);
            rt::ok!((*result.deref_mut()).get_generated_t_node_type_name(type_name));
            let _type_name = rt::guard(type_name);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                add_string(
                    ret,
                    {
                        add_string_string_copy(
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
                                                            t_3.p(),
                                                            {
                                                                add_string(
                                                                    t_2.p(),
                                                                    {
                                                                        add_str_copy(
                                                                            t.p(),
                                                                            c"std::function<TNode<".p(),
                                                                            type_name,
                                                                        );
                                                                        t.live()
                                                                    },
                                                                    c">()>([=] { return TNode<".p(),
                                                                );
                                                                t_2.live()
                                                            },
                                                            type_name,
                                                        );
                                                        t_3.live()
                                                    },
                                                    c">::UncheckedCast(".p(),
                                                );
                                                t_7.live()
                                            },
                                            name.p(),
                                        );
                                        t_6.live()
                                    },
                                    c"->run(".p(),
                                );
                                t_5.live()
                            },
                            name.p(),
                        );
                        t_4.live()
                    },
                    c")); })".p(),
                );
            }
            return;
        }
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            rt::scoped!(vector<string, allocator<string>>, fields = vector::<string, allocator<string>>::new());
            let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
            for field in rt::each(range.begin().__i, range.end().__i) {
                {
                    rt::temp!(t, string);
                    fields.push_back_move_3({
                        rt::ok!(self.add_parameter(t.p(), field.name_and_type.type_));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                add_string(
                    ret,
                    {
                        add_string_string(
                            t_4.p(),
                            {
                                add_string(
                                    t_2.p(),
                                    {
                                        rt::ok!((*struct_type.deref_mut()).get_generated_type_name(t.p()));
                                        t.live()
                                    },
                                    c"{".p(),
                                );
                                t_2.live()
                            },
                            {
                                join(t_3.p(), fields.p());
                                t_3.live()
                            },
                        );
                        t_4.live()
                    },
                    c"}".p(),
                );
            }
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::ok!(Self::typed(ret, type_, {
                self.add(
                    t_3.p(),
                    {
                        *t.p().m() = string::with_value(*NODE.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        *t_2.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                );
                t_3.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn add_labels(
        &self,
        labels: Ptr<LabelDeclarationVector>,
        arguments: Ptr<vector<string, allocator<string>>>,
    ) {
        for label in rt::each(labels.begin().__i, labels.end().__i) {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                arguments.push_back_move_3({
                    self.add(
                        t_3.p(),
                        {
                            *t.p().m() =
                                string::with_value(c"compiler::CodeAssemblerLabel*".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
            }
            for type_ in rt::values(label.types.begin().__i, label.types.end().__i) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_8, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    arguments.push_back_move_3({
                        add_string(
                            t_4.p(),
                            {
                                add_string_string(
                                    t_5.p(),
                                    {
                                        add_string(
                                            t_3.p(),
                                            {
                                                add_str(
                                                    t_2.p(),
                                                    c"static_cast<compiler::TypedCodeAssemblerVariable<".p(),
                                                    {
                                                        rt::ok!(type_.get_generated_t_node_type_name(t.p()));
                                                        t.live()
                                                    },
                                                );
                                                t_2.live()
                                            },
                                            c">*>(".p(),
                                        );
                                        t_3.live()
                                    },
                                    {
                                        self.add(
                                            t_8.p(),
                                            {
                                                *t_6.p().m() = string::with_value(
                                                    c"compiler::CodeAssemblerVariable*".p(),
                                                    rt::zeroed!(allocator<i8>),
                                                );
                                                t_6.live()
                                            },
                                            {
                                                *t_7.p().m() = string::with_value(
                                                    Ptr::new(rt::EMPTY.as_ptr()),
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
                            c")".p(),
                        );
                        t_4.live()
                    });
                }
            }
        }
    }

    #[inline]
    pub unsafe fn add(&self, ret: Ptr<string>, type_: Ptr<string>, name: Ptr<string>) {
        if name.empty() {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                name.assign_move({
                    add_str(t_2.p(), c"p_".p(), {
                        to_string_usize(t.p().raw(), {
                            let v = self.count;
                            self.m().count = v.wrapping_add(1);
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
            self.parameters.push_back_move_3({
                add_string_string_copy(
                    t_2.p(),
                    {
                        add_string_copy(t.p(), type_, c" ".p());
                        t.live()
                    },
                    name,
                );
                t_2.live()
            });
        }
        *ret.m() = string::new_move(name);
    }

    #[inline]
    pub unsafe fn text(&self, ret: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_string(
                ret,
                {
                    add_str(t_3.p(), c"(compiler::CodeAssemblerState* state_".p(), {
                        if self.parameters.empty() {
                            *t_2.p().m() = string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>));
                        } else {
                            add_str(t_2.p(), c", ".p(), {
                                join(t.p(), self.parameters.p());
                                t.live()
                            });
                        }
                        t_2.live()
                    });
                    t_3.live()
                },
                c")".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn typed(ret: Ptr<string>, type_: Ptr<Type>, node: Ptr<string>) {
        {
            rt::temp!(t, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            add_string(
                ret,
                {
                    add_string_string_copy(
                        t_4.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_str(t_3.p(), c"TNode<".p(), {
                                        rt::ok!(type_.get_generated_t_node_type_name(t.p()));
                                        t.live()
                                    });
                                    t_3.live()
                                },
                                c">::UncheckedCast(".p(),
                            );
                            t_2.live()
                        },
                        node,
                    );
                    t_4.live()
                },
                c")".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn from_rust(ret: Ptr<string>, type_: Ptr<Type>, value: Ptr<string>) {
        rt::local!(name, string);
        rt::ok!(type_.tagglified_cpp_type_name(name));
        let _name = rt::guard(name);
        if eq_str(name, rt::ok!(c_type_type(type_))) {
            *ret.m() = string::new_copy(value);
            return;
        }
        if eq_str(name, c"int31_t".p()) {
            {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"int31_t(static_cast<int>(".p(), value);
                        t.live()
                    },
                    c"))".p(),
                );
            }
            return;
        }
        if matches!(rt::ok!(kind_of(type_)), ConstexprKind::Literal) {
            {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"torque_runtime::ToLiteral(".p(), value);
                        t.live()
                    },
                    c")".p(),
                );
            }
            return;
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            add_string(
                ret,
                {
                    add_string_string_copy(
                        t_3.p(),
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_str_copy(t.p(), c"static_cast<".p(), name);
                                    t.live()
                                },
                                c">(".p(),
                            );
                            t_2.live()
                        },
                        value,
                    );
                    t_3.live()
                },
                c")".p(),
            );
        }
    }

    #[inline]
    pub unsafe fn to_rust(ret: Ptr<string>, kind: ConstexprKind, value: Ptr<string>) {
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"static_cast<intptr_t>(".p(), value);
                        t.live()
                    },
                    c")".p(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"torque_runtime::ToInt128(".p(), value);
                        t.live()
                    },
                    c")".p(),
                );
            }
            _ => {
                *ret.m() = string::new_copy(value);
            }
        }
    }

    #[inline]
    pub unsafe fn to_rust_type(ret: Ptr<string>, type_: Ptr<Type>, value: Ptr<string>) {
        Self::to_rust(ret, rt::ok!(kind_of(type_)), value);
    }
}

impl rt::Destroy for BorderSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut BorderSignature) { BorderSignature::destroy(&*this) }
}

/// The nodes of a struct `value`.
pub unsafe fn nodes_of(ret: Ptr<vector<string, allocator<string>>>, type_: Ptr<Type>, value: Ptr<string>) {
    let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
    if !struct_type.to_bool() {
        *ret.m() = {
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(&rt::scoped([string::new_copy(value)]).0),
            )
        };
        return;
    }
    *ret.m() = vector::new();
    let _nodes = rt::guard(ret);
    let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
    for field in rt::each(range.begin().__i, range.end().__i) {
        {
            rt::local!(range_2, vector<string, allocator<string>>);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::ok!(nodes_of(range_2, field.name_and_type.type_, {
                    add_string_string_copy(
                        t_2.p(),
                        {
                            add_string_copy(t.p(), value, c".".p());
                            t.live()
                        },
                        field.name_and_type.name.p(),
                    );
                    t_2.live()
                }));
            }
            let _range = rt::guard(range_2);
            for node in rt::each(range_2.begin_mut().__i, range_2.end_mut().__i) {
                ret.push_back_move_3(node);
            }
        }
    }
    core::mem::forget(_nodes);
}

/// A struct of the next nodes in an array `nodes`.
pub unsafe fn struct_of(ret: Ptr<string>, type_: Ptr<Type>, next: Ptr<usize>) {
    let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
    if !struct_type.to_bool() {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::ok!(BorderSignature::typed(ret, type_, {
                add_string(
                    t_3.p(),
                    {
                        add_str(t_2.p(), c"nodes[".p(), {
                            to_string_usize(t.p().raw(), {
                                let v = *next;
                                *next.m() = v.wrapping_add(1);
                                v
                            });
                            t.live()
                        });
                        t_2.live()
                    },
                    c"]".p(),
                );
                t_3.live()
            }));
        }
        return;
    }
    rt::scoped!(vector<string, allocator<string>>, fields = vector::<string, allocator<string>>::new());
    let range: Ptr<vector<Field, allocator<Field>>> = rt::ok!((*struct_type.deref_mut()).fields());
    for field in rt::each(range.begin().__i, range.end().__i) {
        {
            rt::temp!(t, string);
            fields.push_back_move_3({
                rt::ok!(struct_of(t.p(), field.name_and_type.type_, next));
                t.live()
            });
        }
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        add_string(
            ret,
            {
                add_string_string(
                    t_4.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                rt::ok!((*struct_type.deref_mut()).get_generated_type_name(t.p()));
                                t.live()
                            },
                            c"{".p(),
                        );
                        t_2.live()
                    },
                    {
                        join(t_3.p(), fields.p());
                        t_3.live()
                    },
                );
                t_4.live()
            },
            c"}".p(),
        );
    }
}

/// The function that calls an extern macro.
pub unsafe fn extern_macro_function(ret: Ptr<string>, name: Ptr<string>, macro_: Ptr<ExternMacro>) {
    let signature: Ptr<Signature> = macro_.signature();
    rt::scoped!(BorderSignature, border = BorderSignature::new());
    rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::new());
    let range: Ptr<TypeVector> = signature.types();
    for type_ in rt::values(range.begin().__i, range.end().__i) {
        {
            rt::temp!(t, string);
            arguments.push_back_move_3({
                rt::ok!(border.add_parameter(t.p(), type_));
                t.live()
            });
        }
    }
    rt::ok!(border.add_labels(signature.labels.p(), arguments.p()));
    let mut call = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_5, string);
        rt::temp!(t_2, string);
        add_string(
            call.p(),
            {
                add_string_string(
                    t_2.p(),
                    {
                        add_string(
                            t_3.p(),
                            {
                                add_string_string_copy(
                                    t_4.p(),
                                    {
                                        add_string_copy(t.p(), macro_.external_assembler_name(), c"(state_).".p());
                                        t.live()
                                    },
                                    macro_.external_name(),
                                );
                                t_4.live()
                            },
                            c"(".p(),
                        );
                        t_3.live()
                    },
                    {
                        join(t_5.p(), arguments.p());
                        t_5.live()
                    },
                );
                t_2.live()
            },
            c")".p(),
        );
    }
    let _call = rt::guard(call.p());
    let type_ = signature.return_type;
    rt::local!(cc, stringstream);
    cc.construct();
    let _cc = rt::guard(cc);
    if type_.is_void_or_never() {
        {
            rt::temp!(t, string);
            print_str(
                print_string(
                    print_str(
                        print_string(
                            print_string(
                                print_str(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"void ".p()),
                                name,
                            ),
                            {
                                border.text(t.p());
                                t.live()
                            },
                        ),
                        c" {\n  ".p(),
                    ),
                    call.p(),
                ),
                c";\n}\n".p(),
            );
        }
    } else if type_.dyn_is_constexpr() {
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
                                        cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        rt::ok!(c_type_type(type_)),
                                    ),
                                    c" ".p(),
                                ),
                                name,
                            ),
                            {
                                border.text(t.p());
                                t.live()
                            },
                        ),
                        c" {\n  return ".p(),
                    ),
                    {
                        rt::ok!(BorderSignature::to_rust_type(t_2.p(), type_, call.p()));
                        t_2.live()
                    },
                ),
                c";\n}\n".p(),
            );
        }
    } else {
        let struct_type: optional_2<Ptr<StructType>> = type_.struct_supertype();
        if struct_type.to_bool() {
            rt::local!(nodes, vector<string, allocator<string>>);
            rt::ok!(nodes_of(
                nodes,
                type_,
                Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0)
            ));
            let _nodes = rt::guard(nodes);
            if nodes.size() > 1 {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    border.add(
                        t_3.p(),
                        {
                            *t.p().m() = string::with_value(c"compiler::Node**".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_2.p().m() = string::with_value(c"to".p(), rt::zeroed!(allocator<i8>));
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
                                                    cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                    if nodes.size() == 1 { *NODE.p() } else { c"void".p() },
                                                ),
                                                c" ".p(),
                                            ),
                                            name,
                                        ),
                                        {
                                            border.text(t.p());
                                            t.live()
                                        },
                                    ),
                                    c" {\n  ".p(),
                                ),
                                {
                                    rt::ok!((*struct_type.deref_mut()).get_generated_type_name(t_2.p()));
                                    t_2.live()
                                },
                            ),
                            c" result = ".p(),
                        ),
                        call.p(),
                    ),
                    c";\n".p(),
                );
            }
            if nodes.size() == 1 {
                print_str(
                    print_string(
                        print_str(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"  return ".p()),
                        nodes.index(0),
                    ),
                    c";\n".p(),
                );
            } else {
                let mut i: usize = 0;
                while i < nodes.size() {
                    print_str(
                        print_string(
                            print_str(
                                print_str(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"  to[".p())
                                    .shl_usize(i),
                                c"] = ".p(),
                            ),
                            nodes.index(i),
                        ),
                        c";\n".p(),
                    );
                    i += 1;
                }
            }
            print_str(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"}\n".p());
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
                                                    cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                                    *NODE.p(),
                                                ),
                                                c" ".p(),
                                            ),
                                            name,
                                        ),
                                        {
                                            border.text(t.p());
                                            t.live()
                                        },
                                    ),
                                    c" {\n  return ".p(),
                                ),
                                {
                                    rt::ok!(type_.get_generated_type_name(t_2.p()));
                                    t_2.live()
                                },
                            ),
                            c"{".p(),
                        ),
                        call.p(),
                    ),
                    c"};\n}\n".p(),
                );
            }
        }
    }
    cc.str(ret);
}

/// A member template of CodeStubAssembler for one type.
pub unsafe fn typed_function_definition(
    ret: Ptr<string>,
    full_name: Ptr<string>,
    name: Ptr<string>,
    type_: Ptr<string>,
) {
    let mut callee = rt::room!(string);
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        add_string(
            callee.p(),
            {
                add_string_string_copy(
                    t_3.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                add_str_copy(t.p(), c"CodeStubAssembler(state_).".p(), name);
                                t.live()
                            },
                            c"<".p(),
                        );
                        t_2.live()
                    },
                    type_,
                );
                t_3.live()
            },
            c">".p(),
        );
    }
    let _callee = rt::guard(callee.p());
    rt::scoped!(string, reference = string::with_value(c"CodeStubAssembler::Reference{TNode<Object>::UncheckedCast(object), TNode<IntPtrT>::UncheckedCast(offset)}".p(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(
        string,
        place = string::with_value(c", compiler::Node* object, compiler::Node* offset".p(), rt::zeroed!(allocator<i8>))
    );
    let mut head = rt::room!(string);
    add_string_copy(head.p(), full_name, c"(compiler::CodeAssemblerState* state_".p());
    let _head = rt::guard(head.p());
    if eq_str(name, c"LoadReference".p()) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            add_string(
                ret,
                {
                    add_string_string_copy(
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
                                                            add_string_string_copy(
                                                                t_3.p(),
                                                                {
                                                                    add_string(
                                                                        t_2.p(),
                                                                        {
                                                                            *t.p().m() = string::with_value(
                                                                                *NODE.p(),
                                                                                rt::zeroed!(allocator<i8>),
                                                                            );
                                                                            t.live()
                                                                        },
                                                                        c" ".p(),
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                head.p(),
                                                            );
                                                            t_3.live()
                                                        },
                                                        place.p(),
                                                    );
                                                    t_8.live()
                                                },
                                                c") {\n  return ".p(),
                                            );
                                            t_7.live()
                                        },
                                        callee.p(),
                                    );
                                    t_6.live()
                                },
                                c"(".p(),
                            );
                            t_5.live()
                        },
                        reference.p(),
                    );
                    t_4.live()
                },
                c");\n}\n".p(),
            );
        }
        return;
    }
    if eq_str(name, c"StoreReference".p()) {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            add_string(
                ret,
                {
                    add_string_string_copy(
                        t_8.p(),
                        {
                            add_string(
                                t_7.p(),
                                {
                                    add_string_string_copy(
                                        t_6.p(),
                                        {
                                            add_string(
                                                t_5.p(),
                                                {
                                                    add_string_string_copy(
                                                        t_4.p(),
                                                        {
                                                            add_string(
                                                                t_3.p(),
                                                                {
                                                                    add_string_string_copy(
                                                                        t_2.p(),
                                                                        {
                                                                            add_str_copy(t.p(), c"void ".p(), head.p());
                                                                            t.live()
                                                                        },
                                                                        place.p(),
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                c", compiler::Node* value) {\n  ".p(),
                                                            );
                                                            t_3.live()
                                                        },
                                                        callee.p(),
                                                    );
                                                    t_4.live()
                                                },
                                                c"(".p(),
                                            );
                                            t_5.live()
                                        },
                                        reference.p(),
                                    );
                                    t_6.live()
                                },
                                c", TNode<".p(),
                            );
                            t_7.live()
                        },
                        type_,
                    );
                    t_8.live()
                },
                c">::UncheckedCast(value));\n}\n".p(),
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
        add_string(
            ret,
            {
                add_string_string_copy(
                    t_5.p(),
                    {
                        add_string(
                            t_4.p(),
                            {
                                add_string_string_copy(
                                    t_3.p(),
                                    {
                                        add_string(
                                            t_2.p(),
                                            {
                                                *t.p().m() = if eq_str(name, c"ClassHasMapConstant".p()) {
                                                    string::with_value(c"bool".p(), rt::zeroed!(allocator<i8>))
                                                } else {
                                                    string::with_value(*NODE.p(), rt::zeroed!(allocator<i8>))
                                                };
                                                t.live()
                                            },
                                            c" ".p(),
                                        );
                                        t_2.live()
                                    },
                                    head.p(),
                                );
                                t_3.live()
                            },
                            c") {\n  return ".p(),
                        );
                        t_4.live()
                    },
                    callee.p(),
                );
                t_5.live()
            },
            c"();\n}\n".p(),
        );
    }
}

pub unsafe fn constant_definition(ret: Ptr<string>, kind: ConstexprKind, name: Ptr<string>, cpp: Ptr<string>) {
    {
        rt::temp!(t, string);
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        add_string(
            ret,
            {
                add_string_string(
                    t_7.p(),
                    {
                        add_string(
                            t_2.p(),
                            {
                                add_string_string_copy(
                                    t_3.p(),
                                    {
                                        add_string(
                                            t_4.p(),
                                            {
                                                add_string(
                                                    t_5.p(),
                                                    {
                                                        *t.p().m() = string::with_value(
                                                            c"constexpr ".p(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    },
                                                    c_type(kind),
                                                );
                                                t_5.live()
                                            },
                                            c" ".p(),
                                        );
                                        t_4.live()
                                    },
                                    name,
                                );
                                t_3.live()
                            },
                            c" = ".p(),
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
            c";\n".p(),
        );
    }
}

/// Some constants are functions of the assembler.
pub unsafe fn constant_function(ret: Ptr<string>, kind: ConstexprKind, name: Ptr<string>, cpp: Ptr<string>) {
    {
        rt::temp!(t, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_5, string);
        rt::temp!(t_6, string);
        add_string(
            ret,
            {
                add_string_string(
                    t_6.p(),
                    {
                        add_string(t_2.p(), {
                    add_string_string_copy(t_3.p(), {
                        add_string(t_4.p(), {
                            *t.p().m() = string::with_value(c_type(kind), rt::zeroed!(allocator<i8>));
                            t.live()
                        }, c" ".p());
                        t_4.live()
                    }, name);
                    t_3.live()
                }, c"(compiler::CodeAssemblerState* state_) {\n  compiler::CodeAssembler ca_(state_);\n  return ".p());
                        t_2.live()
                    },
                    {
                        BorderSignature::to_rust(t_5.p(), kind, cpp);
                        t_5.live()
                    },
                );
                t_6.live()
            },
            c";\n}\n".p(),
        );
    }
}

/// The method of TorqueGeneratedExportedMacrosAssembler that V8's own code
/// calls.
pub unsafe fn write_exported_macro(cc: Ptr<ostream>, macro_: Ptr<TorqueMacro>) {
    let signature: Ptr<Signature> = macro_.signature();
    // `declared`: the Rust function, as C++ sees it.
    rt::scoped!(vector<string, allocator<string>>, declared = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_value(c"compiler::CodeAssemblerState*".p(), rt::zeroed!(allocator<i8>))]).0)));
    rt::scoped!(vector<string, allocator<string>>, parameters = vector::<string, allocator<string>>::new());
    rt::scoped!(vector<string, allocator<string>>, arguments = vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<string>::of(&rt::scoped([string::with_value(c"state_".p(), rt::zeroed!(allocator<i8>))]).0)));
    let mut i: usize = 0;
    while i < signature.types().size() {
        {
            let type_ = *signature.types().index(i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t, string);
                add_str(name.p(), c"p_".p(), {
                    to_string_usize(t.p().raw(), i);
                    t.live()
                });
            }
            let _name = rt::guard(name.p());
            if type_.dyn_is_constexpr() {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    parameters.push_back_move_3({
                        add_string_string_copy(
                            t_2.p(),
                            {
                                add_string(
                                    t_3.p(),
                                    {
                                        rt::ok!(type_.tagglified_cpp_type_name(t.p()));
                                        t.live()
                                    },
                                    c" ".p(),
                                );
                                t_3.live()
                            },
                            name.p(),
                        );
                        t_2.live()
                    });
                }
                declared.push_back_move_3(Ptr::to(
                    &mut rt::scoped(string::with_value(rt::ok!(c_type_type(type_)), rt::zeroed!(allocator<i8>))).0,
                ));
                {
                    rt::temp!(t, string);
                    arguments.push_back_move_3({
                        rt::ok!(BorderSignature::to_rust_type(t.p(), type_, name.p()));
                        t.live()
                    });
                }
            } else {
                let result: optional_2<Ptr<Type>> = rt::ok!(match_lazy(type_));
                if result.to_bool() {
                    rt::local!(type_name, string);
                    rt::ok!((*result.deref_mut()).get_generated_t_node_type_name(type_name));
                    let _type_name = rt::guard(type_name);
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        parameters.push_back_move_3({
                            add_string_string_copy(
                                t_3.p(),
                                {
                                    add_string(
                                        t_2.p(),
                                        {
                                            rt::ok!(type_.get_generated_type_name(t.p()));
                                            t.live()
                                        },
                                        c" ".p(),
                                    );
                                    t_2.live()
                                },
                                name.p(),
                            );
                            t_3.live()
                        });
                    }
                    declared.push_back_move_3(Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"const torque_runtime::LazyNode*".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ));
                    // It lives until the call is over.
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        rt::temp!(t_4, string);
                        arguments.push_back_move_3({
                            add_string(
                                t_4.p(),
                                {
                                    add_string_string_copy(
                                        t_3.p(),
                                        {
                                            add_string(
                                                t_2.p(),
                                                {
                                                    add_str_copy(
                                                        t.p(),
                                                        c"torque_runtime::LazyFunction<".p(),
                                                        type_name,
                                                    );
                                                    t.live()
                                                },
                                                c">(".p(),
                                            );
                                            t_2.live()
                                        },
                                        name.p(),
                                    );
                                    t_3.live()
                                },
                                c").get()".p(),
                            );
                            t_4.live()
                        });
                    }
                } else {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, string);
                        parameters.push_back_move_3({
                            add_string_string_copy(
                                t_3.p(),
                                {
                                    add_string(
                                        t_2.p(),
                                        {
                                            rt::ok!(type_.get_generated_type_name(t.p()));
                                            t.live()
                                        },
                                        c" ".p(),
                                    );
                                    t_2.live()
                                },
                                name.p(),
                            );
                            t_3.live()
                        });
                    }
                    {
                        rt::local!(range, vector<string, allocator<string>>);
                        rt::ok!(nodes_of(range, type_, name.p()));
                        let _range = rt::guard(range);
                        for node in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                            declared.push_back_move_3(Ptr::to(
                                &mut rt::scoped(string::with_value(*NODE.p(), rt::zeroed!(allocator<i8>))).0,
                            ));
                            arguments.push_back_copy_5(node);
                        }
                    }
                }
            }
        }
        i += 1;
    }
    for label in rt::each(signature.labels.begin().__i, signature.labels.end().__i) {
        let mut name = rt::room!(string);
        add_str_copy(name.p(), c"label_".p(), label.name.value.p());
        let _name = rt::guard(name.p());
        {
            rt::temp!(t, string);
            parameters.push_back_move_3({
                add_str_copy(t.p(), c"compiler::CodeAssemblerLabel* ".p(), name.p());
                t.live()
            });
        }
        declared.push_back_move_3(Ptr::to(
            &mut rt::scoped(string::with_value(c"compiler::CodeAssemblerLabel*".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        arguments.push_back_copy_5(name.p());
        let mut i: usize = 0;
        while i < label.types.size() {
            {
                let mut variable = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    add_string_string(
                        variable.p(),
                        {
                            add_string_copy(t.p(), name.p(), c"_parameter_".p());
                            t.live()
                        },
                        {
                            to_string_usize(t_2.p().raw(), i);
                            t_2.live()
                        },
                    );
                }
                let _variable = rt::guard(variable.p());
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    parameters.push_back_move_3({
                        add_string_string_copy(
                            t_4.p(),
                            {
                                add_string(
                                    t_3.p(),
                                    {
                                        add_str(t_2.p(), c"compiler::TypedCodeAssemblerVariable<".p(), {
                                            rt::ok!((*label.types.index(i)).get_generated_t_node_type_name(t.p()));
                                            t.live()
                                        });
                                        t_2.live()
                                    },
                                    c">* ".p(),
                                );
                                t_3.live()
                            },
                            variable.p(),
                        );
                        t_4.live()
                    });
                }
                declared.push_back_move_3(Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"compiler::CodeAssemblerVariable*".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ));
                arguments.push_back_copy_5(variable.p());
            }
            i += 1;
        }
    }
    let type_ = signature.return_type;
    rt::scoped!(string, rust_name = string::new_copy(macro_.external_name()));
    rt::scoped!(string, rust_type = string::with_value(c"void".p(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, return_type = string::with_value(c"void".p(), rt::zeroed!(allocator<i8>)));
    rt::scoped!(string, body = string::new());
    if type_.is_void_or_never() {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            body.assign_move({
                add_string(
                    t_5.p(),
                    {
                        add_string_string(
                            t_4.p(),
                            {
                                add_string(
                                    t_2.p(),
                                    {
                                        add_str_copy(t.p(), c"  torque_rust::".p(), rust_name.p());
                                        t.live()
                                    },
                                    c"(".p(),
                                );
                                t_2.live()
                            },
                            {
                                join(t_3.p(), arguments.p());
                                t_3.live()
                            },
                        );
                        t_4.live()
                    },
                    c");\n".p(),
                );
                t_5.live()
            });
        }
    } else if type_.dyn_is_constexpr() {
        rust_type.assign_str_2(rt::ok!(c_type_type(type_)));
        {
            rt::temp!(t, string);
            return_type.assign_move({
                rt::ok!(type_.tagglified_cpp_type_name(t.p()));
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
            body.assign_move({
                add_string(
                    t_8.p(),
                    {
                        add_str(t_7.p(), c"  return ".p(), {
                            rt::ok!(BorderSignature::from_rust(t_6.p(), type_, {
                                add_string(
                                    t_5.p(),
                                    {
                                        add_string_string(
                                            t_4.p(),
                                            {
                                                add_string(
                                                    t_2.p(),
                                                    {
                                                        add_str_copy(t.p(), c"torque_rust::".p(), rust_name.p());
                                                        t.live()
                                                    },
                                                    c"(".p(),
                                                );
                                                t_2.live()
                                            },
                                            {
                                                join(t_3.p(), arguments.p());
                                                t_3.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                    c")".p(),
                                );
                                t_5.live()
                            }));
                            t_6.live()
                        });
                        t_7.live()
                    },
                    c";\n".p(),
                );
                t_8.live()
            });
        }
    } else {
        {
            rt::temp!(t, string);
            return_type.assign_move({
                rt::ok!(type_.get_generated_type_name(t.p()));
                t.live()
            });
        }
        rt::local!(lowered, TypeVector);
        rt::ok!(lower_type(lowered, type_));
        let _lowered = rt::guard(lowered);
        if lowered.size() > 1 {
            rust_name.add_assign_2(c"_to".p());
            declared.push_back_move_3(Ptr::to(
                &mut rt::scoped(string::with_value(c"compiler::Node**".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            arguments.push_back_move_3(Ptr::to(
                &mut rt::scoped(string::with_value(c"nodes".p(), rt::zeroed!(allocator<i8>))).0,
            ));
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                body.assign_move({
                    add_string(
                        t_8.p(),
                        {
                            add_string_string(
                                t_7.p(),
                                {
                                    add_string(
                                        t_5.p(),
                                        {
                                            add_string_string_copy(
                                                t_4.p(),
                                                {
                                                    add_string(
                                                        t_3.p(),
                                                        {
                                                            add_str(t_2.p(), c"  compiler::Node* nodes[".p(), {
                                                                to_string_usize(t.p().raw(), lowered.size());
                                                                t.live()
                                                            });
                                                            t_2.live()
                                                        },
                                                        c"];\n  torque_rust::".p(),
                                                    );
                                                    t_3.live()
                                                },
                                                rust_name.p(),
                                            );
                                            t_4.live()
                                        },
                                        c"(".p(),
                                    );
                                    t_5.live()
                                },
                                {
                                    join(t_6.p(), arguments.p());
                                    t_6.live()
                                },
                            );
                            t_7.live()
                        },
                        c");\n".p(),
                    );
                    t_8.live()
                });
            }
            let mut next: usize = 0;
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                body.add_assign({
                    add_string(
                        t_3.p(),
                        {
                            add_str(t_2.p(), c"  return ".p(), {
                                rt::ok!(struct_of(t.p(), type_, next.p()));
                                t.live()
                            });
                            t_2.live()
                        },
                        c";\n".p(),
                    );
                    t_3.live()
                });
            }
        } else if type_.struct_supertype().to_bool() {
            rust_type.assign_str_2(*NODE.p());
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
                body.assign_move({
                    add_string(
                        t_8.p(),
                        {
                            add_string_string(
                                t_7.p(),
                                {
                                    add_string(
                                        t_5.p(),
                                        {
                                            add_string_string(
                                                t_4.p(),
                                                {
                                                    add_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(
                                                                t.p(),
                                                                c"  compiler::Node* nodes[] = {torque_rust::".p(),
                                                                rust_name.p(),
                                                            );
                                                            t.live()
                                                        },
                                                        c"(".p(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), arguments.p());
                                                    t_3.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c")};\n  return ".p(),
                                    );
                                    t_5.live()
                                },
                                {
                                    rt::ok!(struct_of(t_6.p(), type_, next.p()));
                                    t_6.live()
                                },
                            );
                            t_7.live()
                        },
                        c";\n".p(),
                    );
                    t_8.live()
                });
            }
        } else {
            rust_type.assign_str_2(*NODE.p());
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                rt::temp!(t_8, string);
                body.assign_move({
                    add_string(
                        t_8.p(),
                        {
                            add_str(t_7.p(), c"  return ".p(), {
                                rt::ok!(BorderSignature::typed(t_6.p(), type_, {
                                    add_string(
                                        t_5.p(),
                                        {
                                            add_string_string(
                                                t_4.p(),
                                                {
                                                    add_string(
                                                        t_2.p(),
                                                        {
                                                            add_str_copy(t.p(), c"torque_rust::".p(), rust_name.p());
                                                            t.live()
                                                        },
                                                        c"(".p(),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    join(t_3.p(), arguments.p());
                                                    t_3.live()
                                                },
                                            );
                                            t_4.live()
                                        },
                                        c")".p(),
                                    );
                                    t_5.live()
                                }));
                                t_6.live()
                            });
                            t_7.live()
                        },
                        c";\n".p(),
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
                                                                print_str(cc, c"namespace torque_rust {\n".p()),
                                                                rust_type.p(),
                                                            ),
                                                            c" ".p(),
                                                        ),
                                                        rust_name.p(),
                                                    ),
                                                    c"(".p(),
                                                ),
                                                {
                                                    join(t.p(), declared.p());
                                                    t.live()
                                                },
                                            ),
                                            c");\n}\n".p(),
                                        ),
                                        return_type.p(),
                                    ),
                                    c" TorqueGeneratedExportedMacrosAssembler::".p(),
                                ),
                                macro_.readable_name(),
                            ),
                            c"(".p(),
                        ),
                        {
                            join(t_2.p(), parameters.p());
                            t_2.live()
                        },
                    ),
                    c") {\n".p(),
                ),
                body.p(),
            ),
            c"}\n".p(),
        );
    }
}

impl RustBorder {
    // ---------------------------------------------------------------------------
    // Constexpr values.

    pub unsafe fn type_name(ret: Ptr<string>, type_: Ptr<Type>) {
        if !type_.dyn_is_constexpr() {
            *ret.m() = string::with_value(
                (if rt::ok!(match_lazy(type_)).to_bool() {
                    Ptr::new(rt::literal(b"Lazy\0"))
                } else {
                    Ptr::new(rt::literal(b"Node\0"))
                })
                .cast(),
                rt::zeroed!(allocator<i8>),
            );
            return;
        }
        match rt::ok!(kind_of(type_)) {
            ConstexprKind::Integer => {
                *ret.m() = string::with_value(c"isize".p(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Literal => {
                *ret.m() = string::with_value(c"i128".p(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Bool => {
                *ret.m() = string::with_value(c"bool".p(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::Float => {
                *ret.m() = string::with_value(c"f64".p(), rt::zeroed!(allocator<i8>));
            }
            ConstexprKind::String => {
                *ret.m() = string::with_value(c"Str".p(), rt::zeroed!(allocator<i8>));
            }
        }
    }

    /// Rust text for a constexpr value that is given as C++.
    pub unsafe fn constant(ret: Ptr<string>, type_: Ptr<Type>, cpp: Ptr<string>) {
        if eq_str(cpp, c"true".p()) || eq_str(cpp, c"false".p()) {
            *ret.m() = string::new_copy(cpp);
            return;
        }
        let kind: ConstexprKind = rt::ok!(kind_of(type_));
        if matches!(kind, ConstexprKind::Integer | ConstexprKind::Literal)
            && cpp.find_first_not_of(c"0123456789".p(), 0) == usize::MAX
        {
            *ret.m() = string::new_copy(cpp);
            return;
        }
        // Rust can't name a constant that points to a string, and C++ has no
        // constexpr IntegerLiteral.
        let is_function = matches!(kind, ConstexprKind::String | ConstexprKind::Literal)
            || cpp.find_str(c"ca_".p(), 0) != usize::MAX
            || cpp.find_str(c"state_".p(), 0) != usize::MAX;
        rt::local!(base_name, string);
        name_of_constant(base_name, cpp);
        let _base_name = rt::guard(base_name);
        rt::scoped!(string, name = string::new_copy(base_name));
        let border: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        let mut i: i32 = 2;
        loop {
            {
                let mut definition = rt::room!(string);
                if is_function {
                    constant_function(definition.p(), kind, name.p(), cpp);
                } else {
                    constant_definition(definition.p(), kind, name.p(), cpp);
                }
                let _definition = rt::guard(definition.p());
                let pair { first: it, second: is_new } =
                    (if is_function { border.functions.p() } else { border.constants.p() }).insert_string_basic_string(
                        Ptr::to(&mut rt::scoped(pair::with_u1_string_ref(name.p(), definition.p())).0),
                    );
                if is_new || crate::lib::string::eq(it.arrow().second.p(), definition.p()) {
                    break;
                }
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_2, string);
                    name.assign_move({
                        add_string_string(
                            t_2.p(),
                            {
                                add_string_copy(t_3.p(), base_name, c"_".p());
                                t_3.live()
                            },
                            {
                                to_string(t_4.p().raw(), i);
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
            add_string(
                ret,
                {
                    add_str_copy(t.p(), c"border::".p(), name.p());
                    t.live()
                },
                if is_function { c"(state_)".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
            );
        }
    }

    pub unsafe fn enumerator(ret: Ptr<string>, cpp: Ptr<string>) {
        rt::ok!(Self::constant(ret, rt::ok!(TypeOracle::get_const_int31_type()), cpp));
    }

    pub unsafe fn builtin_id(ret: Ptr<string>, name: Ptr<string>) { add_str_copy(ret, c"builtin::".p(), name); }

    pub unsafe fn literal(ret: Ptr<string>, value: Ptr<IntegerLiteral>) {
        {
            rt::temp!(t, string);
            add_str(ret, if value.is_negative() { c"-".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }, {
                to_string_usize(t.p().raw(), value.absolute_value());
                t.live()
            });
        }
    }

    pub unsafe fn literal_f64(ret: Ptr<string>, value: f64) {
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        print___iom_t5(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), setprecision(15 + 1))
            .shl_f64(value);
        s.str(ret);
        let _text = rt::guard(ret);
        if ret.find_first_of(c".e".p(), 0) == usize::MAX {
            ret.add_assign_2(c".0".p());
        }
        core::mem::forget(_text);
    }

    pub unsafe fn string_literal(ret: Ptr<string>, quoted: Ptr<string>) {
        {
            rt::temp!(t, string);
            add_string(
                ret,
                {
                    add_str_copy(t.p(), c"c".p(), quoted);
                    t.live()
                },
                c".as_ptr()".p(),
            );
        }
    }

    /// The C++ literal in the Rust one.
    pub unsafe fn quoted_string(ret: Ptr<string>, rust: Ptr<string>) {
        let begin: usize = rust.find_2(b'"' as i8, 0);
        let end: usize = rust.rfind_2(b'"' as i8, usize::MAX);
        check!(begin != usize::MAX && begin < end, c"begin != std::string::npos && begin < end");
        rust.substr(ret, begin, end.wrapping_sub(begin).wrapping_add(1));
    }

    pub unsafe fn convert(ret: Ptr<string>, to: Ptr<Type>, from: Ptr<Type>, rust: Ptr<string>) {
        let kind: ConstexprKind = rt::ok!(kind_of(to));
        if kind == rt::ok!(kind_of(from)) {
            *ret.m() = string::new_copy(rust);
            return;
        }
        match kind {
            ConstexprKind::Integer => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".p(), rust);
                        t.live()
                    },
                    c" as isize)".p(),
                );
            }
            ConstexprKind::Literal => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".p(), rust);
                        t.live()
                    },
                    c" as i128)".p(),
                );
            }
            ConstexprKind::Bool => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".p(), rust);
                        t.live()
                    },
                    c" != 0)".p(),
                );
            }
            ConstexprKind::Float => {
                rt::temp!(t, string);
                add_string(
                    ret,
                    {
                        add_str_copy(t.p(), c"(".p(), rust);
                        t.live()
                    },
                    c" as f64)".p(),
                );
            }
            ConstexprKind::String => {
                {
                    report_error_i8_3::<16, _, 13>(
                        Ptr::new(rt::literal(b"cannot convert \0")),
                        from,
                        Ptr::new(rt::literal(b" to a string\0")),
                    );
                    return rt::nothing();
                };
            }
        }
    }

    pub unsafe fn static_cast(ret: Ptr<string>, to: Ptr<Type>, from: Ptr<Type>, rust: Ptr<string>) {
        rt::local!(converted, string);
        rt::ok!(Self::convert(converted, to, from, rust));
        let _converted = rt::guard(converted);
        for at_1 in rt::each_in(STATIC_CAST_NARROW.p()) {
            let parts = at_1;
            let name = parts.first.p();
            let rust_name = parts.second.p();
            if {
                rt::temp!(t, string);
                eq(
                    *name,
                    ({
                        rt::ok!(to.dyn_get_constexpr_generated_type_name(t.p()));
                        t.live()
                    })
                    .to_basic_string_view(),
                )
            } {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    add_string(
                        ret,
                        {
                            add_string(
                                t_2.p(),
                                {
                                    add_string(
                                        t_3.p(),
                                        {
                                            add_str_copy(t.p(), c"(".p(), converted);
                                            t.live()
                                        },
                                        c" as ".p(),
                                    );
                                    t_3.live()
                                },
                                *rust_name,
                            );
                            t_2.live()
                        },
                        c" as isize)".p(),
                    );
                }
                return;
            }
        }
        *ret.m() = string::new_copy(converted);
    }
}

pub static STATIC_CAST_NARROW: rt::Const<[pair<string_view, Ptr<i8>>; 8]> = rt::Const::new([
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"int8_t"), second: Ptr::new(c"i8".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"uint8_t"), second: Ptr::new(c"u8".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"int16_t"), second: Ptr::new(c"i16".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"uint16_t"), second: Ptr::new(c"u16".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"char16_t"), second: Ptr::new(c"u16".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"int32_t"), second: Ptr::new(c"i32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"int31_t"), second: Ptr::new(c"i32".as_ptr()) },
    pair::<string_view, Ptr<i8>> { first: string_view::of(c"uint32_t"), second: Ptr::new(c"u32".as_ptr()) },
]);

// ---------------------------------------------------------------------------
// The border and the files.

/// Of several macros with one name, the one with the fewest parameters keeps it.
/// Others say how many they have, or if that isn't enough, of which types those
/// are that differ: `Allocate_2`, `IntPtrConstant_constexpr_int32`. So a new one
/// hardly ever changes another's name. Two declarations of the same macro are
/// one function.
pub unsafe fn name_overloads(
    name: Ptr<string>,
    macros: Ptr<vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>>,
    names: Ptr<MapStringBasicStringExternMacro>,
) {
    let mut types = NameOverloadsClosure_2 { _empty: 0 };
    let mut are_same = NameOverloadsClosure_5 { types: types.p() };
    let name_of = NameOverloadsClosure_6 { _empty: 0 };
    rt::scoped!(
        vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>,
        overloads = vector::<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>::new()
    );
    for mut macro_ in rt::values(macros.begin_mut().__i, macros.end_mut().__i) {
        if none_of_2::<_, Ptr<ExternMacro>, *const ExternMacro>(
            overloads.begin_mut(),
            overloads.end_mut(),
            NameOverloadsClosure_3 { are_same: are_same.p(), macro_: macro_.p() },
        ) {
            overloads.push_back_copy_4(macro_);
        }
    }
    stable_sort(overloads.begin_mut(), overloads.end_mut(), NameOverloadsClosure { types: types.p() });
    let first: Ptr<TypeVector> = types.call(*overloads.index_mut(0));
    rt::scoped!(UnorderedSetString, taken = UnorderedSetString::new());
    for overload in rt::values(overloads.begin_mut().__i, overloads.end_mut().__i) {
        let own: Ptr<TypeVector> = types.call(overload);
        rt::scoped!(string, other_types = string::new());
        rt::scoped!(string, all_types = string::new());
        let mut i: usize = 0;
        while i < own.size() {
            if i >= first.size() || *own.index(i) != *first.index(i) {
                {
                    rt::temp!(t, string);
                    other_types.add_assign({
                        rt::ok!(name_of.call(t.p(), *own.index(i)));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                all_types.add_assign({
                    rt::ok!(name_of.call(t.p(), *own.index(i)));
                    t.live()
                });
            }
            i += 1;
        }
        let is_only_one_of_its_size = count_if_ptr___wrap_iter(
            overloads.begin_mut(),
            overloads.end_mut(),
            NameOverloadsClosure_4 { types: types.p(), own },
        ) == 1;
        rt::scoped!(string, full_name = string::new());
        {
            rt::temp!(t, [string; 3]);
            let range: initializer_list<string> = {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                initializer_list::<string>::of(
                    ({
                        {
                            let a = t.p().cast::<string>();
                            if is_only_one_of_its_size && overload != *overloads.index_mut(0) {
                                add_str(a, c"_".p(), {
                                    to_string_usize(t_2.p().raw(), own.size());
                                    t_2.live()
                                });
                            } else {
                                *a.m() = string::new_copy(other_types.p());
                            }
                            let _part = rt::part(a);
                            *a.add(1).m() = string::new_copy(all_types.p());
                            let _part_2 = rt::part(a.add(1));
                            add_string_string(
                                a.add(2),
                                {
                                    add_string_copy(t_3.p(), all_types.p(), c"_to".p());
                                    t_3.live()
                                },
                                {
                                    rt::ok!(name_of.call(t_4.p(), overload.signature().return_type));
                                    t_4.live()
                                },
                            );
                        }
                        t.live()
                    })
                    .raw(),
                )
            };
            for what in rt::each(range.begin(), range.end()) {
                {
                    rt::temp!(t_2, string);
                    full_name.assign_move({
                        add(t_2.p(), name, what);
                        t_2.live()
                    });
                }
                if taken.insert_copy_3(full_name.p()).second {
                    break;
                }
            }
        }
        for macro_ in rt::values(macros.begin_mut().__i, macros.end_mut().__i) {
            if are_same.call(macro_, overload) {
                names.index_copy_4(macro_.p()).assign_str_str_2(full_name.p());
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_2 {
    pub _empty: u8,
}

impl NameOverloadsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, macro_: Ptr<ExternMacro>) -> Ptr<TypeVector> {
        macro_.signature().parameter_types.types.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_5 {
    pub types: Ptr<NameOverloadsClosure_2>,
}

impl NameOverloadsClosure_5 {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<ExternMacro>, b: Ptr<ExternMacro>) -> bool {
        crate::src::torque::copies::lib::vector::eq(self.types.call(a), self.types.call(b))
            && a.signature().return_type == b.signature().return_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_6 {
    pub _empty: u8,
}

impl NameOverloadsClosure_6 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<string>, type_: Ptr<Type>) {
        // Not every constexpr type has a simple name.
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_str(ret, c"_".p(), {
                name_for(t_2.p(), {
                    if type_.dyn_is_constexpr() {
                        rt::ok!(type_.to_string(t.p()));
                    } else {
                        rt::ok!(type_.simple_name(t.p()));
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
pub struct NameOverloadsClosure_3 {
    pub are_same: Ptr<NameOverloadsClosure_5>,
    pub macro_: Ptr<Ptr<ExternMacro>>,
}

impl NameOverloadsClosure_3 {
    #[inline]
    pub unsafe fn call(&self, it: Ptr<ExternMacro>) -> bool { self.are_same.call(it, *self.macro_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure {
    pub types: Ptr<NameOverloadsClosure_2>,
}

impl NameOverloadsClosure {
    #[inline]
    pub unsafe fn call(&self, a: Ptr<ExternMacro>, b: Ptr<ExternMacro>) -> bool {
        self.types.call(a).size() < self.types.call(b).size()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloadsClosure_4 {
    pub types: Ptr<NameOverloadsClosure_2>,
    pub own: Ptr<TypeVector>,
}

impl NameOverloadsClosure_4 {
    #[inline]
    pub unsafe fn call(&self, it: Ptr<ExternMacro>) -> bool { self.types.call(it).size() == self.own.size() }
}

impl RustBorder {
    /// Functions of the border.
    pub unsafe fn extern_macro_name(ret: Ptr<string>, macro_: Ptr<ExternMacro>) {
        let border: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        if border.extern_macro_names.empty() {
            rt::local!(overloads, MapExternMacro);
            overloads.construct();
            let _overloads = rt::guard(overloads);
            let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
            for declarable in rt::each(range.begin().__i, range.end().__i) {
                let it: Ptr<ExternMacro> = ExternMacro::dynamic_cast_mut(declarable.get());
                if !it.is_null() {
                    overloads.index_copy_string(it.external_name()).push_back_copy_4(it);
                }
            }
            let begin: MapIteratorExternMacro = overloads.begin_mut();
            let end: MapIteratorExternMacro = overloads.end_mut();
            while ne(begin, end) {
                let parts: Ptr<PairStringBasicStringExternMacro> = begin.deref();
                let name = parts.first.p();
                let macros = parts.second.p();
                rt::ok!(name_overloads(name, macros, border.extern_macro_names.p()));
                begin.inc();
            }
        }
        let name: Ptr<string> = border.extern_macro_names.at_value_extern_macro(macro_.p());
        if !border.functions.contains(name) {
            {
                rt::temp!(t, string);
                rt::ok!(extern_macro_function(t.p(), name, macro_));
                let a = t.live();
                border.functions.index_copy_string_basic_string(name).assign_move(a);
            }
        }
        *ret.m() = string::new_copy(name);
    }

    pub unsafe fn typed_function(ret: Ptr<string>, name: Ptr<string>, type_: Ptr<string>) {
        let mut full_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add_string_string(
                full_name.p(),
                {
                    add_string_copy(t.p(), name, c"_".p());
                    t.live()
                },
                {
                    name_for(t_2.p(), type_);
                    t_2.live()
                },
            );
        }
        let _full_name = rt::guard(full_name.p());
        {
            rt::temp!(t, string);
            typed_function_definition(t.p(), full_name.p(), name, type_);
            let a = t.live();
            ContextualVariable::<Self, Self>::get()
                .functions
                .index_copy_string_basic_string(full_name.p())
                .assign_move(a);
        }
        add_str_copy(ret, c"border::".p(), full_name.p());
    }
}

/// `src/builtins/array-at.tq` is `builtins/array_at.rs`, the module
/// `builtins::array_at`.
pub unsafe fn module_path(ret: Ptr<vector<string, allocator<string>>>, source: SourceId) {
    rt::local!(path, string);
    rt::ok!(SourceFileMap::path_from_v8_root_without_extension(path, source));
    let _path = rt::guard(path);
    if path.starts_with_str(c"src/".p()) {
        {
            rt::temp!(t, string);
            path.assign_move({
                path.substr(t.p(), 4, usize::MAX);
                t.live()
            });
        }
    }
    replace(path.begin_mut(), path.end_mut(), Ptr::to(&mut (b'-' as i8)), Ptr::to(&mut (b'_' as i8)));
    *ret.m() = vector::new();
    let _parts = rt::guard(ret);
    rt::local!(s, stringstream);
    s.construct_with_string_copy(path, ios_base::IN | ios_base::OUT);
    let _s = rt::guard(s);
    {
        rt::scoped!(string, part = string::new());
        while rt::virtual_base::<istream, ios>(rt::ok!(getline_with_dlm(s.cast(), part.p(), b'/' as i8)), -3).to_bool()
        {
            // The keywords of Rust that are no keywords of Torque.
            if MODULE_PATH_KEYWORDS_GUARD.begin() {
                {
                    rt::temp!(t, [string; 23]);
                    MODULE_PATH_KEYWORDS.start().construct_from_string(initializer_list::<string>::of(
                        ({
                            {
                                let a = t.p().cast::<string>();
                                *a.m() = string::with_value(c"async".p(), rt::zeroed!(allocator<i8>));

                                *a.add(1).m() = string::with_value(c"await".p(), rt::zeroed!(allocator<i8>));

                                *a.add(2).m() = string::with_value(c"crate".p(), rt::zeroed!(allocator<i8>));

                                *a.add(3).m() = string::with_value(c"dyn".p(), rt::zeroed!(allocator<i8>));

                                *a.add(4).m() = string::with_value(c"enum".p(), rt::zeroed!(allocator<i8>));

                                *a.add(5).m() = string::with_value(c"fn".p(), rt::zeroed!(allocator<i8>));

                                *a.add(6).m() = string::with_value(c"impl".p(), rt::zeroed!(allocator<i8>));

                                *a.add(7).m() = string::with_value(c"in".p(), rt::zeroed!(allocator<i8>));

                                *a.add(8).m() = string::with_value(c"loop".p(), rt::zeroed!(allocator<i8>));

                                *a.add(9).m() = string::with_value(c"match".p(), rt::zeroed!(allocator<i8>));

                                *a.add(10).m() = string::with_value(c"mod".p(), rt::zeroed!(allocator<i8>));

                                *a.add(11).m() = string::with_value(c"move".p(), rt::zeroed!(allocator<i8>));

                                *a.add(12).m() = string::with_value(c"mut".p(), rt::zeroed!(allocator<i8>));

                                *a.add(13).m() = string::with_value(c"pub".p(), rt::zeroed!(allocator<i8>));

                                *a.add(14).m() = string::with_value(c"ref".p(), rt::zeroed!(allocator<i8>));

                                *a.add(15).m() = string::with_value(c"self".p(), rt::zeroed!(allocator<i8>));

                                *a.add(16).m() = string::with_value(c"static".p(), rt::zeroed!(allocator<i8>));

                                *a.add(17).m() = string::with_value(c"struct".p(), rt::zeroed!(allocator<i8>));

                                *a.add(18).m() = string::with_value(c"super".p(), rt::zeroed!(allocator<i8>));

                                *a.add(19).m() = string::with_value(c"trait".p(), rt::zeroed!(allocator<i8>));

                                *a.add(20).m() = string::with_value(c"unsafe".p(), rt::zeroed!(allocator<i8>));

                                *a.add(21).m() = string::with_value(c"use".p(), rt::zeroed!(allocator<i8>));

                                *a.add(22).m() = string::with_value(c"where".p(), rt::zeroed!(allocator<i8>));
                            }
                            t.live()
                        })
                        .raw(),
                    ));
                }
                rt::at_exit!(MODULE_PATH_KEYWORDS.start());
                MODULE_PATH_KEYWORDS_GUARD.end();
            }
            {
                rt::temp!(t, string);
                ret.push_back_move_3({
                    if MODULE_PATH_KEYWORDS.p().contains_string(part.p()) {
                        add_string_copy(t.p(), part.p(), c"_".p());
                    } else {
                        *t.p().m() = string::new_copy(part.p());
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
    ret: Ptr<string>,
    parts: Ptr<vector<string, allocator<string>>>,
    count: usize,
    separator: Ptr<string>,
) {
    *ret.m() = string::new();
    let _text = rt::guard(ret);
    for i in 0..count {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            ret.add_assign({
                add::<i8, CharTraitsI8, BasicStringShortI8>(
                    t_2.p(),
                    {
                        *t.p().m() = if i != 0 {
                            string::new_copy(separator)
                        } else {
                            string::with_value(Ptr::new(rt::EMPTY.as_ptr()), rt::zeroed!(allocator<i8>))
                        };
                        t.live()
                    },
                    parts.index(i),
                );
                t_2.live()
            });
        }
    }
    core::mem::forget(_text);
}

impl RustBorder {
    /// The code for a .tq file.
    pub unsafe fn add_file(source: SourceId, code: Ptr<string>) {
        let border: Ptr<Self> = ContextualVariable::<Self, Self>::get();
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
            add_string_string_copy(
                t_3.p(),
                {
                    add_string(
                        t_2.p(),
                        {
                            add_str_copy(
                                t.p(),
                                c"// Written by Torque from ".p(),
                                SourceFileMap::path_from_v8_root(source),
                            );
                            t.live()
                        },
                        c".\nuse crate::torque_generated::*;\nuse crate::torque_runtime::*;\n\n".p(),
                    );
                    t_2.live()
                },
                code,
            );
            let a = t_3.live();
            border
                .files
                .index_string({
                    add_string(
                        t_5.p(),
                        {
                            joined(t_6.p(), path, path.size(), {
                                *t_4.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                                t_4.live()
                            });
                            t_6.live()
                        },
                        c".rs".p(),
                    );
                    t_5.live()
                })
                .assign_move(a);
        }
        // Its place in the tree of modules.
        let mut i: usize = path.size();
        while {
            let v = i;
            i = v.wrapping_sub(1);
            v
        } > 0
        {
            let parent: Ptr<string> = {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                border.files.index_string({
                    add_string(
                        t_3.p(),
                        {
                            joined(t_2.p(), path, i, {
                                *t.p().m() = string::with_value(c"/".p(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        },
                        if i != 0 { c"/mod.rs".p() } else { c"mod.rs".p() },
                    );
                    t_3.live()
                })
            };
            let mut declaration = rt::room!(string);
            {
                rt::temp!(t, string);
                add_string(
                    declaration.p(),
                    {
                        add_str_copy(t.p(), c"pub mod ".p(), path.index(i));
                        t.live()
                    },
                    c";\n".p(),
                );
            }
            let _declaration = rt::guard(declaration.p());
            if parent.find(declaration.p(), 0) != usize::MAX {
                break;
            }
            parent.add_assign(declaration.p());
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_5, string);
            add_string(
                t_4.p(),
                {
                    add_str(t_3.p(), c"pub use ".p(), {
                        joined(t_2.p(), path, path.size(), {
                            *t.p().m() = string::with_value(c"::".p(), rt::zeroed!(allocator<i8>));
                            t.live()
                        });
                        t_2.live()
                    });
                    t_3.live()
                },
                c"::*;\n".p(),
            );
            let a = t_4.live();
            border
                .files
                .index_string({
                    *t_5.p().m() = string::with_value(c"mod.rs".p(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                })
                .add_assign(a);
        }
        rt::scoped!(string, prefix = string::with_value(c"border::".p(), rt::zeroed!(allocator<i8>)));
        let mut at: usize = code.find(prefix.p(), 0);
        while at != usize::MAX {
            at = at.wrapping_add(prefix.size());
            let mut end = at;
            while isalnum(*code.index(end) as u8 as i32) != 0 || *code.index(end) as u8 == b'_' {
                end = end.wrapping_add(1);
            }
            {
                rt::temp!(t, string);
                border.used.insert_string({
                    code.substr(t.p(), at, end.wrapping_sub(at));
                    t.live()
                });
            }
            at = code.find(prefix.p(), at);
        }
    }
}

/// A list for a macro in port/modules/: it puts its lines behind those that it
/// is given, and calls the next macro with all of them.
pub unsafe fn write_rust_list(out: Ptr<ostream>, name: Ptr<string>, lines: Ptr<string>) {
    print_str(
        print_string(
            print_str(
                print_string(
                    print_str(
                        print_string(print_str(out, c"\nmacro_rules! ".p()), name),
                        c" {\n    ([$($next:tt)+] $($before:tt)*) => { $($next)+! { $($before)*\n".p(),
                    ),
                    lines,
                ),
                c"    } };\n}\npub(crate) use ".p(),
            ),
            name,
        ),
        c";\n".p(),
    );
}

/// The function of MachineType that gives it, as machine_type_string() in
/// implementation-visitor.cc and MachineTypeOf<> in tnode.h have it.
pub unsafe fn machine_type_name(ret: Ptr<string>, type_: Ptr<Type>) {
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_smi_type())) {
        *ret.m() = string::with_value(c"TaggedSigned".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_heap_object_type())) {
        *ret.m() = string::with_value(c"TaggedPointer".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if type_.dyn_is_subtype_of(rt::ok!(TypeOracle::get_tagged_type())) {
        *ret.m() = string::with_value(c"AnyTagged".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if MACHINE_TYPE_NAME_UNTAGGED_GUARD.begin() {
        {
            rt::temp!(t, [pair<string, string>; 17]);
            MACHINE_TYPE_NAME_UNTAGGED.start().construct(initializer_list::<pair<string, string>>::of(
                ({
                    {
                        let a = t.p().cast::<pair<string, string>>();
                        *a.m() = pair::<string, string>::with_u1_i8_i8::<6, 6>(
                            Ptr::new(rt::literal(b"BoolT\0")),
                            Ptr::new(rt::literal(b"Int32\0")),
                        );

                        *a.add(1).m() = pair::<string, string>::with_u1_i8_i8::<6, 5>(
                            Ptr::new(rt::literal(b"Int8T\0")),
                            Ptr::new(rt::literal(b"Int8\0")),
                        );

                        *a.add(2).m() = pair::<string, string>::with_u1_i8_i8::<7, 6>(
                            Ptr::new(rt::literal(b"Uint8T\0")),
                            Ptr::new(rt::literal(b"Uint8\0")),
                        );

                        *a.add(3).m() = pair::<string, string>::with_u1_i8_i8::<7, 6>(
                            Ptr::new(rt::literal(b"Int16T\0")),
                            Ptr::new(rt::literal(b"Int16\0")),
                        );

                        *a.add(4).m() = pair::<string, string>::with_u1_i8_i8::<8, 7>(
                            Ptr::new(rt::literal(b"Uint16T\0")),
                            Ptr::new(rt::literal(b"Uint16\0")),
                        );

                        *a.add(5).m() = pair::<string, string>::with_u1_i8_i8::<7, 6>(
                            Ptr::new(rt::literal(b"Int32T\0")),
                            Ptr::new(rt::literal(b"Int32\0")),
                        );

                        *a.add(6).m() = pair::<string, string>::with_u1_i8_i8::<8, 7>(
                            Ptr::new(rt::literal(b"Uint32T\0")),
                            Ptr::new(rt::literal(b"Uint32\0")),
                        );

                        *a.add(7).m() = pair::<string, string>::with_u1_i8_i8::<7, 6>(
                            Ptr::new(rt::literal(b"Int64T\0")),
                            Ptr::new(rt::literal(b"Int64\0")),
                        );

                        *a.add(8).m() = pair::<string, string>::with_u1_i8_i8::<8, 7>(
                            Ptr::new(rt::literal(b"Uint64T\0")),
                            Ptr::new(rt::literal(b"Uint64\0")),
                        );

                        *a.add(9).m() = pair::<string, string>::with_u1_i8_i8::<21, 6>(
                            Ptr::new(rt::literal(b"AdditiveSafeIntegerT\0")),
                            Ptr::new(rt::literal(b"Int64\0")),
                        );

                        *a.add(10).m() = pair::<string, string>::with_u1_i8_i8::<8, 7>(
                            Ptr::new(rt::literal(b"IntPtrT\0")),
                            Ptr::new(rt::literal(b"IntPtr\0")),
                        );

                        *a.add(11).m() = pair::<string, string>::with_u1_i8_i8::<9, 8>(
                            Ptr::new(rt::literal(b"UintPtrT\0")),
                            Ptr::new(rt::literal(b"UintPtr\0")),
                        );

                        *a.add(12).m() = pair::<string, string>::with_u1_i8_i8::<8, 8>(
                            Ptr::new(rt::literal(b"RawPtrT\0")),
                            Ptr::new(rt::literal(b"Pointer\0")),
                        );

                        *a.add(13).m() = pair::<string, string>::with_u1_i8_i8::<16, 7>(
                            Ptr::new(rt::literal(b"Float16RawBitsT\0")),
                            Ptr::new(rt::literal(b"Uint16\0")),
                        );

                        *a.add(14).m() = pair::<string, string>::with_u1_i8_i8::<9, 8>(
                            Ptr::new(rt::literal(b"Float32T\0")),
                            Ptr::new(rt::literal(b"Float32\0")),
                        );

                        *a.add(15).m() = pair::<string, string>::with_u1_i8_i8::<9, 8>(
                            Ptr::new(rt::literal(b"Float64T\0")),
                            Ptr::new(rt::literal(b"Float64\0")),
                        );

                        *a.add(16).m() = pair::<string, string>::with_u1_i8_i8::<9, 8>(
                            Ptr::new(rt::literal(b"Simd128T\0")),
                            Ptr::new(rt::literal(b"Simd128\0")),
                        );
                    }
                    t.live()
                })
                .raw(),
            ));
        }
        rt::at_exit!(MACHINE_TYPE_NAME_UNTAGGED.start());
        MACHINE_TYPE_NAME_UNTAGGED_GUARD.end();
    }
    let it: __hash_map_const_iterator<__hash_const_iterator<Ptr<HashNodeStringBasicStringString>>> = {
        rt::temp!(t, string);
        MACHINE_TYPE_NAME_UNTAGGED.p().find_4({
            rt::ok!(type_.get_generated_t_node_type_name(t.p()));
            t.live()
        })
    };
    if eq_hash_const_iterator(it, MACHINE_TYPE_NAME_UNTAGGED.p().end()) {
        {
            report_error_with_2_args::<[i8; 48], _>(
                Ptr::new(rt::literal(b"no MachineType in Rust for a parameter of type \0")),
                type_,
            );
            return rt::nothing();
        };
    }
    *ret.m() = string::new_copy(it.arrow().second.p());
}

pub static MACHINE_TYPE_NAME_UNTAGGED: rt::Late<UnorderedMapStringBasicStringString> = rt::Late::zeroed();

pub static MACHINE_TYPE_NAME_UNTAGGED_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// What Torque adds to the lists of all builtins and all descriptors, like
/// builtin-definitions.h.
pub unsafe fn builtin_lists(ret: Ptr<string>) {
    rt::local!(builtins, stringstream);
    builtins.construct();
    let _builtins = rt::guard(builtins);
    rt::local!(descriptors, stringstream);
    descriptors.construct();
    let _descriptors = rt::guard(descriptors);
    let mut line = rt::room!(string);
    add_string(
        line.p(),
        Ptr::to(&mut rt::scoped(string::with_value(*INDENT.p(), rt::zeroed!(allocator<i8>))).0),
        *INDENT.p(),
    );
    let _k_line = rt::guard(line.p());
    let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
    for declarable in rt::each(range.begin().__i, range.end().__i) {
        let builtin: Ptr<Builtin> = Builtin::dynamic_cast(declarable.get());
        if builtin.is_null() || builtin.is_external() {
            continue;
        }
        let name: Ptr<string> = builtin.external_name();
        print_str(
            print_string(
                print_str(
                    print_string(builtins.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), line.p()),
                    (if builtin.is_stub() {
                        Ptr::new(rt::literal(b"TFC(\0"))
                    } else {
                        Ptr::new(rt::literal(b"TFJ(\0"))
                    })
                    .cast(),
                ),
                name,
            ),
            c", ".p(),
        );
        if builtin.is_stub() {
            print_string(builtins.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), name);
            print_string(
                print_string(descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), line.p()),
                name,
            );
            if !builtin.has_custom_interface_descriptor() {
                let signature: Ptr<Signature> = builtin.signature();
                let has_context: bool = rt::ok!(signature.has_context_parameter());
                rt::local!(results, TypeVector);
                rt::ok!(lower_type(results, signature.return_type));
                let _results = rt::guard(results);
                print_str(
                    print_str(
                        print_str(
                            print_str(descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"(".p())
                                .shl_usize(results.size()),
                            c", ".p(),
                        ),
                        if has_context { c"true".p() } else { c"false".p() },
                    ),
                    c",".p(),
                );
                {
                    for type_ in rt::values(results.begin().__i, results.end().__i) {
                        {
                            rt::temp!(t, string);
                            print_string(
                                print_str(
                                    descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c" ".p(),
                                ),
                                {
                                    rt::ok!(machine_type_name(t.p(), type_));
                                    t.live()
                                },
                            );
                        }
                    }
                }
                let parameters = signature.parameter_types.types.p();
                {
                    let mut i = if has_context { 1i32 } else { 0i32 } as usize;
                    while i < parameters.size() {
                        {
                            rt::temp!(t, string);
                            print_string(
                                print_str(
                                    descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                    c" ".p(),
                                ),
                                {
                                    rt::ok!(machine_type_name(t.p(), *parameters.index(i)));
                                    t.live()
                                },
                            );
                        }
                        i += 1;
                    }
                }
                print_str(descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")".p());
            }
            print_str(descriptors.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n".p());
        } else if builtin.is_var_args_java_script() {
            print_str(
                builtins.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"kDontAdaptArgumentsSentinel".p(),
            );
        } else {
            print_str(
                print_str(
                    builtins.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                    c"JSParameterCount(".p(),
                )
                .shl_usize(builtin.signature().explicit_count()),
                c")".p(),
            );
        }
        print_str(builtins.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c")\n".p());
    }
    rt::local!(out, stringstream);
    out.construct();
    let _out = rt::guard(out);
    print_str(out.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"//! The builtins that are written in Torque, and the descriptors of those that JavaScript\n//! can't call. Written by Torque.\n".p());
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        write_rust_list(
            out.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            {
                *t.p().m() = string::with_value(c"torque_list".p(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                builtins.str(t_2.p());
                t_2.live()
            },
        );
    }
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        write_rust_list(
            out.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            {
                *t.p().m() = string::with_value(c"torque_descriptor_list".p(), rt::zeroed!(allocator<i8>));
                t.live()
            },
            {
                descriptors.str(t_2.p());
                t_2.live()
            },
        );
    }
    out.str(ret);
}

impl RustBorder {
    /// All files to write, by name.
    pub unsafe fn files(ret: Ptr<MapStringBasicStringString>) {
        let border: Ptr<Self> = ContextualVariable::<Self, Self>::get();
        rt::local!(h, stringstream);
        h.construct();
        let _h = rt::guard(h);
        rt::local!(cc, stringstream);
        cc.construct();
        let _cc = rt::guard(cc);
        print_str(
            h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
            c"// The constants of V8 that Torque's Rust code names, and the functions that it calls.\n".p(),
        );
        {
            rt::local!(include_guard, IncludeGuardScope);
            include_guard.construct(
                h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut rt::scoped(string::with_value(c"torque-border.h".p(), rt::zeroed!(allocator<i8>))).0),
            );
            let _include_guard = rt::guard(include_guard);
            {
                let range: Ptr<SetCppInclude> = GlobalContext::cpp_includes();
                let begin: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.begin();
                let end: __tree_const_iterator<CppInclude, Ptr<__tree_node<CppInclude, CppInclude>>> = range.end();
                while ne_tree_const_iterator(begin, end) {
                    let include: Ptr<CppInclude> = begin.deref();
                    if include.csa_selected() {
                        {
                            rt::temp!(t, string);
                            print_str(
                                print_string(
                                    print_str(
                                        h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"#include ".p(),
                                    ),
                                    {
                                        string_literal_quote(t.p(), include.include_path.p());
                                        t.live()
                                    },
                                ),
                                c"\n".p(),
                            );
                        }
                    }
                    begin.inc();
                }
            }
            print_str(h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"#include \"src/builtins/torque-runtime.h\"\n#include \"src/codegen/code-stub-assembler-inl.h\"\n#include \"torque-generated/csa-types.h\"\n#include \"torque-generated/exported-macros-assembler.h\"\n\n".p());
            rt::local!(namespaces, NamespaceScope);
            namespaces.construct(
                h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"torque_border".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let begin: MapIteratorStringConst = border.constants.begin_mut_3();
            let end: MapIteratorStringConst = border.constants.end_mut_2();
            while ne(begin, end) {
                let parts: Ptr<pair<string, string>> = begin.deref();
                let name = parts.first.p();
                let definition = parts.second.p();
                if border.used.contains_string(name) {
                    print_string(h.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), definition);
                }
                begin.inc();
            }
        }
        print_str(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"// The functions of V8 that Torque's Rust code calls.\n#include \"torque_generated/torque-border.h\"\n\n#include \"src/builtins/builtins.h\"\n\n".p());
        {
            rt::local!(namespaces, NamespaceScope);
            namespaces.construct(
                cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"torque_border".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let begin: MapIteratorStringConst = border.functions.begin_mut_3();
            let end: MapIteratorStringConst = border.functions.end_mut_2();
            while ne(begin, end) {
                let parts: Ptr<pair<string, string>> = begin.deref();
                let name = parts.first.p();
                let definition = parts.second.p();
                if border.used.contains_string(name) {
                    print_string(cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), definition);
                }
                begin.inc();
            }
        }
        {
            rt::local!(namespaces, NamespaceScope);
            namespaces.construct(
                cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                initializer_list::<string>::of(
                    &rt::scoped([
                        string::with_value(c"v8".p(), rt::zeroed!(allocator<i8>)),
                        string::with_value(c"internal".p(), rt::zeroed!(allocator<i8>)),
                    ])
                    .0,
                ),
            );
            let _namespaces = rt::guard(namespaces);
            let range: Ptr<VectorDeclarable> = GlobalContext::all_declarables();
            for declarable in rt::each(range.begin().__i, range.end().__i) {
                let macro_: Ptr<TorqueMacro> = TorqueMacro::dynamic_cast_mut(declarable.get());
                if !macro_.is_null() && macro_.is_exported_to_csa() {
                    rt::local!(position_activator, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                    position_activator.construct(Ptr::to(&mut macro_.position()));
                    let _position_activator = rt::guard(position_activator);
                    rt::ok!(write_exported_macro(
                        cc.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        macro_
                    ));
                }
            }
        }
        ret.construct_copy_string(border.files.p());
        let _files = rt::guard(ret);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::ok!(builtin_lists(t.p()));
            let a = t.live();
            ret.index_string({
                *t_2.p().m() = string::with_value(c"torque_builtins.rs".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(a);
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            h.str(t.p());
            let a = t.live();
            ret.index_string({
                *t_2.p().m() = string::with_value(c"torque-border.h".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(a);
        }
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            cc.str(t.p());
            let a = t.live();
            ret.index_string({
                *t_2.p().m() = string::with_value(c"torque-border.cc".p(), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
            .assign_move(a);
        }
        core::mem::forget(_files);
    }
}
