// From src/torque/rust-generator.cc, src/torque/rust-generator.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_string;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream};
use crate::lib::__utility::pair::{pair_36a0, pair_const_string_string, pair_string_string};
use crate::lib::__vector::vector::{vector_pair_string_string, vector_string};
use crate::lib::ctype::{isalnum, isdigit};
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string};
use crate::lib::iomanip::__Cr_setprecision_i32_5d1db;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8_i8, istream};
use crate::lib::map::{__map_iterator_5ad6, map_string_string};
use crate::lib::set::set_string;
use crate::lib::sstream::stringstream;
use crate::lib::string::{
    op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
    op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::unordered_map_string_string;
use crate::lib::unordered_set::unordered_set_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__algorithm::count_if::count_if_151f;
use crate::src::torque::copies::lib::__algorithm::none_of::none_of_da6b;
use crate::src::torque::copies::lib::__algorithm::replace::replace___wrap_iter_i8_ptr_i8;
use crate::src::torque::copies::lib::__algorithm::reverse::reverse___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__algorithm::stable_sort::stable_sort_c919;
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_97f9, op_ne_a143, reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    reverse_iterator___wrap_iter_const_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Block_ptr_ptr, op_eq___wrap_iter_const_Block_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Block_ptr, optional_DefinitionLocation, optional_Kind, optional_Stack_string,
    optional_const_StructType_ptr, optional_const_Type_ptr,
};
use crate::src::torque::copies::lib::__tree::{
    __tree_const_iterator_CppInclude_d6fb, op_ne___tree_const_iterator_CppInclude_d6fb_ref,
};
use crate::src::torque::copies::lib::__utility::pair::{
    get_0_5a54, get_0_const_string_9f06, get_0_const_string_string, get_0_string_view_const_i8_ptr, get_1_ce82,
    get_1_const_string_8d76, get_1_const_string_string, get_1_string_view_const_i8_ptr, pair_const_string_7ce9,
    pair_string_view_const_i8_ptr,
};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::{
    LabelDeclarationVector, vector_Block_ptr, vector_Field, vector_Identifier_ptr, vector_Instruction,
    vector_const_ExternMacro_ptr, vector_const_Type_ptr, vector_unique_ptr_Declarable, vector_vector_string,
};
use crate::src::torque::copies::lib::initializer_list::{
    initializer_list_pair_const_string_string, initializer_list_pair_string_string,
};
use crate::src::torque::copies::lib::iomanip::op_shl_i8_char_traits_i8;
use crate::src::torque::copies::lib::map::{
    __map_iterator_f29f, map_const_ExternMacro_ptr_string, map_string_a747, op_ne___map_iterator_5ad6_ref,
    op_ne___map_iterator_f29f_ref,
};
use crate::src::torque::copies::lib::set::set_CppInclude;
use crate::src::torque::copies::lib::string_view::op_eq_i8_char_traits_i8_1;
use crate::src::torque::copies::lib::unordered_map::{
    __hash_map_const_iterator_a900, op_eq___hash_map_const_iterator_a900_ref,
};
use crate::src::torque::copies::src::base::contextual::{
    ContextualVariable_RustBorder_RustBorder, ContextualVariable_e4cb_Scope,
};
use crate::src::torque::copies::src::base::iterator::{Reversed_const_vector_const_Type_ptr, Reversed_const_vector_string};
use crate::src::torque::declarable::{
    Builtin, Callable, Declarable, ExternMacro, Macro, NamespaceConstant, TorqueMacro, Value,
};
use crate::src::torque::global_context::{CppInclude, GlobalContext, TargetArchitecture};
use crate::src::torque::instructions::{
    AbortInstruction, BranchInstruction, CallBuiltinInstruction, CallBuiltinPointerInstruction,
    CallCsaMacroAndBranchInstruction, CallCsaMacroInstruction, CallIntrinsicInstruction, CallRuntimeInstruction,
    ConstexprBranchInstruction, DefinitionLocation, GotoExternalInstruction, GotoInstruction, LoadBitFieldInstruction,
    LoadReferenceInstruction, MakeLazyNodeInstruction, NamespaceConstantInstruction, PrintErrorInstruction,
    PushBuiltinPointerInstruction, PushUninitializedInstruction, ReturnInstruction, StoreBitFieldInstruction,
    StoreReferenceInstruction, UnsafeCastInstruction, abort_instruction_kind,
};
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_code_generator::{TorqueCodeGenerator, TorqueCodeGenerator_TYPE_INFO};
use crate::src::torque::type_oracle::TypeOracle;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, IsPointerSizeIntegralType, LowerType, LoweredSlotCount,
    Signature, Type, TypeBase, Type_vtable, VisitResult,
};
use crate::src::torque::utils::{
    BottomOffset, CamelifyString, IncludeGuardScope, NamespaceScope,
    PrintCommaSeparatedList_Lambda_vector_pair_string_string, PrintCommaSeparatedList_Lambda_vector_string,
    PrintCommaSeparatedList_vector_string, ReportError_i8_array_ref_53c1, ReportError_string, Stack_DefinitionLocation,
    Stack_const_Type_ptr, Stack_string, StringLiteralQuote,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_23373,
    torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_29a04,
};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_usize};

pub static kIndent: rt::Const<*const i8> = rt::Const::new(c"    ".as_ptr());

pub unsafe fn Join(ret: *mut string, items: *const vector_string) {
    rt::large!(s, stringstream);
    stringstream::ctor(s);
    let _s = rt::guard(s);
    PrintCommaSeparatedList_vector_string((s as *mut u8).add(16) as *mut ostream, items);
    stringstream::str__const(ret, s);
}

// The kinds of constexpr values in Rust.
pub type ConstexprKind = i32;
pub mod constexpr_kind {
    pub const kInteger: i32 = 0;
    pub const kLiteral: i32 = 1;
    pub const kBool: i32 = 2;
    pub const kFloat: i32 = 3;
    pub const kString: i32 = 4;
}

pub unsafe fn KindOf(type_: *const Type) -> ConstexprKind {
    let mut name = rt::room!(string);
    rt::ok!(((**(type_ as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(&raw mut name, type_));
    let _name = rt::guard(&raw mut name);
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"bool".as_ptr()) {
        return constexpr_kind::kBool;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"IntegerLiteral".as_ptr()) {
        return constexpr_kind::kLiteral;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"double".as_ptr())
        || op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"float".as_ptr())
    {
        return constexpr_kind::kFloat;
    }
    if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"const char*".as_ptr()) {
        return constexpr_kind::kString;
    }
    constexpr_kind::kInteger
}

pub unsafe fn MatchLazy(type_: *const Type) -> optional_const_Type_ptr {
    Type::MatchUnaryGeneric(type_, rt::ok!(TypeOracle::GetLazyGeneric()))
}

// The parts of `A, B<C, D>`.
pub unsafe fn SplitTypes(ret: *mut vector_string, list: *const string) {
    vector_string::__Cr_ctor_usize_18c1d(ret, 1);
    let _parts = rt::guard(ret);
    let mut depth: i32 = 0;
    for c in rt::values(string::begin_const(list).__i_, string::end_const(list).__i_) {
        if c as u8 == b'<' {
            depth = depth.wrapping_add(1);
        }
        if c as u8 == b'>' {
            depth = depth.wrapping_sub(1);
        }
        if c as u8 == b',' && depth == 0 {
            vector_string::__Cr_emplace_back_1084_c1e1a(ret);
        } else if c as u8 != b' ' || !string::empty(vector_string::__Cr_back_1f0c5(ret)) {
            string::op_add_assign(vector_string::__Cr_back_1f0c5(ret), c);
        }
    }
    _parts.forget();
}

// C++'s PhiMachineRepresentationOf<T>, without the `k`.
pub unsafe fn RepresentationOf_string_ref(ret: *mut string, type_: *const string) {
    if string::starts_with(type_, c"Weak<".as_ptr()) {
        string::ctor_0(ret, c"Tagged".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if string::starts_with(type_, c"Union<".as_ptr()) {
        {
            let mut range_1 = rt::room!(vector_string);
            {
                rt::temp!(t_1, string);
                SplitTypes(&raw mut range_1, {
                    string::substr(t_1.p(), type_, 6, string::size(type_).wrapping_sub(7));
                    t_1.live()
                });
            }
            let ___range4 = rt::guard(&raw mut range_1);
            for part in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut range_1).__i_,
                vector_string::__Cr_end_98c2f(&raw mut range_1).__i_,
            ) {
                if {
                    rt::temp!(t_2, string);
                    !op_eq_i8_char_traits_i8_allocator_i8(
                        {
                            RepresentationOf_string_ref(t_2.p(), part);
                            t_2.live()
                        },
                        c"TaggedPointer".as_ptr(),
                    )
                } {
                    string::ctor_0(ret, c"Tagged".as_ptr(), rt::zeroed!(allocator_i8));
                    return;
                }
            }
        }
        string::ctor_0(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    for at_2 in rt::each_in(RepresentationOf_kRepresentations.p()) {
        let parts: *const pair_string_view_const_i8_ptr = at_2;
        let name: *const string_view = get_0_string_view_const_i8_ptr(parts);
        let representation: *const *const i8 = get_1_string_view_const_i8_ptr(parts);
        if op_eq_i8_char_traits_i8_1(*name, string::to_string_view(type_)) {
            string::ctor_0(ret, *representation, rt::zeroed!(allocator_i8));
            return;
        }
    }
    // All others are heap objects.
    string::ctor_0(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator_i8));
}

pub static RepresentationOf_kRepresentations: rt::Const<[pair_string_view_const_i8_ptr; 31]> = rt::Const::new([
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"BInt".as_ptr(), __size_: 4 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"BoolT".as_ptr(), __size_: 5 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"BuiltinPtr".as_ptr(), __size_: 10 },
        second: c"TaggedSigned".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"CppHeapPointerT".as_ptr(), __size_: 15 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"ExternalPointerT".as_ptr(), __size_: 16 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Float16RawBitsT".as_ptr(), __size_: 15 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Float32T".as_ptr(), __size_: 8 },
        second: c"Float32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Float64T".as_ptr(), __size_: 8 },
        second: c"Float64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"I8x16T".as_ptr(), __size_: 6 },
        second: c"Simd128".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Int16T".as_ptr(), __size_: 6 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Int32T".as_ptr(), __size_: 6 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Int64T".as_ptr(), __size_: 6 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Int8T".as_ptr(), __size_: 5 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"IntPtrT".as_ptr(), __size_: 7 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"JSAny".as_ptr(), __size_: 5 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"JSDispatchHandleT".as_ptr(), __size_: 17 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"JSPrimitive".as_ptr(), __size_: 11 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"MaybeObject".as_ptr(), __size_: 11 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Number".as_ptr(), __size_: 6 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Numeric".as_ptr(), __size_: 7 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Object".as_ptr(), __size_: 6 },
        second: c"Tagged".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"RawPtrT".as_ptr(), __size_: 7 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Simd128T".as_ptr(), __size_: 8 },
        second: c"Simd128".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Smi".as_ptr(), __size_: 3 },
        second: c"TaggedSigned".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"TaggedIndex".as_ptr(), __size_: 11 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"TrustedPointerT".as_ptr(), __size_: 15 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Uint16T".as_ptr(), __size_: 7 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Uint32T".as_ptr(), __size_: 7 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Uint64T".as_ptr(), __size_: 7 },
        second: c"Word64".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"Uint8T".as_ptr(), __size_: 6 },
        second: c"Word32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"UintPtrT".as_ptr(), __size_: 8 },
        second: c"Word64".as_ptr(),
    },
]);

pub unsafe fn RepresentationOf(ret: *mut string, type_: *const Type) {
    {
        rt::temp!(t_1, string);
        RepresentationOf_string_ref(ret, {
            rt::ok!(Type::GetGeneratedTNodeTypeName(t_1.p(), type_));
            t_1.live()
        });
    }
}

pub unsafe fn Phi(ret: *mut string, representation: *const string, node: *const string) {
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"phi(Rep::".as_ptr(), representation);
                                t_3.live()
                            },
                            c", &raw mut ".as_ptr(),
                        );
                        t_2.live()
                    },
                    node,
                );
                t_1.live()
            },
            c")".as_ptr(),
        );
    }
}

// A name from the text of a C++ expression or type.
pub unsafe fn NameFor(ret: *mut string, cpp: *const string) {
    string::ctor(ret);
    let _name = rt::guard(ret);
    for c in rt::values(string::begin_const(cpp).__i_, string::end_const(cpp).__i_) {
        if isalnum(c as u8 as i32) != 0 || c as u8 == b'_' {
            string::op_add_assign(ret, c);
        } else if c as u8 == b'-' {
            string::op_add_assign_i8_ptr(ret, c"minus_".as_ptr());
        } else if !string::empty(ret) && *string::back(ret) as u8 != b'_' {
            string::op_add_assign(ret, b'_' as i8);
        }
    }
    while !string::empty(ret) && *string::back(ret) as u8 == b'_' {
        string::pop_back(ret);
    }
    _name.forget();
}

// The nodes of a parameter `name`, which has a name for each field if it is a
// struct.
pub unsafe fn FieldNames(ret: *mut vector_string, type_: *const Type, name: *const string) {
    let mut struct_type = Type::StructSupertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t_1, [string; 1]);
            vector_string::__Cr_ctor_initializer_list_string_bb016(
                ret,
                initializer_list_string {
                    __begin_: {
                        let a_2 = t_1.p() as *mut string;
                        string::__Cr_ctor_string_ref_366d5(a_2, name);
                        t_1.live()
                    } as *const string,
                    __size_: 1,
                },
            );
        }
        return;
    }
    *ret = vector_string::__Cr_new_47bef();
    let _names = rt::guard(ret);
    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
    ));
    for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
        {
            let mut range_2 = rt::room!(vector_string);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::ok!(FieldNames(&raw mut range_2, (*field).name_and_type.type_, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_4.p(), name, c"_".as_ptr());
                            t_4.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_3.live()
                }));
            }
            let ___range4 = rt::guard(&raw mut range_2);
            for it in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut range_2).__i_,
                vector_string::__Cr_end_98c2f(&raw mut range_2).__i_,
            ) {
                vector_string::__Cr_push_back_string_ref_dcb97(ret, it);
            }
        }
    }
    _names.forget();
}

pub unsafe fn ParametersOf(
    ret: *mut vector_pair_string_string,
    signature: *const Signature,
    parameter_names: *const vector_Identifier_ptr,
) {
    {
        rt::temp!(t_1, [pair_string_string; 1]);
        vector_pair_string_string::__Cr_ctor_initializer_list_pair_string_string_d0e42(
            ret,
            initializer_list_pair_string_string {
                __begin_: {
                    let a_2 = t_1.p() as *mut pair_string_string;
                    pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_fde24(
                        a_2,
                        c"state_".as_ptr() as *const [i8; 7],
                        c"*mut CodeAssemblerState".as_ptr() as *const [i8; 24],
                    );
                    t_1.live()
                } as *const pair_string_string,
                __size_: 1,
            },
        );
    }
    let _parameters = rt::guard(ret);
    let mut i: usize = 0;
    while i < vector_const_Type_ptr::size(Signature::types(signature)) {
        {
            let type_ = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t_3, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c"p_".as_ptr(), {
                    if i < vector_Identifier_ptr::size(parameter_names) {
                        string::__Cr_ctor_string_ref_366d5(
                            t_3.p(),
                            &raw const (**vector_Identifier_ptr::op_index_const(parameter_names, i)).value,
                        );
                    } else {
                        to_string_usize(t_3.p(), i);
                    }
                    t_3.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            {
                let mut range_1 = rt::room!(vector_string);
                rt::ok!(FieldNames(&raw mut range_1, type_, &raw const name));
                let ___range4 = rt::guard(&raw mut range_1);
                for it in rt::each(
                    vector_string::__Cr_begin_723fd(&raw mut range_1).__i_,
                    vector_string::__Cr_end_98c2f(&raw mut range_1).__i_,
                ) {
                    {
                        rt::temp!(t_5, string);
                        rt::temp!(t_4, pair_string_string);
                        vector_pair_string_string::__Cr_push_back_pair_string_string_ref_d95cd(ret, {
                            pair_string_string::__Cr_ctor_string_string_0_string_ref_string_ref_155_5b61c(
                                t_4.p(),
                                it,
                                {
                                    rt::ok!(RustBorder::TypeName(t_5.p(), type_));
                                    t_5.live()
                                },
                            );
                            t_4.live()
                        });
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    for label in rt::each(
        LabelDeclarationVector::begin(&raw const (*signature).labels).__i_,
        LabelDeclarationVector::end_const(&raw const (*signature).labels).__i_,
    ) {
        let mut name = rt::room!(string);
        op_add_i8_char_traits_i8_allocator_i8(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name_2 = rt::guard(&raw mut name);
        {
            rt::temp!(t_6, pair_string_string);
            vector_pair_string_string::__Cr_push_back_pair_string_string_ref_d95cd(ret, {
                pair_string_string::ctor_string_ref_i8_array_ref_0(
                    t_6.p(),
                    &raw const name,
                    c"*mut CodeAssemblerLabel".as_ptr() as *const [i8; 24],
                );
                t_6.live()
            });
        }
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(&raw const (*label).types) {
            {
                rt::temp!(t_9, string);
                rt::temp!(t_10, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, pair_string_string);
                vector_pair_string_string::__Cr_push_back_pair_string_string_ref_d95cd(ret, {
                    pair_string_string::ctor_string_i8_array_ref_0(
                        t_7.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_8.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                        t_9.p(),
                                        &raw const name,
                                        c"_parameter_".as_ptr(),
                                    );
                                    t_9.live()
                                },
                                {
                                    to_string_usize(t_10.p(), i);
                                    t_10.live()
                                },
                            );
                            t_8.live()
                        },
                        c"*mut CodeAssemblerVariable".as_ptr() as *const [i8; 27],
                    );
                    t_7.live()
                });
            }
            i = i.wrapping_add(1);
        }
    }
    _parameters.forget();
}

// `pub unsafe fn name(..) -> .. {`
pub unsafe fn WriteFunctionHead(
    out: *mut ostream,
    name: *const string,
    parameters: *const vector_pair_string_string,
    return_type: *const Type,
) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c"pub unsafe fn ".as_ptr()), name),
        c"(".as_ptr(),
    );
    PrintCommaSeparatedList_Lambda_vector_pair_string_string(
        out,
        parameters,
        &mut WriteFunctionHead_Lambda { _empty: 0 },
    );
    op_shl_char_traits_i8_i8_ptr(out, c")".as_ptr());
    if !Type::IsVoidOrNever(return_type) {
        let count = rt::ok!(LoweredSlotCount(return_type));
        if ((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type) || count == 1 {
            {
                rt::temp!(t_1, string);
                op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(out, c" -> ".as_ptr()), {
                    rt::ok!(RustBorder::TypeName(t_1.p(), return_type));
                    t_1.live()
                })
            };
        } else if count > 1 {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c" -> [Node; ".as_ptr()), count),
                c"]".as_ptr(),
            );
        }
    }
    op_shl_char_traits_i8_i8_ptr(out, c" {\n".as_ptr());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteFunctionHead_Lambda {
    pub _empty: u8,
}

impl WriteFunctionHead_Lambda {
    #[inline]
    pub unsafe fn call_pair_string_string(ret: *mut string, this: *const Self, it: *const pair_string_string) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_1.p(),
                        &raw const (*it).first,
                        c": ".as_ptr(),
                    );
                    t_1.live()
                },
                &raw const (*it).second,
            );
        }
    }
}

// The value that a function returns.
pub unsafe fn WriteResult(out: *mut ostream, result: *const VisitResult, values: *const Stack_string) {
    if !VisitResult::IsOnStack(result) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                VisitResult::constexpr_value(result),
            ),
            c"\n".as_ptr(),
        );
        return;
    }
    let mut nodes = vector_string::__Cr_new_47bef();
    let _nodes = rt::guard(&raw mut nodes);
    let mut i: BottomOffset = (*VisitResult::stack_range(result)).begin();
    while i.op_lt((*VisitResult::stack_range(result)).end()) {
        vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut nodes, Stack_string::Peek(values, i));
        BottomOffset::op_inc(&raw mut i);
    }
    if vector_string::__Cr_size_const_63bba(&raw const nodes) == 1 {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                vector_string::__Cr_op_index_usize_17402(&raw mut nodes, 0),
            ),
            c"\n".as_ptr(),
        );
    } else if !vector_string::__Cr_empty_const_5d452(&raw const nodes) {
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()), c"[".as_ptr()),
                    {
                        Join(t_1.p(), &raw const nodes);
                        t_1.live()
                    },
                ),
                c"]\n".as_ptr(),
            )
        };
    }
}

// A name for a constant that C++ knows by the expression `cpp`. It must not be
// a name that this expression, or another one, uses itself.
pub unsafe fn NameOfConstant(ret: *mut string, cpp: *const string) {
    let mut kCast = rt::room!(string);
    string::ctor_0(&raw mut kCast, c"static_cast<".as_ptr(), rt::zeroed!(allocator_i8));
    let _kCast = rt::guard(&raw mut kCast);
    let mut text = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut text, cpp);
    let _text = rt::guard(&raw mut text);
    if string::starts_with_string_view(&raw const text, string::to_string_view(&raw const kCast)) {
        {
            rt::temp!(t_1, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut text, {
                string::substr(t_1.p(), &raw const text, string::size(&raw const kCast), usize::MAX);
                t_1.live()
            })
        };
    }
    let mut name = rt::room!(string);
    NameFor(&raw mut name, &raw const text);
    let _name = rt::guard(&raw mut name);
    if op_eq_i8_char_traits_i8_allocator_i8_string_ref(&raw const name, cpp) {
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, &raw const name, c"_".as_ptr());
        return;
    }
    if isdigit(*string::op_index_const(&raw const name, 0) as u8 as i32) != 0 {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"constant_".as_ptr(), &raw const name);
    } else {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const name);
    }
}

impl RustGenerator {
    // static
    pub unsafe fn EmitConstant(
        out: *mut ostream,
        constant: *const NamespaceConstant,
        cfg: *const ControlFlowGraph,
        result: *const VisitResult,
    ) {
        {
            rt::large_temp!(t_2, Signature);
            rt::temp!(t_3, vector_Identifier_ptr);
            rt::temp!(t_1, vector_pair_string_string);
            rt::ok!(WriteFunctionHead(
                out,
                NamespaceConstant::external_name(constant),
                {
                    rt::ok!(ParametersOf(
                        t_1.p(),
                        {
                            *t_2.p() = rt::zeroed!(Signature);
                            Signature::ctor(t_2.p());
                            t_2.live()
                        },
                        {
                            *t_3.p() = vector_Identifier_ptr::new();
                            t_3.live()
                        }
                    ));
                    t_1.live()
                },
                Value::type_(constant as *const Value)
            ));
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
            c"let ca_ = Assembler::of_constant(state_);\n".as_ptr(),
        );
        {
            rt::large_temp!(t_5, Self);
            rt::temp!(t_6, Stack_string);
            rt::temp!(t_4, optional_Stack_string);
            WriteResult(
                out,
                result,
                optional_Stack_string::__Cr_op_deref_749ba({
                    rt::ok!(Self::EmitGraph(
                        t_4.p(),
                        {
                            Self::ctor(t_5.p(), cfg, out, optional_Kind::new(nullopt));
                            t_5.live()
                        },
                        {
                            *t_6.p() = Stack_string::new();
                            t_6.live()
                        }
                    ));
                    t_4.live()
                }),
            );
        }
        op_shl_char_traits_i8_i8_ptr(out, c"}\n\n".as_ptr());
    }

    // static
    pub unsafe fn EmitMacro(
        out: *mut ostream,
        macro_: *const Macro,
        cfg: *const ControlFlowGraph,
        cpp_parameters: *const Stack_string,
        result: *const VisitResult,
    ) {
        let mut parameters = rt::room!(vector_pair_string_string);
        rt::ok!(ParametersOf(
            &raw mut parameters,
            Callable::signature(macro_ as *const Callable),
            Callable::parameter_names(macro_ as *const Callable)
        ));
        let _parameters = rt::guard(&raw mut parameters);
        let return_type = (*Callable::signature(macro_ as *const Callable)).return_type;
        rt::ok!(WriteFunctionHead(
            out,
            Callable::ExternalName(macro_ as *const Callable),
            &raw const parameters,
            return_type
        ));
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
            c"let ca_ = Assembler::of_macro(state_);\n".as_ptr(),
        );
        let mut nodes = Stack_string::new();
        let _nodes = rt::guard(&raw mut nodes);
        for at_1 in rt::each(Stack_string::begin(cpp_parameters), Stack_string::end(cpp_parameters)) {
            let mut name = rt::room!(string);
            string::__Cr_ctor_string_ref_366d5(&raw mut name, at_1);
            let _name = rt::guard(&raw mut name);
            replace___wrap_iter_i8_ptr_i8(
                string::begin(&raw mut name),
                string::end(&raw mut name),
                &(b'.' as i8),
                &(b'_' as i8),
            );
            {
                rt::temp!(t_1, string);
                Stack_string::Push(&raw mut nodes, {
                    string::__Cr_ctor_string_ref_c350e(t_1.p(), &raw mut name);
                    t_1.live()
                });
            }
        }
        let mut values = rt::room!(optional_Stack_string);
        {
            rt::large_temp!(t_2, Self);
            rt::temp!(t_3, Stack_string);
            rt::ok!(Self::EmitGraph(
                &raw mut values,
                {
                    Self::ctor(t_2.p(), cfg, out, optional_Kind::new(nullopt));
                    t_2.live()
                },
                {
                    *t_3.p() = Stack_string::new_Stack_string_ref(&raw mut nodes);
                    t_3.live()
                }
            ));
        }
        let _values = rt::guard(&raw mut values);
        if !result.is_null() {
            WriteResult(out, result, optional_Stack_string::op_deref_const(&raw const values));
        }
        op_shl_char_traits_i8_i8_ptr(out, c"}\n\n".as_ptr());
        let torque_macro = TorqueMacro::torque_DynamicCast_Declarable_ptr_8f162(macro_ as *const Declarable);
        if result.is_null()
            || torque_macro.is_null()
            || !TorqueMacro::IsExportedToCSA(torque_macro)
            || ((**(return_type as *const *const Type_vtable)).IsConstexpr)(return_type)
            || rt::ok!(LoweredSlotCount(return_type)) == 1
        {
            return;
        }
        // C++ can call this one. It can't return an array.
        {
            rt::temp!(t_4, pair_string_string);
            vector_pair_string_string::__Cr_push_back_pair_string_string_ref_d95cd(&raw mut parameters, {
                pair_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e61f5(
                    t_4.p(),
                    c"to".as_ptr() as *const [i8; 3],
                    c"*mut Node".as_ptr() as *const [i8; 10],
                );
                t_4.live()
            });
        }
        {
            rt::temp!(t_5, string);
            rt::ok!(WriteFunctionHead(
                out,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                        t_5.p(),
                        Callable::ExternalName(macro_ as *const Callable),
                        c"_to".as_ptr(),
                    );
                    t_5.live()
                },
                &raw const parameters,
                rt::ok!(TypeOracle::GetVoidType())
            ));
        }
        let mut arguments = vector_string::__Cr_new_47bef();
        let _arguments = rt::guard(&raw mut arguments);
        for it in rt::each(
            vector_pair_string_string::__Cr_begin_0cd34(&raw mut parameters).__i_,
            vector_pair_string_string::__Cr_end_dc4b3(&raw mut parameters).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut arguments, &raw const (*it).first);
        }
        vector_string::__Cr_pop_back_2b21e(&raw mut arguments);
        {
            rt::temp!(t_6, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                                c"set_nodes(to, ".as_ptr(),
                            ),
                            Callable::ExternalName(macro_ as *const Callable),
                        ),
                        c"(".as_ptr(),
                    ),
                    {
                        Join(t_6.p(), &raw const arguments);
                        t_6.live()
                    },
                ),
                c"));\n}\n\n".as_ptr(),
            )
        };
    }

    // static
    pub unsafe fn EmitBuiltin(out: *mut ostream, builtin: *const Builtin, cfg: *const ControlFlowGraph) {
        let name: *const string = Callable::ExternalName(builtin as *const Callable);
        let signature: *const Signature = Callable::signature(builtin as *const Callable);
        let position: SourcePosition =
            if SourcePosition::IsValid(&Declarable::IdentifierPosition(builtin as *const Declarable)) {
                Declarable::IdentifierPosition(builtin as *const Declarable)
            } else {
                Declarable::Position(builtin as *const Declarable)
            };
        // The list of all builtins finds it there by its name.
        op_shl_char_traits_i8_i8_ptr(out, c"impl Generate { ".as_ptr());
        {
            rt::large_temp!(t_2, Signature);
            rt::temp!(t_3, vector_Identifier_ptr);
            rt::temp!(t_1, vector_pair_string_string);
            rt::ok!(WriteFunctionHead(
                out,
                name,
                {
                    rt::ok!(ParametersOf(
                        t_1.p(),
                        {
                            *t_2.p() = rt::zeroed!(Signature);
                            Signature::ctor(t_2.p());
                            t_2.live()
                        },
                        {
                            *t_3.p() = vector_Identifier_ptr::new();
                            t_3.live()
                        }
                    ));
                    t_1.live()
                },
                rt::ok!(TypeOracle::GetVoidType())
            ));
        }
        {
            rt::temp!(t_4, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                                                c"let ca_ = Assembler::of_builtin(state_, ".as_ptr(),
                                            ),
                                            {
                                                RustBorder::BuiltinId(
                                                    t_4.p(),
                                                    Callable::ExternalName(builtin as *const Callable),
                                                );
                                                t_4.live()
                                            },
                                        ),
                                        c", ".as_ptr(),
                                    ),
                                    {
                                        RustBorder::StringLiteral(t_5.p(), {
                                            StringLiteralQuote(t_6.p(), name);
                                            t_6.live()
                                        });
                                        t_5.live()
                                    },
                                ),
                                c", ".as_ptr(),
                            ),
                            {
                                RustBorder::StringLiteral(t_7.p(), {
                                    StringLiteralQuote(t_8.p(), SourceFileMap::PathFromV8Root(position.source));
                                    t_8.live()
                                });
                                t_7.live()
                            },
                        ),
                        c", ".as_ptr(),
                    ),
                    position.start.line.wrapping_add(1),
                ),
                c");\n".as_ptr(),
            )
        };
        let mut parameters = Stack_string::new();
        let _parameters = rt::guard(&raw mut parameters);
        if Builtin::IsVarArgsJavaScript(builtin) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                c"let arguments = ca_.arguments();\n".as_ptr(),
            );
            {
                let mut t_9 = rt::room!([*const i8; 4]);
                *(&raw mut t_9 as *mut *const i8) = c"frame".as_ptr();
                *(&raw mut t_9 as *mut *const i8).add(1) = c"base".as_ptr();
                *(&raw mut t_9 as *mut *const i8).add(2) = c"length".as_ptr();
                *(&raw mut t_9 as *mut *const i8).add(3) = c"actual_count".as_ptr();
                let range_1 = initializer_list_const_i8_ptr { __begin_: &raw mut t_9 as *const *const i8, __size_: 4 };
                for field in rt::values(range_1.begin(), range_1.end()) {
                    {
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, string);
                        Stack_string::Push(&raw mut parameters, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_10.p(),
                                {
                                    string::ctor_0(t_11.p(), c"arguments.".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_11.live()
                                },
                                field,
                            );
                            t_10.live()
                        });
                    }
                }
            }
        }
        // Parameters have an index in their order, and the context comes last. In
        // JavaScript's calling convention, the first one is the receiver.
        let mut next = if Builtin::IsStub(builtin) { 0i32 } else { 1i32 } as usize;
        let mut i: usize = 0;
        while i < vector_Identifier_ptr::size(&raw const (*signature).parameter_names) {
            {
                let parameter: *const string =
                    &raw const (**vector_Identifier_ptr::op_index_const(&raw const (*signature).parameter_names, i))
                        .value;
                let is_implicit: bool = i < (*signature).implicit_count;
                let mut value = rt::room!(string);
                string::ctor(&raw mut value);
                let _value = rt::guard(&raw mut value);
                if Builtin::HasCustomInterfaceDescriptor(builtin) {
                    {
                        rt::temp!(t_17, string);
                        rt::temp!(t_16, string);
                        rt::temp!(t_18, string);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, string);
                        rt::temp!(t_13, string);
                        rt::temp!(t_12, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut value, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_12.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_13.p(), c"ca_.parameter(".as_ptr(), {
                                        rt::ok!(RustBorder::Enumerator(t_14.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_15.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_16.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8(
                                                                t_17.p(),
                                                                c"Builtin_".as_ptr(),
                                                                name,
                                                            );
                                                            t_17.live()
                                                        },
                                                        c"_InterfaceDescriptor::k".as_ptr(),
                                                    );
                                                    t_16.live()
                                                },
                                                {
                                                    CamelifyString(t_18.p(), parameter);
                                                    t_18.live()
                                                },
                                            );
                                            t_15.live()
                                        }));
                                        t_14.live()
                                    });
                                    t_13.live()
                                },
                                c")".as_ptr(),
                            );
                            t_12.live()
                        })
                    };
                } else if Builtin::IsStub(builtin) {
                    let index: usize = if op_eq_i8_char_traits_i8_allocator_i8(parameter, c"context".as_ptr()) {
                        vector_Identifier_ptr::size(&raw const (*signature).parameter_names).wrapping_sub(1)
                    } else {
                        let v_19 = next;
                        next = v_19.wrapping_add(1);
                        v_19
                    };
                    {
                        rt::temp!(t_22, string);
                        rt::temp!(t_21, string);
                        rt::temp!(t_20, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut value, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_20.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_21.p(), c"ca_.parameter(".as_ptr(), {
                                        to_string_usize(t_22.p(), index);
                                        t_22.live()
                                    });
                                    t_21.live()
                                },
                                c")".as_ptr(),
                            );
                            t_20.live()
                        })
                    };
                } else if is_implicit && op_eq_i8_char_traits_i8_allocator_i8(parameter, c"context".as_ptr()) {
                    string::op_assign_i8_ptr(&raw mut value, c"ca_.js_context()".as_ptr());
                } else if is_implicit && op_eq_i8_char_traits_i8_allocator_i8(parameter, c"newTarget".as_ptr()) {
                    string::op_assign_i8_ptr(&raw mut value, c"ca_.js_new_target()".as_ptr());
                } else if is_implicit && op_eq_i8_char_traits_i8_allocator_i8(parameter, c"target".as_ptr()) {
                    string::op_assign_i8_ptr(&raw mut value, c"ca_.js_target()".as_ptr());
                } else if is_implicit {
                    string::op_assign_i8_ptr(
                        &raw mut value,
                        if Builtin::IsVarArgsJavaScript(builtin) {
                            c"arguments.receiver()".as_ptr()
                        } else {
                            c"ca_.js_receiver()".as_ptr()
                        },
                    );
                } else {
                    {
                        rt::temp!(t_25, string);
                        rt::temp!(t_24, string);
                        rt::temp!(t_23, string);
                        string::__Cr_op_assign_string_ref_7549b(&raw mut value, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_23.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_24.p(), c"ca_.parameter(".as_ptr(), {
                                        to_string_usize(t_25.p(), next);
                                        t_25.live()
                                    });
                                    t_24.live()
                                },
                                c")".as_ptr(),
                            );
                            t_23.live()
                        })
                    };
                    next = next.wrapping_add(1);
                }
                {
                    rt::temp!(t_27, string);
                    rt::temp!(t_26, string);
                    Stack_string::Push(&raw mut parameters, {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_26.p(), c"parameter".as_ptr(), {
                            to_string_usize(t_27.p(), i);
                            t_27.live()
                        });
                        t_26.live()
                    });
                }
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                                            c"let ".as_ptr(),
                                        ),
                                        Stack_string::Top(&raw const parameters),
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
            i = i.wrapping_add(1);
        }
        if {
            rt::temp!(t_28, optional_string);
            optional_string::__Cr_to_bool_const_cd2ea({
                Builtin::use_counter_name(t_28.p(), builtin);
                t_28.live()
            })
        } {
            {
                rt::temp!(t_30, string);
                rt::temp!(t_29, string);
                rt::temp!(t_32, optional_string);
                rt::temp!(t_31, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(out, *kIndent.p()),
                                    c"ca_.call_runtime(".as_ptr(),
                                ),
                                {
                                    rt::ok!(RustBorder::Enumerator(t_29.p(), {
                                        string::ctor_0(
                                            t_30.p(),
                                            c"Runtime::kIncrementUseCounter".as_ptr(),
                                            rt::zeroed!(allocator_i8),
                                        );
                                        t_30.live()
                                    }));
                                    t_29.live()
                                },
                            ),
                            c", &[parameter0, ca_.smi_constant(".as_ptr(),
                        ),
                        {
                            rt::ok!(RustBorder::Enumerator(
                                t_31.p(),
                                optional_string::__Cr_op_deref_320d1({
                                    Builtin::use_counter_name(t_32.p(), builtin);
                                    t_32.live()
                                })
                            ));
                            t_31.live()
                        },
                    ),
                    c")]);\n".as_ptr(),
                )
            };
        }
        {
            rt::large_temp!(t_34, Self);
            rt::temp!(t_35, Stack_string);
            rt::temp!(t_33, optional_Stack_string);
            rt::ok!(Self::EmitGraph(
                t_33.p(),
                {
                    Self::ctor(t_34.p(), cfg, out, optional_Kind::new_Kind_0(Builtin::kind(builtin)));
                    t_34.live()
                },
                {
                    *t_35.p() = Stack_string::new_Stack_string_ref(&raw mut parameters);
                    t_35.live()
                }
            ));
            t_33.live()
        };
        op_shl_char_traits_i8_i8_ptr(out, c"} }\n\n".as_ptr());
    }

    // static
    pub unsafe fn MacroName(ret: *mut string, macro_: *const Macro) {
        let extern_macro = ExternMacro::torque_DynamicCast_Declarable_ptr_450fa(macro_ as *const Declarable);
        if !extern_macro.is_null() {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"border::".as_ptr(), {
                    rt::ok!(RustBorder::ExternMacroName(t_1.p(), extern_macro));
                    t_1.live()
                });
            }
            return;
        }
        string::__Cr_ctor_string_ref_366d5(ret, Callable::ExternalName(macro_ as *const Callable));
    }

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
        // How many phis each block has, and D, if it is deferred.
        let mut names = vector_string::__Cr_new_47bef();
        let _names = rt::guard(&raw mut names);
        let mut kinds = vector_string::__Cr_new_47bef();
        let _kinds = rt::guard(&raw mut kinds);
        let range_1: *const vector_Block_ptr = ControlFlowGraph::blocks((*this).base.cfg_);
        let mut begin_1 = vector_Block_ptr::begin_const(range_1);
        let end_1 = vector_Block_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Block_ptr_ptr_ref(begin_1, end_1) {
            'next: {
                let block = *begin_1.op_deref() as *const Block;
                if Block::IsDead(block) {
                    break 'next;
                }
                let mut phis: usize = 0;
                let mut i = BottomOffset { offset: 0 };
                while i.op_lt(Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))) {
                    if DefinitionLocation::IsPhiFromBlock(
                        Stack_DefinitionLocation::Peek(Block::InputDefinitions(block), i),
                        block,
                    ) {
                        phis = phis.wrapping_add(1);
                    }
                    BottomOffset::op_inc(&raw mut i);
                }
                {
                    rt::temp!(t_1, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut names, {
                        TorqueCodeGenerator::BlockName(t_1.p(), this as *mut TorqueCodeGenerator, block);
                        t_1.live()
                    });
                }
                let mut count = rt::room!(string);
                to_string_usize(&raw mut count, phis);
                let _count = rt::guard(&raw mut count);
                {
                    rt::temp!(t_2, string);
                    vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut kinds, {
                        if !Block::IsDeferred(block) {
                            string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const count);
                        } else if phis == 0 {
                            string::ctor_0(t_2.p(), c"D".as_ptr(), rt::zeroed!(allocator_i8));
                        } else {
                            op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"D | ".as_ptr(), &raw const count);
                        }
                        t_2.live()
                    });
                }
            }
            __wrap_iter_const_Block_ptr_ptr::op_inc(&raw mut begin_1);
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let [".as_ptr()),
                            {
                                Join(t_3.p(), &raw const names);
                                t_3.live()
                            },
                        ),
                        c"] = ca_.blocks([".as_ptr(),
                    ),
                    {
                        Join(t_4.p(), &raw const kinds);
                        t_4.live()
                    },
                ),
                c"]);\n".as_ptr(),
            )
        };
        Self::EmitInstruction(
            this,
            &rt::scoped(GotoInstruction::new(ControlFlowGraph::start((*this).base.cfg_))).0,
            parameters,
        );
        let range_2: *const vector_Block_ptr = ControlFlowGraph::blocks((*this).base.cfg_);
        let mut begin_2 = vector_Block_ptr::begin_const(range_2);
        let end_2 = vector_Block_ptr::end_const(range_2);
        while !op_eq___wrap_iter_const_Block_ptr_ptr_ref(begin_2, end_2) {
            'next: {
                let block = *begin_2.op_deref() as *const Block;
                if ControlFlowGraph::end((*this).base.cfg_).to_bool()
                    && *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end((*this).base.cfg_))
                        as *const Block
                        == block
                {
                    break 'next;
                }
                if Block::IsDead(block) {
                    break 'next;
                }
                rt::ok!(Self::EmitBlockWithDeclarations(this, block, std::ptr::null_mut::<optional_Stack_string>()));
            }
            __wrap_iter_const_Block_ptr_ptr::op_inc(&raw mut begin_2);
        }
        if ControlFlowGraph::end((*this).base.cfg_).to_bool() {
            *ret = optional_Stack_string::new();
            let _values = rt::guard(ret);
            rt::ok!(Self::EmitBlockWithDeclarations(
                this,
                *optional_Block_ptr::__Cr_op_deref_b5300(&mut ControlFlowGraph::end((*this).base.cfg_)),
                ret
            ));
            _values.forget();
            return;
        }
        *ret = optional_Stack_string::new_nullopt_t(nullopt);
    }

    // The declarations of a block come before it, since later blocks use its nodes.
    // `values`: this is the last block, which is always used, and these are its
    // values.
    pub unsafe fn EmitBlockWithDeclarations(this: *mut Self, block: *const Block, values: *mut optional_Stack_string) {
        op_shl_char_traits_i8_i8_ptr(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), c"\n".as_ptr());
        rt::large!(code, stringstream);
        stringstream::ctor(code);
        let _code = rt::guard(code);
        let old_out = (*this).base.out_;
        (*this).base.out_ = (code as *mut u8).add(16) as *mut ostream;
        if !values.is_null() {
            {
                rt::temp!(t_1, Stack_string);
                optional_Stack_string::op_assign_Stack_string_0(values, {
                    rt::ok!(Self::EmitBlock(t_1.p(), this, block, true));
                    t_1.live()
                })
            };
        } else {
            {
                rt::temp!(t_2, Stack_string);
                rt::ok!(Self::EmitBlock(t_2.p(), this, block, false));
                t_2.live()
            };
            string::op_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"}\n".as_ptr());
        }
        (*this).base.out_ = old_out;
        if vector_string::__Cr_size_const_63bba(&raw const (*this).nodes_) == 1 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let mut ".as_ptr()),
                    vector_string::__Cr_op_index_usize_17402(&raw mut (*this).nodes_, 0),
                ),
                c" = NONE;\n".as_ptr(),
            );
        } else if !vector_string::__Cr_empty_const_5d452(&raw const (*this).nodes_) {
            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let [".as_ptr());
            PrintCommaSeparatedList_Lambda_vector_string(
                TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                &raw const (*this).nodes_,
                &mut RustGenerator_EmitBlockWithDeclarations_Lambda { _empty: 0 },
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        c"] = [NONE; ".as_ptr(),
                    ),
                    vector_string::__Cr_size_const_63bba(&raw const (*this).nodes_),
                ),
                c"];\n".as_ptr(),
            );
        }
        vector_string::__Cr_clear_34037(&raw mut (*this).nodes_);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_i8_char_traits_i8_allocator_i8(TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator), {
                    stringstream::str__const(t_3.p(), &raw const (*this).declarations_);
                    t_3.live()
                }),
                {
                    stringstream::str__const(t_4.p(), code);
                    t_4.live()
                },
            )
        };
        {
            rt::temp!(t_5, string);
            stringstream::str__string_ref(&raw mut (*this).declarations_, {
                string::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                t_5.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGenerator_EmitBlockWithDeclarations_Lambda {
    pub _empty: u8,
}

impl RustGenerator_EmitBlockWithDeclarations_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, it: *const string) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"mut ".as_ptr(), it);
    }
}

impl RustGenerator {
    pub unsafe fn EmitBlock(ret: *mut Stack_string, this: *mut Self, block: *const Block, is_last: bool) {
        *ret = Stack_string::new();
        let _stack = rt::guard(ret);
        let mut phis = vector_string::__Cr_new_47bef();
        let _phis = rt::guard(&raw mut phis);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_const_Type_ptr::AboveTop(Block::InputTypes(block))) {
            let definition: *const DefinitionLocation =
                Stack_DefinitionLocation::Peek(Block::InputDefinitions(block), i);
            if DefinitionLocation::IsPhiFromBlock(definition, block) {
                {
                    rt::temp!(t_1, string);
                    Stack_string::Push(ret, {
                        Self::DefineNode(t_1.p(), this, definition);
                        t_1.live()
                    });
                }
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut phis, {
                        Phi(
                            t_2.p(),
                            {
                                rt::ok!(RepresentationOf(
                                    t_3.p(),
                                    *Stack_const_Type_ptr::Peek(Block::InputTypes(block), i)
                                ));
                                t_3.live()
                            },
                            Stack_string::Top(ret),
                        );
                        t_2.live()
                    });
                }
            } else {
                {
                    rt::temp!(t_4, string);
                    Stack_string::Push(ret, {
                        TorqueCodeGenerator::DefinitionToVariable(
                            t_4.p(),
                            this as *mut TorqueCodeGenerator,
                            definition,
                        );
                        t_4.live()
                    });
                }
            }
            BottomOffset::op_inc(&raw mut i);
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_6, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        Self::Line(this),
                                        if is_last { rt::EMPTY.as_ptr() } else { c"if ".as_ptr() },
                                    ),
                                    c"ca_.bind(".as_ptr(),
                                ),
                                {
                                    TorqueCodeGenerator::BlockName(t_5.p(), this as *mut TorqueCodeGenerator, block);
                                    t_5.live()
                                },
                            ),
                            c", &[".as_ptr(),
                        ),
                        {
                            Join(t_6.p(), &raw const phis);
                            t_6.live()
                        },
                    ),
                    c"])".as_ptr(),
                ),
                if is_last { c";\n".as_ptr() } else { c" {\n".as_ptr() },
            )
        };
        if !is_last {
            string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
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
        if always_emit
            || !SourcePosition::CompareStartIgnoreColumn(&raw const (*this).base.previous_position_, &raw const pos)
        {
            // Lines in Torque SourcePositions are zero-based, while the
            // CodeStubAssembler and downwind systems are one-based.
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.set_source_position(".as_ptr()),
                                {
                                    RustBorder::StringLiteral(t_1.p(), {
                                        StringLiteralQuote(t_2.p(), {
                                            SourceFileMap::AbsolutePath(t_3.p(), pos.source);
                                            t_3.live()
                                        });
                                        t_2.live()
                                    });
                                    t_1.live()
                                },
                            ),
                            c", ".as_ptr(),
                        ),
                        pos.start.line.wrapping_add(1),
                    ),
                    c");\n".as_ptr(),
                )
            };
            (*this).base.previous_position_ = pos;
        }
    }

    pub unsafe fn DefineNode(ret: *mut string, this: *mut Self, location: *const DefinitionLocation) {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut (*this).nodes_, {
                TorqueCodeGenerator::DefinitionToVariable(t_1.p(), this as *mut TorqueCodeGenerator, location);
                t_1.live()
            });
        }
        string::__Cr_ctor_string_ref_366d5(ret, vector_string::__Cr_back_1f0c5(&raw mut (*this).nodes_));
    }

    pub unsafe fn DefineNodes_CallBuiltinInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = CallBuiltinInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    pub unsafe fn DefineNodes_CallCsaMacroAndBranchInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = CallCsaMacroAndBranchInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    pub unsafe fn DefineNodes_CallCsaMacroInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = CallCsaMacroInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    pub unsafe fn DefineNodes_CallIntrinsicInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = CallIntrinsicInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    pub unsafe fn DefineNodes_CallRuntimeInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const CallRuntimeInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = CallRuntimeInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    pub unsafe fn DefineNodes_NamespaceConstantInstruction(
        ret: *mut vector_string,
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        count: usize,
    ) {
        *ret = vector_string::__Cr_new_47bef();
        let _names = rt::guard(ret);
        for i in 0..count {
            {
                let mut t_2 = rt::room!(DefinitionLocation);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    Self::DefineNode(t_1.p(), this, {
                        t_2 = NamespaceConstantInstruction::GetValueDefinition(instruction, i);
                        &raw const t_2
                    });
                    t_1.live()
                });
            }
        }
        _names.forget();
    }

    // static
    pub unsafe fn Assignment(ret: *mut string, results: *const vector_string) {
        if vector_string::__Cr_empty_const_5d452(results) {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        if vector_string::__Cr_size_const_63bba(results) == 1 {
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                ret,
                vector_string::__Cr_op_index_usize_const_2ca33(results, 0),
                c" = ".as_ptr(),
            );
            return;
        }
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"[".as_ptr(), {
                        Join(t_2.p(), results);
                        t_2.live()
                    });
                    t_1.live()
                },
                c"] = ".as_ptr(),
            );
        }
    }

    pub unsafe fn ProcessArguments(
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
                let mut nodes = rt::room!(vector_string);
                Stack_string::PopMany(&raw mut nodes, stack, rt::ok!(LoweredSlotCount(type_)));
                let _nodes = rt::guard(&raw mut nodes);
                vector_string::insert_27d5(
                    ret,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_end_98c2f(ret),
                    ),
                    vector_string::__Cr_rbegin_d3c3d(&raw mut nodes),
                    vector_string::rend(&raw mut nodes),
                );
            }
            reverse_iterator___wrap_iter_const_Type_ptr_ptr::op_inc(&raw mut begin_1);
        }
        reverse___wrap_iter_string_ptr(vector_string::__Cr_begin_723fd(ret), vector_string::__Cr_end_98c2f(ret));
        _args.forget();
    }

    // static
    pub unsafe fn MacroCall(ret: *mut string, macro_: *const Macro, arguments: *const vector_string) {
        let mut call = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut call,
                {
                    rt::ok!(Self::MacroName(t_1.p(), macro_));
                    t_1.live()
                },
                c"(state_".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        for argument in rt::each(
            vector_string::__Cr_begin_const_b3197(arguments).__i_,
            vector_string::__Cr_end_const_54b6e(arguments).__i_,
        ) {
            {
                rt::temp!(t_2, string);
                string::op_add_assign_string_ref(&raw mut call, {
                    op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c", ".as_ptr(), argument);
                    t_2.live()
                })
            };
        }
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, &raw const call, c")".as_ptr());
    }

    pub unsafe fn EmitMacroCall(
        this: *mut Self,
        macro_: *const Macro,
        arguments: *mut vector_string,
        results: *const vector_string,
    ) {
        {
            rt::temp!(t_1, string);
            op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), {
                Self::Assignment(t_1.p(), results);
                t_1.live()
            })
        };
        if vector_string::__Cr_size_const_63bba(results) > 1 && Declarable::IsExternMacro(macro_ as *const Declarable) {
            // C++ can't return an array.
            {
                rt::temp!(t_2, string);
                vector_string::__Cr_push_back_string_ref_dcb97(arguments, {
                    string::ctor_0(t_2.p(), c"to".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                });
            }
            {
                rt::temp!(t_3, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                            c"nodes(|to| ".as_ptr(),
                        ),
                        {
                            rt::ok!(Self::MacroCall(t_3.p(), macro_, arguments));
                            t_3.live()
                        },
                    ),
                    c");\n".as_ptr(),
                )
            };
        } else {
            {
                rt::temp!(t_4, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        {
                            rt::ok!(Self::MacroCall(t_4.p(), macro_, arguments));
                            t_4.live()
                        },
                    ),
                    c";\n".as_ptr(),
                )
            };
        }
    }

    // static
    pub unsafe fn PhiInputs(
        ret: *mut vector_string,
        destination: *const Block,
        stack: *const Stack_string,
        more: *const vector_string,
    ) {
        let definitions: *const Stack_DefinitionLocation = Block::InputDefinitions(destination);
        *ret = vector_string::__Cr_new_47bef();
        let _inputs = rt::guard(ret);
        let mut i = BottomOffset { offset: 0 };
        while i.op_lt(Stack_DefinitionLocation::AboveTop(definitions)) {
            'next: {
                if !DefinitionLocation::IsPhiFromBlock(Stack_DefinitionLocation::Peek(definitions, i), destination) {
                    break 'next;
                }
                vector_string::__Cr_push_back_string_ref_4b0a3(
                    ret,
                    if i.op_lt(Stack_string::AboveTop(stack)) {
                        Stack_string::Peek(stack, i)
                    } else {
                        vector_string::__Cr_op_index_usize_const_2ca33(
                            more,
                            i.offset.wrapping_sub(Stack_string::Size(stack)),
                        )
                    },
                );
            }
            BottomOffset::op_inc(&raw mut i);
        }
        _inputs.forget();
    }

    pub unsafe fn EmitGoto(
        this: *mut Self,
        destination: *const Block,
        stack: *const Stack_string,
        more: *const vector_string,
    ) {
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, vector_string);
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.goto(".as_ptr()),
                            {
                                TorqueCodeGenerator::BlockName(t_1.p(), this as *mut TorqueCodeGenerator, destination);
                                t_1.live()
                            },
                        ),
                        c", &[".as_ptr(),
                    ),
                    {
                        Join(t_2.p(), {
                            Self::PhiInputs(t_3.p(), destination, stack, more);
                            t_3.live()
                        });
                        t_2.live()
                    },
                ),
                c"]);\n".as_ptr(),
            )
        };
    }

    pub unsafe fn PreCallableExceptionPreparation(ret: *mut string, this: *mut Self, catch_block: optional_Block_ptr) {
        if !catch_block.to_bool() {
            string::ctor_0(ret, rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
            return;
        }
        TorqueCodeGenerator::FreshCatchName(ret, this as *mut TorqueCodeGenerator);
        let _catch_name = rt::guard(ret);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let ".as_ptr()),
                ret,
            ),
            c"__label = ca_.handler();\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"{\n".as_ptr());
        string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let _handler = ca_.catch(".as_ptr()),
                ret,
            ),
            c"__label);\n".as_ptr(),
        );
        _catch_name.forget();
    }

    pub unsafe fn PostCallableExceptionPreparation(
        this: *mut Self,
        catch_name: *const string,
        return_type: *const Type,
        mut catch_block: optional_Block_ptr,
        stack: *const Stack_string,
        exception_object_definition: *const optional_DefinitionLocation,
    ) {
        if !catch_block.to_bool() {
            return;
        }
        string::resize(&raw mut (*this).indent_, string::size(&raw const (*this).indent_).wrapping_sub(4));
        op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"}\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"if is_handler_used(".as_ptr()),
                catch_name,
            ),
            c"__label) {\n".as_ptr(),
        );
        string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
        if !Type::IsNever(return_type) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let ".as_ptr()),
                    catch_name,
                ),
                c"_skip = ca_.label();\n".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.goto_label(".as_ptr()),
                    catch_name,
                ),
                c"_skip);\n".as_ptr(),
            );
        }
        let mut exception = rt::room!(string);
        Self::DefineNode(
            &raw mut exception,
            this,
            optional_DefinitionLocation::op_deref_const(exception_object_definition),
        );
        let _exception = rt::guard(&raw mut exception);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const exception),
                    c" = ca_.bind_handler(".as_ptr(),
                ),
                catch_name,
            ),
            c"__label);\n".as_ptr(),
        );
        {
            rt::temp!(t_2, [string; 1]);
            rt::temp!(t_1, vector_string);
            Self::EmitGoto(this, *optional_Block_ptr::__Cr_op_deref_ed81f(&raw mut catch_block), stack, {
                vector_string::__Cr_ctor_initializer_list_string_bb016(
                    t_1.p(),
                    initializer_list_string {
                        __begin_: {
                            let a_3 = t_2.p() as *mut string;
                            string::__Cr_ctor_string_ref_366d5(a_3, &raw const exception);
                            t_2.live()
                        } as *const string,
                        __size_: 1,
                    },
                );
                t_1.live()
            });
        }
        if !Type::IsNever(return_type) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.bind_label(".as_ptr()),
                    catch_name,
                ),
                c"_skip);\n".as_ptr(),
            );
        }
        string::resize(&raw mut (*this).indent_, string::size(&raw const (*this).indent_).wrapping_sub(4));
        op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"}\n".as_ptr());
    }

    pub unsafe fn EmitInstruction_PushUninitializedInstruction_ref(
        this: *mut Self,
        instruction: *const PushUninitializedInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::ctor_0(t_1.p(), c"NONE".as_ptr(), rt::zeroed!(allocator_i8));
                t_1.live()
            });
        }
        {
            rt::temp!(t_2, string);
            TorqueCodeGenerator::SetDefinitionVariable(
                this as *mut TorqueCodeGenerator,
                &PushUninitializedInstruction::GetValueDefinition(instruction),
                {
                    string::ctor_0(t_2.p(), c"NONE".as_ptr(), rt::zeroed!(allocator_i8));
                    t_2.live()
                },
            );
        }
    }

    pub unsafe fn EmitInstruction_PushBuiltinPointerInstruction_ref(
        this: *mut Self,
        instruction: *const PushBuiltinPointerInstruction,
        stack: *mut Stack_string,
    ) {
        let mut value = rt::room!(string);
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut value,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"ca_.smi_constant(".as_ptr(), {
                        RustBorder::BuiltinId(t_2.p(), &raw const (*instruction).external_name);
                        t_2.live()
                    });
                    t_1.live()
                },
                c" as isize)".as_ptr(),
            );
        }
        let _value = rt::guard(&raw mut value);
        {
            rt::temp!(t_3, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_3.p(), &raw const value);
                t_3.live()
            });
        }
        TorqueCodeGenerator::SetDefinitionVariable(
            this as *mut TorqueCodeGenerator,
            &PushBuiltinPointerInstruction::GetValueDefinition(instruction),
            &raw const value,
        );
    }

    pub unsafe fn EmitInstruction_NamespaceConstantInstruction_ref(
        this: *mut Self,
        instruction: *const NamespaceConstantInstruction,
        stack: *mut Stack_string,
    ) {
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_NamespaceConstantInstruction(
            &raw mut results,
            this,
            instruction,
            rt::ok!(LoweredSlotCount(Value::type_((*instruction).constant as *const Value))),
        );
        let _results = rt::guard(&raw mut results);
        Stack_string::PushMany(stack, &raw const results);
        {
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), {
                        Self::Assignment(t_1.p(), &raw const results);
                        t_1.live()
                    }),
                    NamespaceConstant::external_name((*instruction).constant),
                ),
                c"(state_);\n".as_ptr(),
            )
        };
    }

    pub unsafe fn EmitInstruction_CallIntrinsicInstruction_ref(
        this: *mut Self,
        instruction: *const CallIntrinsicInstruction,
        stack: *mut Stack_string,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).intrinsic as *const Callable);
        let parameter_types: *const vector_const_Type_ptr = &raw const (*signature).parameter_types.types;
        let return_type = (*signature).return_type;
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArguments(
                &raw mut args,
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
        let _args = rt::guard(&raw mut args);
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_CallIntrinsicInstruction(
            &raw mut results,
            this,
            instruction,
            rt::ok!(LoweredSlotCount(return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack_string::PushMany(stack, &raw const results);
        {
            rt::temp!(t_2, string);
            op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), {
                Self::Assignment(t_2.p(), &raw const results);
                t_2.live()
            })
        };
        // CSAGenerator has checked the types.
        let name: *const string = Callable::ExternalName((*instruction).intrinsic as *const Callable);
        if op_eq_i8_char_traits_i8_allocator_i8(name, c"%RawDownCast".as_ptr()) {
            {
                rt::temp!(t_5, string);
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        {
                            if vector_string::__Cr_size_const_63bba(&raw const args) == 1 {
                                string::__Cr_ctor_string_ref_366d5(
                                    t_3.p(),
                                    vector_string::__Cr_op_index_usize_const_2ca33(&raw const args, 0),
                                );
                            } else {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"[".as_ptr(), {
                                            Join(t_5.p(), &raw const args);
                                            t_5.live()
                                        });
                                        t_4.live()
                                    },
                                    c"]".as_ptr(),
                                );
                            }
                            t_3.live()
                        },
                    ),
                    c";\n".as_ptr(),
                )
            };
        } else if op_eq_i8_char_traits_i8_allocator_i8(name, c"%GetClassMapConstant".as_ptr()) {
            let class_type = ClassType::cast(*vector_const_Type_ptr::op_index_const(
                &raw const (*instruction).specialization_types,
                0,
            ) as *const TypeBase);
            // As in CSAGenerator, a class that isn't the parameter of a TNode.
            let is_known: bool = {
                rt::temp!(t_6, string);
                op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                    AggregateType::name(class_type as *const AggregateType),
                    {
                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_6.p(), class_type as *const Type));
                        t_6.live()
                    },
                )
            };
            {
                rt::temp!(t_8, string);
                rt::temp!(t_9, string);
                rt::temp!(t_7, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                        {
                            RustBorder::TypedFunction(
                                t_7.p(),
                                {
                                    string::ctor_0(t_8.p(), c"GetClassMapConstant".as_ptr(), rt::zeroed!(allocator_i8));
                                    t_8.live()
                                },
                                {
                                    if is_known {
                                        string::__Cr_ctor_string_ref_366d5(
                                            t_9.p(),
                                            AggregateType::name(class_type as *const AggregateType),
                                        );
                                    } else {
                                        string::ctor_0(t_9.p(), c"void".as_ptr(), rt::zeroed!(allocator_i8));
                                    }
                                    t_9.live()
                                },
                            );
                            t_7.live()
                        },
                    ),
                    c"(state_);\n".as_ptr(),
                )
            };
        } else if op_eq_i8_char_traits_i8_allocator_i8(name, c"%FromConstexpr".as_ptr()) {
            let mut kinds: [RustGenerator_EmitInstruction_Struct; 11] = [
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetSmiType()),
                    function: c"smi".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetNumberType()),
                    function: c"number".as_ptr(),
                    constexpr_type: rt::ok!(TypeOracle::GetConstFloat64Type()),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetStringType()),
                    function: c"string".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetIntPtrType()),
                    function: c"int_ptr".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetUIntPtrType()),
                    function: c"uint_ptr".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetInt32Type()),
                    function: c"int32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetUint8Type()),
                    function: c"uint32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetUint32Type()),
                    function: c"uint32".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetInt64Type()),
                    function: c"int64".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetUint64Type()),
                    function: c"uint64".as_ptr(),
                    constexpr_type: std::ptr::null::<Type>(),
                },
                RustGenerator_EmitInstruction_Struct {
                    type_: rt::ok!(TypeOracle::GetBoolType()),
                    function: c"bool".as_ptr(),
                    constexpr_type: rt::ok!(TypeOracle::GetConstexprBoolType()),
                },
            ];
            for kind in rt::each_in(&raw mut kinds) {
                if !((**(return_type as *const *const Type_vtable)).IsSubtypeOf)(return_type, (*kind).type_) {
                    continue;
                }
                {
                    rt::temp!(t_10, string);
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
                                        c"ca_.".as_ptr(),
                                    ),
                                    (*kind).function,
                                ),
                                c"_constant(".as_ptr(),
                            ),
                            {
                                if !(*kind).constexpr_type.is_null() {
                                    rt::ok!(RustBorder::Convert(
                                        t_10.p(),
                                        (*kind).constexpr_type,
                                        *vector_const_Type_ptr::op_index_const(parameter_types, 0),
                                        vector_string::__Cr_op_index_usize_const_2ca33(&raw const args, 0)
                                    ));
                                } else {
                                    string::__Cr_ctor_string_ref_366d5(
                                        t_10.p(),
                                        vector_string::__Cr_op_index_usize_const_2ca33(&raw const args, 0),
                                    );
                                }
                                t_10.live()
                            },
                        ),
                        c");\n".as_ptr(),
                    )
                };
                return;
            }
            {
                torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_23373(
                    c"%FromConstexpr does not support return type ".as_ptr() as *const [i8; 45],
                    return_type,
                );
                return rt::nothing();
            };
        } else {
            {
                rt::temp!(t_11, string);
                {
                    ReportError_string({
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_11.p(),
                            c"no built in intrinsic with name ".as_ptr(),
                            name,
                        );
                        t_11.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGenerator_EmitInstruction_Struct {
    pub type_: *const Type,
    pub function: *const i8,
    pub constexpr_type: *const Type,
}

impl RustGenerator {
    pub unsafe fn EmitInstruction_CallCsaMacroInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroInstruction,
        stack: *mut Stack_string,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArguments(
                &raw mut args,
                this,
                &raw const (*signature).parameter_types.types,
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
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_CallCsaMacroInstruction(
            &raw mut results,
            this,
            instruction,
            rt::ok!(LoweredSlotCount((*signature).return_type)),
        );
        let _results = rt::guard(&raw mut results);
        Stack_string::PushMany(stack, &raw const results);
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        rt::ok!(Self::EmitMacroCall(
            this,
            (*instruction).macro_,
            &mut rt::scoped(vector_string::__Cr_new_vector_string_ref_06d32(&raw mut args)).0,
            &raw const results
        ));
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            (*signature).return_type,
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallCsaMacroInstruction::GetExceptionObjectDefinition(instruction)),
        );
    }

    pub unsafe fn EmitInstruction_CallCsaMacroAndBranchInstruction_ref(
        this: *mut Self,
        instruction: *const CallCsaMacroAndBranchInstruction,
        stack: *mut Stack_string,
    ) {
        let signature: *const Signature = Callable::signature((*instruction).macro_ as *const Callable);
        let return_type = (*signature).return_type;
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArguments(
                &raw mut args,
                this,
                &raw const (*signature).parameter_types.types,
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
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_CallCsaMacroAndBranchInstruction(
            &raw mut results,
            this,
            instruction,
            if Type::IsNever(return_type) { 0 } else { rt::ok!(LoweredSlotCount(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        let mut label_names = vector_string::__Cr_new_47bef();
        let _label_names = rt::guard(&raw mut label_names);
        let mut label_values = vector_vector_string::new();
        let _label_values = rt::guard(&raw mut label_values);
        let labels: *const LabelDeclarationVector = &raw const (*signature).labels;
        let mut i: usize = 0;
        while i < LabelDeclarationVector::size(labels) {
            {
                rt::temp!(t_2, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut label_names, {
                    TorqueCodeGenerator::FreshLabelName(t_2.p(), this as *mut TorqueCodeGenerator);
                    t_2.live()
                });
            }
            vector_vector_string::push_back(&raw mut label_values, &mut rt::scoped(vector_string::__Cr_new_47bef()).0);
            vector_string::__Cr_push_back_string_ref_4b0a3(
                &raw mut args,
                vector_string::__Cr_op_index_usize_17402(&raw mut label_names, i),
            );
            let mut j: usize = 0;
            while j < vector_const_Type_ptr::size(&raw const (*LabelDeclarationVector::op_index(labels, i)).types) {
                {
                    let mut variable = rt::room!(string);
                    TorqueCodeGenerator::FreshNodeName(&raw mut variable, this as *mut TorqueCodeGenerator);
                    let _variable = rt::guard(&raw mut variable);
                    {
                        rt::temp!(t_3, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(
                            vector_vector_string::op_index(&raw mut label_values, i),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_3.p(),
                                    &raw const variable,
                                    c".value()".as_ptr(),
                                );
                                t_3.live()
                            },
                        );
                    }
                    TorqueCodeGenerator::SetDefinitionVariable(
                        this as *mut TorqueCodeGenerator,
                        &rt::ok!(CallCsaMacroAndBranchInstruction::GetLabelValueDefinition(instruction, i, j)),
                        vector_string::__Cr_back_1f0c5(vector_vector_string::op_index(&raw mut label_values, i)),
                    );
                    // Until the end of the function: a variable that is still there gets a
                    // phi where blocks meet.
                    {
                        rt::temp!(t_4, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                (&raw mut (*this).declarations_ as *mut u8).add(16) as *mut ostream,
                                                *kIndent.p(),
                                            ),
                                            c"let ".as_ptr(),
                                        ),
                                        &raw const variable,
                                    ),
                                    c" = ca_.variable(Rep::".as_ptr(),
                                ),
                                {
                                    rt::ok!(RepresentationOf(
                                        t_4.p(),
                                        *vector_const_Type_ptr::op_index_const(
                                            &raw const (*LabelDeclarationVector::op_index(labels, i)).types,
                                            j
                                        )
                                    ));
                                    t_4.live()
                                },
                            ),
                            c");\n".as_ptr(),
                        )
                    };
                    {
                        rt::temp!(t_5, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut args, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_5.p(),
                                &raw const variable,
                                c".p()".as_ptr(),
                            );
                            t_5.live()
                        });
                    }
                }
                j = j.wrapping_add(1);
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let ".as_ptr()),
                    vector_string::__Cr_op_index_usize_17402(&raw mut label_names, i),
                ),
                c" = ca_.label();\n".as_ptr(),
            );
            i = i.wrapping_add(1);
        }
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        rt::ok!(Self::EmitMacroCall(
            this,
            (*instruction).macro_,
            &mut rt::scoped(vector_string::__Cr_new_vector_string_ref_06d32(&raw mut args)).0,
            &raw const results
        ));
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            return_type,
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallCsaMacroAndBranchInstruction::GetExceptionObjectDefinition(instruction)),
        );
        if (*instruction).return_continuation.to_bool() {
            Self::EmitGoto(
                this,
                *optional_Block_ptr::op_deref_const(&raw const (*instruction).return_continuation),
                stack,
                &raw const results,
            );
        }
        let mut i: usize = 0;
        while i < vector_string::__Cr_size_const_63bba(&raw const label_names) {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"if ca_.bind_label(".as_ptr()),
                    vector_string::__Cr_op_index_usize_17402(&raw mut label_names, i),
                ),
                c") {\n".as_ptr(),
            );
            string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
            Self::EmitGoto(
                this,
                *vector_Block_ptr::op_index_const(&raw const (*instruction).label_blocks, i),
                stack,
                vector_vector_string::op_index(&raw mut label_values, i),
            );
            string::resize(&raw mut (*this).indent_, string::size(&raw const (*this).indent_).wrapping_sub(4));
            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"}\n".as_ptr());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn EmitInstruction_MakeLazyNodeInstruction_ref(
        this: *mut Self,
        instruction: *const MakeLazyNodeInstruction,
        stack: *mut Stack_string,
    ) {
        let mut args = rt::room!(vector_string);
        {
            rt::temp!(t_1, vector_string);
            rt::ok!(Self::ProcessArguments(
                &raw mut args,
                this,
                &raw const (*Callable::signature((*instruction).macro_ as *const Callable)).parameter_types.types,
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
        let mut result = rt::room!(string);
        TorqueCodeGenerator::DefinitionToVariable(
            &raw mut result,
            this as *mut TorqueCodeGenerator,
            &MakeLazyNodeInstruction::GetValueDefinition(instruction),
        );
        let _result = rt::guard(&raw mut result);
        {
            rt::temp!(t_2, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const result);
                t_2.live()
            });
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        (&raw mut (*this).declarations_ as *mut u8).add(16) as *mut ostream,
                        *kIndent.p(),
                    ),
                    c"let mut ".as_ptr(),
                ),
                &raw const result,
            ),
            c" = NOT_LAZY;\n".as_ptr(),
        );
        {
            rt::temp!(t_3, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const result),
                        c" = lazy(move || ".as_ptr(),
                    ),
                    {
                        rt::ok!(Self::MacroCall(t_3.p(), (*instruction).macro_, &raw const args));
                        t_3.live()
                    },
                ),
                c");\n".as_ptr(),
            )
        };
    }

    pub unsafe fn EmitInstruction_CallBuiltinInstruction_ref(
        this: *mut Self,
        instruction: *const CallBuiltinInstruction,
        stack: *mut Stack_string,
    ) {
        let mut arguments = rt::room!(vector_string);
        Stack_string::PopMany(&raw mut arguments, stack, (*instruction).argc);
        let _arguments = rt::guard(&raw mut arguments);
        if !rt::ok!(Signature::HasContextParameter(Callable::signature((*instruction).builtin as *const Callable))) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    &raw mut arguments,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_begin_723fd(&raw mut arguments),
                    ),
                    {
                        string::ctor_0(t_1.p(), c"NONE".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                )
            };
        }
        let mut call = rt::room!(string);
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_6, string);
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut call,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"(".as_ptr(), {
                                        RustBorder::BuiltinId(
                                            t_5.p(),
                                            Callable::ExternalName((*instruction).builtin as *const Callable),
                                        );
                                        t_5.live()
                                    });
                                    t_4.live()
                                },
                                c", &[".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            Join(t_6.p(), &raw const arguments);
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"]);\n".as_ptr(),
            );
        }
        let _call = rt::guard(&raw mut call);
        if (*instruction).is_tailcall {
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    Self::Line(this),
                    if Builtin::IsJavaScript((*instruction).builtin) {
                        c"ca_.tail_call_js_builtin".as_ptr()
                    } else {
                        c"ca_.tail_call_builtin".as_ptr()
                    },
                ),
                &raw const call,
            );
            return;
        }
        let mut result_types = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(
            &raw mut result_types,
            (*Callable::signature((*instruction).builtin as *const Callable)).return_type
        ));
        let _result_types = rt::guard(&raw mut result_types);
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_CallBuiltinInstruction(
            &raw mut results,
            this,
            instruction,
            vector_const_Type_ptr::size(&raw const result_types),
        );
        let _results = rt::guard(&raw mut results);
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        let mut pre_call_stack = rt::room!(Stack_string);
        Stack_string::ctor(&raw mut pre_call_stack, stack);
        let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
        Stack_string::PushMany(stack, &raw const results);
        match vector_string::__Cr_size_const_63bba(&raw const results) {
            0 => {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.call_builtin_void".as_ptr()),
                    &raw const call,
                );
            }
            1 => {
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            Self::Line(this),
                            vector_string::__Cr_op_index_usize_const_2ca33(&raw const results, 0),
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
                    rt::temp!(t_7, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        &raw mut pair,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_7.p(),
                                vector_string::__Cr_op_index_usize_const_2ca33(&raw const results, 0),
                                c"_and_".as_ptr(),
                            );
                            t_7.live()
                        },
                        vector_string::__Cr_op_index_usize_const_2ca33(&raw const results, 1),
                    );
                }
                let _pair = rt::guard(&raw mut pair);
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"let ".as_ptr()),
                            &raw const pair,
                        ),
                        c" = ca_.call_builtin".as_ptr(),
                    ),
                    &raw const call,
                );
                let mut i: usize = 0;
                while i < vector_string::__Cr_size_const_63bba(&raw const results) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            Self::Line(this),
                                            vector_string::__Cr_op_index_usize_const_2ca33(&raw const results, i),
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
                    i = i.wrapping_add(1);
                }
            }
        }
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            if vector_const_Type_ptr::empty(&raw const result_types) {
                rt::ok!(TypeOracle::GetVoidType())
            } else {
                *vector_const_Type_ptr::op_index_const(&raw const result_types, 0)
            },
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallBuiltinInstruction::GetExceptionObjectDefinition(instruction)),
        );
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
        if !rt::ok!(BuiltinPointerType::HasContextParameter((*instruction).type_)) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
                    &raw mut arguments,
                    __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(
                        vector_string::__Cr_begin_723fd(&raw mut arguments),
                    ),
                    {
                        string::ctor_0(t_1.p(), c"NONE".as_ptr(), rt::zeroed!(allocator_i8));
                        t_1.live()
                    },
                )
            };
        }
        let mut result = rt::room!(string);
        Self::DefineNode(&raw mut result, this, &CallBuiltinPointerInstruction::GetValueDefinition(instruction, 0));
        let _result = rt::guard(&raw mut result);
        {
            rt::temp!(t_2, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_2.p(), &raw const result);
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
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const result),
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
                        Join(t_3.p(), &raw const arguments);
                        t_3.live()
                    },
                ),
                c"]);\n".as_ptr(),
            )
        };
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
        let mut id = rt::room!(string);
        {
            rt::temp!(t_1, string);
            rt::ok!(RustBorder::Enumerator(&raw mut id, {
                op_add_i8_char_traits_i8_allocator_i8(
                    t_1.p(),
                    c"Runtime::k".as_ptr(),
                    Callable::ExternalName((*instruction).runtime_function as *const Callable),
                );
                t_1.live()
            }));
        }
        let _id = rt::guard(&raw mut id);
        let mut call = rt::room!(string);
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_5, string);
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut call,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"(".as_ptr(), &raw const id);
                                    t_4.live()
                                },
                                c", &[".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            Join(t_5.p(), &raw const arguments);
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
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.tail_call_runtime".as_ptr()),
                &raw const call,
            );
            return;
        }
        let mut results = rt::room!(vector_string);
        Self::DefineNodes_CallRuntimeInstruction(
            &raw mut results,
            this,
            instruction,
            if Type::IsNever(return_type) { 0 } else { rt::ok!(LoweredSlotCount(return_type)) },
        );
        let _results = rt::guard(&raw mut results);
        let mut catch_name = rt::room!(string);
        Self::PreCallableExceptionPreparation(&raw mut catch_name, this, (*instruction).catch_block);
        let _catch_name = rt::guard(&raw mut catch_name);
        let mut pre_call_stack = rt::room!(Stack_string);
        Stack_string::ctor(&raw mut pre_call_stack, stack);
        let _pre_call_stack = rt::guard(&raw mut pre_call_stack);
        Stack_string::PushMany(stack, &raw const results);
        {
            rt::temp!(t_6, string);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), {
                        Self::Assignment(t_6.p(), &raw const results);
                        t_6.live()
                    }),
                    c"ca_.call_runtime".as_ptr(),
                ),
                &raw const call,
            )
        };
        if Type::IsNever(return_type) {
            op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.unreachable();\n".as_ptr());
        }
        Self::PostCallableExceptionPreparation(
            this,
            &raw const catch_name,
            return_type,
            (*instruction).catch_block,
            &raw const pre_call_stack,
            &rt::ok!(CallRuntimeInstruction::GetExceptionObjectDefinition(instruction)),
        );
    }

    pub unsafe fn EmitInstruction_BranchInstruction_ref(
        this: *mut Self,
        instruction: *const BranchInstruction,
        stack: *mut Stack_string,
    ) {
        let mut condition = rt::room!(string);
        Stack_string::Pop(&raw mut condition, stack);
        let _condition = rt::guard(&raw mut condition);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_7, vector_string);
            rt::temp!(t_3, vector_string);
            rt::temp!(t_2, string);
            rt::temp!(t_4, string);
            rt::temp!(t_8, vector_string);
            rt::temp!(t_6, vector_string);
            rt::temp!(t_5, string);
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
                                                        Self::Line(this),
                                                        c"ca_.branch(".as_ptr(),
                                                    ),
                                                    &raw const condition,
                                                ),
                                                c", ".as_ptr(),
                                            ),
                                            {
                                                TorqueCodeGenerator::BlockName(
                                                    t_1.p(),
                                                    this as *mut TorqueCodeGenerator,
                                                    (*instruction).if_true,
                                                );
                                                t_1.live()
                                            },
                                        ),
                                        c", &[".as_ptr(),
                                    ),
                                    {
                                        Join(t_2.p(), {
                                            Self::PhiInputs(t_3.p(), (*instruction).if_true, stack, {
                                                *t_7.p() = vector_string::__Cr_new_47bef();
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
                                TorqueCodeGenerator::BlockName(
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
                        Join(t_5.p(), {
                            Self::PhiInputs(t_6.p(), (*instruction).if_false, stack, {
                                *t_8.p() = vector_string::__Cr_new_47bef();
                                t_8.live()
                            });
                            t_6.live()
                        });
                        t_5.live()
                    },
                ),
                c"]);\n".as_ptr(),
            )
        };
    }

    pub unsafe fn EmitInstruction_ConstexprBranchInstruction_ref(
        this: *mut Self,
        instruction: *const ConstexprBranchInstruction,
        stack: *mut Stack_string,
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"if ".as_ptr()),
                &raw const (*instruction).condition,
            ),
            c" {\n".as_ptr(),
        );
        string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
        Self::EmitGoto(this, (*instruction).if_true, stack, &rt::scoped(vector_string::__Cr_new_47bef()).0);
        string::resize(&raw mut (*this).indent_, string::size(&raw const (*this).indent_).wrapping_sub(4));
        op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"} else {\n".as_ptr());
        string::op_add_assign_i8_ptr(&raw mut (*this).indent_, *kIndent.p());
        Self::EmitGoto(this, (*instruction).if_false, stack, &rt::scoped(vector_string::__Cr_new_47bef()).0);
        string::resize(&raw mut (*this).indent_, string::size(&raw const (*this).indent_).wrapping_sub(4));
        op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"}\n".as_ptr());
    }

    pub unsafe fn EmitInstruction(this: *mut Self, instruction: *const GotoInstruction, stack: *mut Stack_string) {
        Self::EmitGoto(this, (*instruction).destination, stack, &rt::scoped(vector_string::__Cr_new_47bef()).0);
    }

    pub unsafe fn EmitInstruction_GotoExternalInstruction_ref(
        this: *mut Self,
        instruction: *const GotoExternalInstruction,
        stack: *mut Stack_string,
    ) {
        let range_1 = Reversed_const_vector_string(&raw const (*instruction).variable_names);
        let mut begin_1: reverse_iterator___wrap_iter_const_string_ptr = range_1.begin();
        let end_1: reverse_iterator___wrap_iter_const_string_ptr = range_1.end();
        while op_ne_97f9(begin_1, end_1) {
            let variable: *const string = begin_1.op_deref();
            {
                rt::temp!(t_1, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"set(".as_ptr()),
                                variable,
                            ),
                            c", ".as_ptr(),
                        ),
                        {
                            Stack_string::Pop(t_1.p(), stack);
                            t_1.live()
                        },
                    ),
                    c");\n".as_ptr(),
                )
            };
            reverse_iterator___wrap_iter_const_string_ptr::op_inc(&raw mut begin_1);
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.goto_label(".as_ptr()),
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
        let mut values = rt::room!(string);
        {
            rt::temp!(t_1, vector_string);
            Join(&raw mut values, {
                Stack_string::PopMany(t_1.p(), stack, (*instruction).count);
                t_1.live()
            });
        }
        let _values = rt::guard(&raw mut values);
        if *optional_Kind::op_deref(&raw mut (*this).linkage_) as i32 == Builtin::kVarArgsJavaScript as i32 {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"arguments.pop_and_return(".as_ptr()),
                    &raw const values,
                ),
                c");\n".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.return_(&[".as_ptr()),
                    &raw const values,
                ),
                c"]);\n".as_ptr(),
            );
        }
    }

    pub unsafe fn EmitInstruction_PrintErrorInstruction_ref(
        this: *mut Self,
        instruction: *const PrintErrorInstruction,
        stack: *mut Stack_string,
    ) {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.print_error(".as_ptr()),
                    {
                        RustBorder::StringLiteral(t_1.p(), {
                            StringLiteralQuote(t_2.p(), &raw const (*instruction).message);
                            t_2.live()
                        });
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
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.unreachable();\n".as_ptr());
            }
            abort_instruction_kind::kDebugBreak => {
                op_shl_char_traits_i8_i8_ptr(Self::Line(this), c"ca_.debug_break();\n".as_ptr());
            }
            abort_instruction_kind::kAssertionFailure => {
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_1, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                Self::Line(this),
                                                c"ca_.fail_assert(".as_ptr(),
                                            ),
                                            {
                                                RustBorder::StringLiteral(t_1.p(), {
                                                    StringLiteralQuote(t_2.p(), &raw const (*instruction).message);
                                                    t_2.live()
                                                });
                                                t_1.live()
                                            },
                                        ),
                                        c", ".as_ptr(),
                                    ),
                                    {
                                        RustBorder::StringLiteral(t_3.p(), {
                                            StringLiteralQuote(
                                                t_4.p(),
                                                SourceFileMap::PathFromV8Root((*instruction).pos.source),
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
        TorqueCodeGenerator::SetDefinitionVariable(
            this as *mut TorqueCodeGenerator,
            &UnsafeCastInstruction::GetValueDefinition(instruction),
            Stack_string::Top(stack),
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
        let mut result = rt::room!(string);
        Self::DefineNode(&raw mut result, this, &LoadReferenceInstruction::GetValueDefinition(instruction));
        let _result = rt::guard(&raw mut result);
        let mut offset = rt::room!(string);
        Stack_string::Pop(&raw mut offset, stack);
        let _offset = rt::guard(&raw mut offset);
        let mut object = rt::room!(string);
        Stack_string::Pop(&raw mut object, stack);
        let _object = rt::guard(&raw mut object);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result);
                t_1.live()
            });
        }
        {
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            rt::temp!(t_2, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const result),
                                        c" = ".as_ptr(),
                                    ),
                                    {
                                        RustBorder::TypedFunction(
                                            t_2.p(),
                                            {
                                                string::ctor_0(
                                                    t_3.p(),
                                                    c"LoadReference".as_ptr(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_3.live()
                                            },
                                            {
                                                rt::ok!(Type::GetGeneratedTNodeTypeName(t_4.p(), (*instruction).type_));
                                                t_4.live()
                                            },
                                        );
                                        t_2.live()
                                    },
                                ),
                                c"(state_, ".as_ptr(),
                            ),
                            &raw const object,
                        ),
                        c", ".as_ptr(),
                    ),
                    &raw const offset,
                ),
                c");\n".as_ptr(),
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
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_1, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), {
                                            RustBorder::TypedFunction(
                                                t_1.p(),
                                                {
                                                    string::ctor_0(
                                                        t_2.p(),
                                                        c"StoreReference".as_ptr(),
                                                        rt::zeroed!(allocator_i8),
                                                    );
                                                    t_2.live()
                                                },
                                                {
                                                    rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                        t_3.p(),
                                                        (*instruction).type_
                                                    ));
                                                    t_3.live()
                                                },
                                            );
                                            t_1.live()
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
            )
        };
    }
}

// How a bit field lies in the word of its struct.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitFieldPlace {
    pub is_smi: bool,
    pub is_word: bool,
    pub is_field_word: bool,
    // Its offset and its size.
    pub text: string,
}

impl rt::Destroy for BitFieldPlace {
    #[inline(always)]
    unsafe fn destroy(this: *mut BitFieldPlace) { BitFieldPlace::dtor(this) }
}

impl BitFieldPlace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).text); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, struct_type: *const Type, field: *const BitField) {
        (*this).is_smi = Type::MatchUnaryGeneric(struct_type, rt::ok!(TypeOracle::GetSmiTaggedGeneric()))
            .base
            .base
            .base
            .base
            .base
            .has_value();
        (*this).is_word = (*this).is_smi || rt::ok!(IsPointerSizeIntegralType(struct_type));
        (*this).is_field_word = rt::ok!(IsPointerSizeIntegralType((*field).name_and_type.type_));
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                &raw mut (*this).text,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            to_string_i32(
                                t_2.p(),
                                (*field).offset.wrapping_add(if (*this).is_smi {
                                    TargetArchitecture::SmiTagAndShiftSize()
                                } else {
                                    0
                                }),
                            );
                            t_2.live()
                        },
                        c", ".as_ptr(),
                    );
                    t_1.live()
                },
                {
                    to_string_i32(t_3.p(), (*field).num_bits);
                    t_3.live()
                },
            );
        }
    }
}

impl RustGenerator {
    pub unsafe fn EmitInstruction_LoadBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const LoadBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        let mut place = rt::room!(BitFieldPlace);
        rt::ok!(BitFieldPlace::ctor(
            &raw mut place,
            (*instruction).bit_field_struct_type,
            &raw const (*instruction).bit_field
        ));
        let _place = rt::guard(&raw mut place);
        let mut result = rt::room!(string);
        Self::DefineNode(&raw mut result, this, &LoadBitFieldInstruction::GetValueDefinition(instruction));
        let _result = rt::guard(&raw mut result);
        let mut word = rt::room!(string);
        Stack_string::Pop(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result);
                t_1.live()
            });
        }
        if place.is_smi {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut word, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                c"ca_.bitcast_smi_to_word(".as_ptr(),
                                &raw const word,
                            );
                            t_3.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const result),
                                    c" = ca_.".as_ptr(),
                                ),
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

    pub unsafe fn EmitInstruction_StoreBitFieldInstruction_ref(
        this: *mut Self,
        instruction: *const StoreBitFieldInstruction,
        stack: *mut Stack_string,
    ) {
        let mut place = rt::room!(BitFieldPlace);
        rt::ok!(BitFieldPlace::ctor(
            &raw mut place,
            (*instruction).bit_field_struct_type,
            &raw const (*instruction).bit_field
        ));
        let _place = rt::guard(&raw mut place);
        let mut result = rt::room!(string);
        Self::DefineNode(&raw mut result, this, &StoreBitFieldInstruction::GetValueDefinition(instruction));
        let _result = rt::guard(&raw mut result);
        let mut value = rt::room!(string);
        Stack_string::Pop(&raw mut value, stack);
        let _value = rt::guard(&raw mut value);
        let mut word = rt::room!(string);
        Stack_string::Pop(&raw mut word, stack);
        let _word = rt::guard(&raw mut word);
        {
            rt::temp!(t_1, string);
            Stack_string::Push(stack, {
                string::__Cr_ctor_string_ref_366d5(t_1.p(), &raw const result);
                t_1.live()
            });
        }
        if place.is_smi {
            {
                rt::temp!(t_3, string);
                rt::temp!(t_2, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut word, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                c"ca_.bitcast_smi_to_word(".as_ptr(),
                                &raw const word,
                            );
                            t_3.live()
                        },
                        c")".as_ptr(),
                    );
                    t_2.live()
                })
            };
        }
        let mut update = rt::room!(string);
        {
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
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut update,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_7.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_8.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_9.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_10.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_11.p(), {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_12.p(), {
                                                    string::ctor_0(t_13.p(), c"ca_.".as_ptr(), rt::zeroed!(allocator_i8));
                                                    t_13.live()
                                                }, if place.is_word {
                                                    if place.is_field_word { c"update_word".as_ptr() } else { c"update_word32_in_word".as_ptr() }
                                                } else if place.is_field_word { c"update_word_in_word32".as_ptr() } else { c"update_word32".as_ptr() });
                                                t_12.live()
                                            }, c"(".as_ptr());
                                            t_11.live()
                                        }, &raw const place.text);
                                        t_10.live()
                                    }, c", ".as_ptr());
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
        if place.is_smi {
            {
                rt::temp!(t_15, string);
                rt::temp!(t_14, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut update, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_14.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_15.p(),
                                c"ca_.bitcast_word_to_smi(".as_ptr(),
                                &raw const update,
                            );
                            t_15.live()
                        },
                        c")".as_ptr(),
                    );
                    t_14.live()
                })
            };
        }
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(Self::Line(this), &raw const result),
                    c" = ".as_ptr(),
                ),
                &raw const update,
            ),
            c";\n".as_ptr(),
        );
    }
}

pub static kNode: rt::Const<*const i8> = rt::Const::new(c"compiler::Node*".as_ptr());

pub unsafe fn CType_ConstexprKind(kind: ConstexprKind) -> *const i8 {
    match kind {
        constexpr_kind::kInteger => return c"intptr_t".as_ptr(),
        constexpr_kind::kLiteral => return c"__int128".as_ptr(),
        constexpr_kind::kBool => return c"bool".as_ptr(),
        constexpr_kind::kFloat => return c"double".as_ptr(),
        constexpr_kind::kString => return c"const char*".as_ptr(),
        _ => {}
    }
    rt::unreachable()
}

pub unsafe fn CType(type_: *const Type) -> *const i8 { CType_ConstexprKind(rt::ok!(KindOf(type_))) }

// Functions of the border have parameters that C has too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BorderSignature {
    pub parameters_: vector_string,
    pub count_: usize,
}

impl rt::Destroy for BorderSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut BorderSignature) { BorderSignature::dtor(this) }
}

impl BorderSignature {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters_: vector_string::__Cr_new_47bef(), count_: 0 } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_string::__Cr_dtor_81355(&raw mut (*this).parameters_); }

    // Adds the parameters for one of C++'s, and returns the value of that.
    #[inline]
    pub unsafe fn AddParameter(ret: *mut string, this: *mut Self, type_: *const Type) {
        if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                rt::ok!(Self::FromRust(ret, type_, {
                    Self::Add(
                        t_1.p(),
                        this,
                        {
                            string::ctor_0(t_2.p(), rt::ok!(CType(type_)), rt::zeroed!(allocator_i8));
                            t_2.live()
                        },
                        {
                            string::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                    );
                    t_1.live()
                }));
            }
            return;
        }
        let mut result = rt::ok!(MatchLazy(type_));
        if result.to_bool() {
            let mut name = rt::room!(string);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_5, string);
                Self::Add(
                    &raw mut name,
                    this,
                    {
                        string::ctor_0(t_4.p(), c"const torque_runtime::LazyNode*".as_ptr(), rt::zeroed!(allocator_i8));
                        t_4.live()
                    },
                    {
                        string::ctor_0(t_5.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        t_5.live()
                    },
                );
            }
            let _name = rt::guard(&raw mut name);
            let mut type_name = rt::room!(string);
            rt::ok!(Type::GetGeneratedTNodeTypeName(
                &raw mut type_name,
                *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut result)
            ));
            let _type_name = rt::guard(&raw mut type_name);
            {
                rt::temp!(t_12, string);
                rt::temp!(t_11, string);
                rt::temp!(t_10, string);
                rt::temp!(t_9, string);
                rt::temp!(t_8, string);
                rt::temp!(t_7, string);
                rt::temp!(t_6, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_6.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_7.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                            t_8.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_9.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_10.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_11.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8(t_12.p(), c"std::function<TNode<".as_ptr(), &raw const type_name);
                                            t_12.live()
                                        }, c">()>([=] { return TNode<".as_ptr());
                                        t_11.live()
                                    }, &raw const type_name);
                                                        t_10.live()
                                                    },
                                                    c">::UncheckedCast(".as_ptr(),
                                                );
                                                t_9.live()
                                            },
                                            &raw const name,
                                        );
                                        t_8.live()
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
        let mut struct_type = Type::StructSupertype(type_);
        if struct_type.to_bool() {
            let mut fields = vector_string::__Cr_new_47bef();
            let _fields = rt::guard(&raw mut fields);
            let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
                *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
            ));
            for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
                {
                    rt::temp!(t_13, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut fields, {
                        rt::ok!(Self::AddParameter(t_13.p(), this, (*field).name_and_type.type_));
                        t_13.live()
                    });
                }
            }
            {
                rt::temp!(t_16, string);
                rt::temp!(t_15, string);
                rt::temp!(t_17, string);
                rt::temp!(t_14, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_14.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_15.p(),
                                    {
                                        rt::ok!(Type::GetGeneratedTypeName(
                                            t_16.p(),
                                            *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                                                as *const Type
                                        ));
                                        t_16.live()
                                    },
                                    c"{".as_ptr(),
                                );
                                t_15.live()
                            },
                            {
                                Join(t_17.p(), &raw const fields);
                                t_17.live()
                            },
                        );
                        t_14.live()
                    },
                    c"}".as_ptr(),
                );
            }
            return;
        }
        {
            rt::temp!(t_19, string);
            rt::temp!(t_20, string);
            rt::temp!(t_18, string);
            rt::ok!(Self::Typed(ret, type_, {
                Self::Add(
                    t_18.p(),
                    this,
                    {
                        string::ctor_0(t_19.p(), *kNode.p(), rt::zeroed!(allocator_i8));
                        t_19.live()
                    },
                    {
                        string::ctor_0(t_20.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        t_20.live()
                    },
                );
                t_18.live()
            }));
        }
    }

    #[inline]
    pub unsafe fn AddLabels(this: *mut Self, labels: *const LabelDeclarationVector, arguments: *mut vector_string) {
        for label in
            rt::each(LabelDeclarationVector::begin(labels).__i_, LabelDeclarationVector::end_const(labels).__i_)
        {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_dcb97(arguments, {
                    Self::Add(
                        t_1.p(),
                        this,
                        {
                            string::ctor_0(
                                t_2.p(),
                                c"compiler::CodeAssemblerLabel*".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_2.live()
                        },
                        {
                            string::ctor_0(t_3.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                            t_3.live()
                        },
                    );
                    t_1.live()
                });
            }
            for type_ in rt::values(
                vector_const_Type_ptr::begin_const(&raw const (*label).types).__i_,
                vector_const_Type_ptr::end_const(&raw const (*label).types).__i_,
            ) {
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, string);
                    rt::temp!(t_10, string);
                    rt::temp!(t_11, string);
                    rt::temp!(t_9, string);
                    rt::temp!(t_5, string);
                    rt::temp!(t_4, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(arguments, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_4.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                    t_5.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_6.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_3740(
                                                    t_7.p(),
                                                    c"static_cast<compiler::TypedCodeAssemblerVariable<".as_ptr(),
                                                    {
                                                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_8.p(), type_));
                                                        t_8.live()
                                                    },
                                                );
                                                t_7.live()
                                            },
                                            c">*>(".as_ptr(),
                                        );
                                        t_6.live()
                                    },
                                    {
                                        Self::Add(
                                            t_9.p(),
                                            this,
                                            {
                                                string::ctor_0(
                                                    t_10.p(),
                                                    c"compiler::CodeAssemblerVariable*".as_ptr(),
                                                    rt::zeroed!(allocator_i8),
                                                );
                                                t_10.live()
                                            },
                                            {
                                                string::ctor_0(t_11.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                                                t_11.live()
                                            },
                                        );
                                        t_9.live()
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
    pub unsafe fn Add(ret: *mut string, this: *mut Self, type_: *const string, name: *mut string) {
        if string::empty(name) {
            {
                rt::temp!(t_2, string);
                rt::temp!(t_1, string);
                string::__Cr_op_assign_string_ref_7549b(name, {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"p_".as_ptr(), {
                        to_string_usize(t_2.p(), {
                            let v_3 = (*this).count_;
                            (*this).count_ = v_3.wrapping_add(1);
                            v_3
                        });
                        t_2.live()
                    });
                    t_1.live()
                })
            };
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut (*this).parameters_, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_4.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_5.p(), type_, c" ".as_ptr());
                        t_5.live()
                    },
                    name,
                );
                t_4.live()
            });
        }
        string::__Cr_ctor_string_ref_c350e(ret, name);
    }

    #[inline]
    pub unsafe fn text(ret: *mut string, this: *const Self) {
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(
                        t_1.p(),
                        c"(compiler::CodeAssemblerState* state_".as_ptr(),
                        {
                            if vector_string::__Cr_empty_const_5d452(&raw const (*this).parameters_) {
                                string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                            } else {
                                op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c", ".as_ptr(), {
                                    Join(t_3.p(), &raw const (*this).parameters_);
                                    t_3.live()
                                });
                            }
                            t_2.live()
                        },
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn Typed(ret: *mut string, type_: *const Type, node: *const string) {
        {
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"TNode<".as_ptr(), {
                                        rt::ok!(Type::GetGeneratedTNodeTypeName(t_4.p(), type_));
                                        t_4.live()
                                    });
                                    t_3.live()
                                },
                                c">::UncheckedCast(".as_ptr(),
                            );
                            t_2.live()
                        },
                        node,
                    );
                    t_1.live()
                },
                c")".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn FromRust(ret: *mut string, type_: *const Type, value: *const string) {
        let mut name = rt::room!(string);
        rt::ok!(Type::TagglifiedCppTypeName(&raw mut name, type_));
        let _name = rt::guard(&raw mut name);
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, rt::ok!(CType(type_))) {
            string::__Cr_ctor_string_ref_366d5(ret, value);
            return;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const name, c"int31_t".as_ptr()) {
            {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"int31_t(static_cast<int>(".as_ptr(), value);
                        t_1.live()
                    },
                    c"))".as_ptr(),
                );
            }
            return;
        }
        if rt::ok!(KindOf(type_)) == constexpr_kind::kLiteral {
            {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"torque_runtime::ToLiteral(".as_ptr(), value);
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
            }
            return;
        }
        {
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            rt::temp!(t_3, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_4.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8(
                                        t_5.p(),
                                        c"static_cast<".as_ptr(),
                                        &raw const name,
                                    );
                                    t_5.live()
                                },
                                c">(".as_ptr(),
                            );
                            t_4.live()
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
    pub unsafe fn ToRust_ConstexprKind(ret: *mut string, kind: ConstexprKind, value: *const string) {
        match kind {
            constexpr_kind::kInteger => {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"static_cast<intptr_t>(".as_ptr(), value);
                        t_1.live()
                    },
                    c")".as_ptr(),
                );
            }
            constexpr_kind::kLiteral => {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"torque_runtime::ToInt128(".as_ptr(), value);
                        t_2.live()
                    },
                    c")".as_ptr(),
                );
            }
            _ => {
                string::__Cr_ctor_string_ref_366d5(ret, value);
            }
        }
    }

    #[inline]
    pub unsafe fn ToRust(ret: *mut string, type_: *const Type, value: *const string) {
        Self::ToRust_ConstexprKind(ret, rt::ok!(KindOf(type_)), value);
    }
}

// The nodes of a struct `value`.
pub unsafe fn NodesOf(ret: *mut vector_string, type_: *const Type, value: *const string) {
    let mut struct_type = Type::StructSupertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t_1, [string; 1]);
            vector_string::__Cr_ctor_initializer_list_string_bb016(
                ret,
                initializer_list_string {
                    __begin_: {
                        let a_2 = t_1.p() as *mut string;
                        string::__Cr_ctor_string_ref_366d5(a_2, value);
                        t_1.live()
                    } as *const string,
                    __size_: 1,
                },
            );
        }
        return;
    }
    *ret = vector_string::__Cr_new_47bef();
    let _nodes = rt::guard(ret);
    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
    ));
    for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
        {
            let mut range_2 = rt::room!(vector_string);
            {
                rt::temp!(t_4, string);
                rt::temp!(t_3, string);
                rt::ok!(NodesOf(&raw mut range_2, (*field).name_and_type.type_, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_3.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_4.p(), value, c".".as_ptr());
                            t_4.live()
                        },
                        &raw const (*field).name_and_type.name,
                    );
                    t_3.live()
                }));
            }
            let ___range4 = rt::guard(&raw mut range_2);
            for node in rt::each(
                vector_string::__Cr_begin_723fd(&raw mut range_2).__i_,
                vector_string::__Cr_end_98c2f(&raw mut range_2).__i_,
            ) {
                vector_string::__Cr_push_back_string_ref_dcb97(ret, node);
            }
        }
    }
    _nodes.forget();
}

// A struct of the next nodes in an array `nodes`.
pub unsafe fn StructOf(ret: *mut string, type_: *const Type, next: *mut usize) {
    let mut struct_type = Type::StructSupertype(type_);
    if !struct_type.to_bool() {
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            rt::ok!(BorderSignature::Typed(ret, type_, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_2.p(), c"nodes[".as_ptr(), {
                            to_string_usize(t_3.p(), {
                                let v_4 = *next;
                                *next = v_4.wrapping_add(1);
                                v_4
                            });
                            t_3.live()
                        });
                        t_2.live()
                    },
                    c"]".as_ptr(),
                );
                t_1.live()
            }));
        }
        return;
    }
    let mut fields = vector_string::__Cr_new_47bef();
    let _fields = rt::guard(&raw mut fields);
    let range_1: *const vector_Field = rt::ok!(AggregateType::fields(
        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type) as *const AggregateType
    ));
    for field in rt::each(vector_Field::begin_const(range_1).__i_, vector_Field::end_const(range_1).__i_) {
        {
            rt::temp!(t_5, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut fields, {
                rt::ok!(StructOf(t_5.p(), (*field).name_and_type.type_, next));
                t_5.live()
            });
        }
    }
    {
        rt::temp!(t_8, string);
        rt::temp!(t_7, string);
        rt::temp!(t_9, string);
        rt::temp!(t_6, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_6.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_7.p(),
                            {
                                rt::ok!(Type::GetGeneratedTypeName(
                                    t_8.p(),
                                    *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                                        as *const Type
                                ));
                                t_8.live()
                            },
                            c"{".as_ptr(),
                        );
                        t_7.live()
                    },
                    {
                        Join(t_9.p(), &raw const fields);
                        t_9.live()
                    },
                );
                t_6.live()
            },
            c"}".as_ptr(),
        );
    }
}

// The function that calls an extern macro.
pub unsafe fn ExternMacroFunction(ret: *mut string, name: *const string, macro_: *const ExternMacro) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    let mut border = BorderSignature::new();
    let _border = rt::guard(&raw mut border);
    let mut arguments = vector_string::__Cr_new_47bef();
    let _arguments = rt::guard(&raw mut arguments);
    let range_1: *const vector_const_Type_ptr = Signature::types(signature);
    for type_ in
        rt::values(vector_const_Type_ptr::begin_const(range_1).__i_, vector_const_Type_ptr::end_const(range_1).__i_)
    {
        {
            rt::temp!(t_1, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut arguments, {
                rt::ok!(BorderSignature::AddParameter(t_1.p(), &raw mut border, type_));
                t_1.live()
            });
        }
    }
    rt::ok!(BorderSignature::AddLabels(&raw mut border, &raw const (*signature).labels, &raw mut arguments));
    let mut call = rt::room!(string);
    {
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_6, string);
        rt::temp!(t_2, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut call,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_2.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_3.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_4.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                            t_5.p(),
                                            ExternMacro::external_assembler_name(macro_),
                                            c"(state_).".as_ptr(),
                                        );
                                        t_5.live()
                                    },
                                    Callable::ExternalName(macro_ as *const Callable),
                                );
                                t_4.live()
                            },
                            c"(".as_ptr(),
                        );
                        t_3.live()
                    },
                    {
                        Join(t_6.p(), &raw const arguments);
                        t_6.live()
                    },
                );
                t_2.live()
            },
            c")".as_ptr(),
        );
    }
    let _call = rt::guard(&raw mut call);
    let type_ = (*signature).return_type;
    rt::large!(cc, stringstream);
    stringstream::ctor(cc);
    let _cc = rt::guard(cc);
    if Type::IsVoidOrNever(type_) {
        {
            rt::temp!(t_7, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (cc as *mut u8).add(16) as *mut ostream,
                                    c"void ".as_ptr(),
                                ),
                                name,
                            ),
                            {
                                BorderSignature::text(t_7.p(), &raw const border);
                                t_7.live()
                            },
                        ),
                        c" {\n  ".as_ptr(),
                    ),
                    &raw const call,
                ),
                c";\n}\n".as_ptr(),
            )
        };
    } else if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
        {
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (cc as *mut u8).add(16) as *mut ostream,
                                        rt::ok!(CType(type_)),
                                    ),
                                    c" ".as_ptr(),
                                ),
                                name,
                            ),
                            {
                                BorderSignature::text(t_8.p(), &raw const border);
                                t_8.live()
                            },
                        ),
                        c" {\n  return ".as_ptr(),
                    ),
                    {
                        rt::ok!(BorderSignature::ToRust(t_9.p(), type_, &raw const call));
                        t_9.live()
                    },
                ),
                c";\n}\n".as_ptr(),
            )
        };
    } else {
        let mut struct_type = Type::StructSupertype(type_);
        if struct_type.to_bool() {
            let mut nodes = rt::room!(vector_string);
            {
                rt::temp!(t_10, string);
                rt::ok!(NodesOf(&raw mut nodes, type_, {
                    string::ctor_0(t_10.p(), c"result".as_ptr(), rt::zeroed!(allocator_i8));
                    t_10.live()
                }));
            }
            let _nodes = rt::guard(&raw mut nodes);
            if vector_string::__Cr_size_const_63bba(&raw const nodes) > 1 {
                {
                    rt::temp!(t_12, string);
                    rt::temp!(t_13, string);
                    rt::temp!(t_11, string);
                    BorderSignature::Add(
                        t_11.p(),
                        &raw mut border,
                        {
                            string::ctor_0(t_12.p(), c"compiler::Node**".as_ptr(), rt::zeroed!(allocator_i8));
                            t_12.live()
                        },
                        {
                            string::ctor_0(t_13.p(), c"to".as_ptr(), rt::zeroed!(allocator_i8));
                            t_13.live()
                        },
                    );
                    t_11.live()
                };
            }
            {
                rt::temp!(t_14, string);
                rt::temp!(t_15, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (cc as *mut u8).add(16) as *mut ostream,
                                                    if vector_string::__Cr_size_const_63bba(&raw const nodes) == 1 {
                                                        *kNode.p()
                                                    } else {
                                                        c"void".as_ptr()
                                                    },
                                                ),
                                                c" ".as_ptr(),
                                            ),
                                            name,
                                        ),
                                        {
                                            BorderSignature::text(t_14.p(), &raw const border);
                                            t_14.live()
                                        },
                                    ),
                                    c" {\n  ".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTypeName(
                                        t_15.p(),
                                        *optional_const_StructType_ptr::__Cr_op_deref_6ef23(&raw mut struct_type)
                                            as *const Type
                                    ));
                                    t_15.live()
                                },
                            ),
                            c" result = ".as_ptr(),
                        ),
                        &raw const call,
                    ),
                    c";\n".as_ptr(),
                )
            };
            if vector_string::__Cr_size_const_63bba(&raw const nodes) == 1 {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr((cc as *mut u8).add(16) as *mut ostream, c"  return ".as_ptr()),
                        vector_string::__Cr_op_index_usize_const_2ca33(&raw const nodes, 0),
                    ),
                    c";\n".as_ptr(),
                );
            } else {
                let mut i: usize = 0;
                while i < vector_string::__Cr_size_const_63bba(&raw const nodes) {
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(
                                    op_shl_char_traits_i8_i8_ptr(
                                        (cc as *mut u8).add(16) as *mut ostream,
                                        c"  to[".as_ptr(),
                                    ),
                                    i,
                                ),
                                c"] = ".as_ptr(),
                            ),
                            vector_string::__Cr_op_index_usize_const_2ca33(&raw const nodes, i),
                        ),
                        c";\n".as_ptr(),
                    );
                    i = i.wrapping_add(1);
                }
            }
            op_shl_char_traits_i8_i8_ptr((cc as *mut u8).add(16) as *mut ostream, c"}\n".as_ptr());
        } else {
            {
                rt::temp!(t_16, string);
                rt::temp!(t_17, string);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_i8_char_traits_i8_allocator_i8(
                                        op_shl_i8_char_traits_i8_allocator_i8(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    (cc as *mut u8).add(16) as *mut ostream,
                                                    *kNode.p(),
                                                ),
                                                c" ".as_ptr(),
                                            ),
                                            name,
                                        ),
                                        {
                                            BorderSignature::text(t_16.p(), &raw const border);
                                            t_16.live()
                                        },
                                    ),
                                    c" {\n  return ".as_ptr(),
                                ),
                                {
                                    rt::ok!(Type::GetGeneratedTypeName(t_17.p(), type_));
                                    t_17.live()
                                },
                            ),
                            c"{".as_ptr(),
                        ),
                        &raw const call,
                    ),
                    c"};\n}\n".as_ptr(),
                )
            };
        }
    }
    stringstream::str__const(ret, cc);
}

// A member template of CodeStubAssembler for one type.
pub unsafe fn TypedFunctionDefinition(
    ret: *mut string,
    full_name: *const string,
    name: *const string,
    type_: *const string,
) {
    let mut callee = rt::room!(string);
    {
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut callee,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8(
                                    t_3.p(),
                                    c"CodeStubAssembler(state_).".as_ptr(),
                                    name,
                                );
                                t_3.live()
                            },
                            c"<".as_ptr(),
                        );
                        t_2.live()
                    },
                    type_,
                );
                t_1.live()
            },
            c">".as_ptr(),
        );
    }
    let _callee = rt::guard(&raw mut callee);
    let mut reference = rt::room!(string);
    string::ctor_0(
        &raw mut reference,
        c"CodeStubAssembler::Reference{TNode<Object>::UncheckedCast(object), TNode<IntPtrT>::UncheckedCast(offset)}"
            .as_ptr(),
        rt::zeroed!(allocator_i8),
    );
    let _reference = rt::guard(&raw mut reference);
    let mut place = rt::room!(string);
    string::ctor_0(
        &raw mut place,
        c", compiler::Node* object, compiler::Node* offset".as_ptr(),
        rt::zeroed!(allocator_i8),
    );
    let _place = rt::guard(&raw mut place);
    let mut head = rt::room!(string);
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
        &raw mut head,
        full_name,
        c"(compiler::CodeAssemblerState* state_".as_ptr(),
    );
    let _head = rt::guard(&raw mut head);
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"LoadReference".as_ptr()) {
        {
            rt::temp!(t_11, string);
            rt::temp!(t_10, string);
            rt::temp!(t_9, string);
            rt::temp!(t_8, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            rt::temp!(t_4, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_4.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_5.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_6.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_7.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_8.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_9.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_10.p(), {
                                            string::ctor_0(t_11.p(), *kNode.p(), rt::zeroed!(allocator_i8));
                                            t_11.live()
                                        }, c" ".as_ptr());
                                        t_10.live()
                                    }, &raw const head);
                                                            t_9.live()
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
    if op_eq_i8_char_traits_i8_allocator_i8(name, c"StoreReference".as_ptr()) {
        {
            rt::temp!(t_19, string);
            rt::temp!(t_18, string);
            rt::temp!(t_17, string);
            rt::temp!(t_16, string);
            rt::temp!(t_15, string);
            rt::temp!(t_14, string);
            rt::temp!(t_13, string);
            rt::temp!(t_12, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                        t_12.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_13.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_14.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_15.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                        t_16.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_17.p(), {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_18.p(), {
                                            op_add_i8_char_traits_i8_allocator_i8(t_19.p(), c"void ".as_ptr(), &raw const head);
                                            t_19.live()
                                        }, &raw const place);
                                        t_18.live()
                                    }, c", compiler::Node* value) {\n  ".as_ptr());
                                                            t_17.live()
                                                        },
                                                        &raw const callee,
                                                    );
                                                    t_16.live()
                                                },
                                                c"(".as_ptr(),
                                            );
                                            t_15.live()
                                        },
                                        &raw const reference,
                                    );
                                    t_14.live()
                                },
                                c", TNode<".as_ptr(),
                            );
                            t_13.live()
                        },
                        type_,
                    );
                    t_12.live()
                },
                c">::UncheckedCast(value));\n}\n".as_ptr(),
            );
        }
        return;
    }
    {
        rt::temp!(t_24, string);
        rt::temp!(t_23, string);
        rt::temp!(t_22, string);
        rt::temp!(t_21, string);
        rt::temp!(t_20, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                    t_20.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_21.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_22.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_23.p(),
                                            {
                                                if op_eq_i8_char_traits_i8_allocator_i8(
                                                    name,
                                                    c"ClassHasMapConstant".as_ptr(),
                                                ) {
                                                    string::ctor_0(
                                                        t_24.p(),
                                                        c"bool".as_ptr(),
                                                        rt::zeroed!(allocator_i8),
                                                    );
                                                } else {
                                                    string::ctor_0(t_24.p(), *kNode.p(), rt::zeroed!(allocator_i8));
                                                }
                                                t_24.live()
                                            },
                                            c" ".as_ptr(),
                                        );
                                        t_23.live()
                                    },
                                    &raw const head,
                                );
                                t_22.live()
                            },
                            c") {\n  return ".as_ptr(),
                        );
                        t_21.live()
                    },
                    &raw const callee,
                );
                t_20.live()
            },
            c"();\n}\n".as_ptr(),
        );
    }
}

pub unsafe fn ConstantDefinition(ret: *mut string, kind: ConstexprKind, name: *const string, cpp: *const string) {
    {
        rt::temp!(t_6, string);
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_7, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                    t_3.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                            t_4.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_5.p(),
                                                    {
                                                        string::ctor_0(
                                                            t_6.p(),
                                                            c"constexpr ".as_ptr(),
                                                            rt::zeroed!(allocator_i8),
                                                        );
                                                        t_6.live()
                                                    },
                                                    CType_ConstexprKind(kind),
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
                        BorderSignature::ToRust_ConstexprKind(t_7.p(), kind, cpp);
                        t_7.live()
                    },
                );
                t_1.live()
            },
            c";\n".as_ptr(),
        );
    }
}

// Some constants are functions of the assembler.
pub unsafe fn ConstantFunction(ret: *mut string, kind: ConstexprKind, name: *const string, cpp: *const string) {
    {
        rt::temp!(t_5, string);
        rt::temp!(t_4, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, string);
        rt::temp!(t_6, string);
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            ret,
            {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                    t_1.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_2.p(), {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(t_3.p(), {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(t_4.p(), {
                            string::ctor_0(t_5.p(), CType_ConstexprKind(kind), rt::zeroed!(allocator_i8));
                            t_5.live()
                        }, c" ".as_ptr());
                        t_4.live()
                    }, name);
                    t_3.live()
                }, c"(compiler::CodeAssemblerState* state_) {\n  compiler::CodeAssembler ca_(state_);\n  return ".as_ptr());
                        t_2.live()
                    },
                    {
                        BorderSignature::ToRust_ConstexprKind(t_6.p(), kind, cpp);
                        t_6.live()
                    },
                );
                t_1.live()
            },
            c";\n}\n".as_ptr(),
        );
    }
}

// The method of TorqueGeneratedExportedMacrosAssembler that V8's own code
// calls.
pub unsafe fn WriteExportedMacro(cc: *mut ostream, macro_: *const TorqueMacro) {
    let signature: *const Signature = Callable::signature(macro_ as *const Callable);
    // `declared`: the Rust function, as C++ sees it.
    let mut declared = rt::room!(vector_string);
    {
        rt::temp!(t_1, [string; 1]);
        vector_string::__Cr_ctor_initializer_list_string_bb016(
            &raw mut declared,
            initializer_list_string {
                __begin_: {
                    let a_2 = t_1.p() as *mut string;
                    string::ctor_0(a_2, c"compiler::CodeAssemblerState*".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                } as *const string,
                __size_: 1,
            },
        );
    }
    let _declared = rt::guard(&raw mut declared);
    let mut parameters = vector_string::__Cr_new_47bef();
    let _parameters = rt::guard(&raw mut parameters);
    let mut arguments = rt::room!(vector_string);
    {
        rt::temp!(t_3, [string; 1]);
        vector_string::__Cr_ctor_initializer_list_string_bb016(
            &raw mut arguments,
            initializer_list_string {
                __begin_: {
                    let a_4 = t_3.p() as *mut string;
                    string::ctor_0(a_4, c"state_".as_ptr(), rt::zeroed!(allocator_i8));
                    t_3.live()
                } as *const string,
                __size_: 1,
            },
        );
    }
    let _arguments = rt::guard(&raw mut arguments);
    let mut i: usize = 0;
    while i < vector_const_Type_ptr::size(Signature::types(signature)) {
        {
            let type_ = *vector_const_Type_ptr::op_index_const(Signature::types(signature), i);
            let mut name = rt::room!(string);
            {
                rt::temp!(t_5, string);
                op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c"p_".as_ptr(), {
                    to_string_usize(t_5.p(), i);
                    t_5.live()
                });
            }
            let _name = rt::guard(&raw mut name);
            if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                {
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, string);
                    rt::temp!(t_6, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut parameters, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_6.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_7.p(),
                                    {
                                        rt::ok!(Type::TagglifiedCppTypeName(t_8.p(), type_));
                                        t_8.live()
                                    },
                                    c" ".as_ptr(),
                                );
                                t_7.live()
                            },
                            &raw const name,
                        );
                        t_6.live()
                    });
                }
                {
                    rt::temp!(t_9, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                        string::ctor_0(t_9.p(), rt::ok!(CType(type_)), rt::zeroed!(allocator_i8));
                        t_9.live()
                    });
                }
                {
                    rt::temp!(t_10, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut arguments, {
                        rt::ok!(BorderSignature::ToRust(t_10.p(), type_, &raw const name));
                        t_10.live()
                    });
                }
            } else {
                let mut result = rt::ok!(MatchLazy(type_));
                if result.to_bool() {
                    let mut type_name = rt::room!(string);
                    rt::ok!(Type::GetGeneratedTNodeTypeName(
                        &raw mut type_name,
                        *optional_const_Type_ptr::__Cr_op_deref_e21cc(&raw mut result)
                    ));
                    let _type_name = rt::guard(&raw mut type_name);
                    {
                        rt::temp!(t_13, string);
                        rt::temp!(t_12, string);
                        rt::temp!(t_11, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut parameters, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_11.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_12.p(),
                                        {
                                            rt::ok!(Type::GetGeneratedTypeName(t_13.p(), type_));
                                            t_13.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_12.live()
                                },
                                &raw const name,
                            );
                            t_11.live()
                        });
                    }
                    {
                        rt::temp!(t_14, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                            string::ctor_0(
                                t_14.p(),
                                c"const torque_runtime::LazyNode*".as_ptr(),
                                rt::zeroed!(allocator_i8),
                            );
                            t_14.live()
                        });
                    }
                    // It lives until the call is over.
                    {
                        rt::temp!(t_18, string);
                        rt::temp!(t_17, string);
                        rt::temp!(t_16, string);
                        rt::temp!(t_15, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut arguments, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_15.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                        t_16.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                t_17.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8(
                                                        t_18.p(),
                                                        c"torque_runtime::LazyFunction<".as_ptr(),
                                                        &raw const type_name,
                                                    );
                                                    t_18.live()
                                                },
                                                c">(".as_ptr(),
                                            );
                                            t_17.live()
                                        },
                                        &raw const name,
                                    );
                                    t_16.live()
                                },
                                c").get()".as_ptr(),
                            );
                            t_15.live()
                        });
                    }
                } else {
                    {
                        rt::temp!(t_21, string);
                        rt::temp!(t_20, string);
                        rt::temp!(t_19, string);
                        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut parameters, {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                t_19.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_20.p(),
                                        {
                                            rt::ok!(Type::GetGeneratedTypeName(t_21.p(), type_));
                                            t_21.live()
                                        },
                                        c" ".as_ptr(),
                                    );
                                    t_20.live()
                                },
                                &raw const name,
                            );
                            t_19.live()
                        });
                    }
                    {
                        let mut range_1 = rt::room!(vector_string);
                        rt::ok!(NodesOf(&raw mut range_1, type_, &raw const name));
                        let ___range6 = rt::guard(&raw mut range_1);
                        for node in rt::each(
                            vector_string::__Cr_begin_723fd(&raw mut range_1).__i_,
                            vector_string::__Cr_end_98c2f(&raw mut range_1).__i_,
                        ) {
                            {
                                rt::temp!(t_22, string);
                                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                                    string::ctor_0(t_22.p(), *kNode.p(), rt::zeroed!(allocator_i8));
                                    t_22.live()
                                });
                            }
                            vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut arguments, node);
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    for label in rt::each(
        LabelDeclarationVector::begin(&raw const (*signature).labels).__i_,
        LabelDeclarationVector::end_const(&raw const (*signature).labels).__i_,
    ) {
        let mut name = rt::room!(string);
        op_add_i8_char_traits_i8_allocator_i8(&raw mut name, c"label_".as_ptr(), &raw const (*(*label).name).value);
        let _name_2 = rt::guard(&raw mut name);
        {
            rt::temp!(t_23, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut parameters, {
                op_add_i8_char_traits_i8_allocator_i8(
                    t_23.p(),
                    c"compiler::CodeAssemblerLabel* ".as_ptr(),
                    &raw const name,
                );
                t_23.live()
            });
        }
        {
            rt::temp!(t_24, string);
            vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                string::ctor_0(t_24.p(), c"compiler::CodeAssemblerLabel*".as_ptr(), rt::zeroed!(allocator_i8));
                t_24.live()
            });
        }
        vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut arguments, &raw const name);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(&raw const (*label).types) {
            {
                let mut variable = rt::room!(string);
                {
                    rt::temp!(t_25, string);
                    rt::temp!(t_26, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        &raw mut variable,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_25.p(),
                                &raw const name,
                                c"_parameter_".as_ptr(),
                            );
                            t_25.live()
                        },
                        {
                            to_string_usize(t_26.p(), i);
                            t_26.live()
                        },
                    );
                }
                let _variable = rt::guard(&raw mut variable);
                {
                    rt::temp!(t_30, string);
                    rt::temp!(t_29, string);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut parameters, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                            t_27.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_28.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_3740(
                                            t_29.p(),
                                            c"compiler::TypedCodeAssemblerVariable<".as_ptr(),
                                            {
                                                rt::ok!(Type::GetGeneratedTNodeTypeName(
                                                    t_30.p(),
                                                    *vector_const_Type_ptr::op_index_const(
                                                        &raw const (*label).types,
                                                        i
                                                    )
                                                ));
                                                t_30.live()
                                            },
                                        );
                                        t_29.live()
                                    },
                                    c">* ".as_ptr(),
                                );
                                t_28.live()
                            },
                            &raw const variable,
                        );
                        t_27.live()
                    });
                }
                {
                    rt::temp!(t_31, string);
                    vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                        string::ctor_0(
                            t_31.p(),
                            c"compiler::CodeAssemblerVariable*".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_31.live()
                    });
                }
                vector_string::__Cr_push_back_string_ref_4b0a3(&raw mut arguments, &raw const variable);
            }
            i = i.wrapping_add(1);
        }
    }
    let type_ = (*signature).return_type;
    let mut rust_name = rt::room!(string);
    string::__Cr_ctor_string_ref_366d5(&raw mut rust_name, Callable::ExternalName(macro_ as *const Callable));
    let _rust_name = rt::guard(&raw mut rust_name);
    let mut rust_type = rt::room!(string);
    string::ctor_0(&raw mut rust_type, c"void".as_ptr(), rt::zeroed!(allocator_i8));
    let _rust_type = rt::guard(&raw mut rust_type);
    let mut return_type = rt::room!(string);
    string::ctor_0(&raw mut return_type, c"void".as_ptr(), rt::zeroed!(allocator_i8));
    let _return_type = rt::guard(&raw mut return_type);
    let mut body = rt::room!(string);
    string::ctor(&raw mut body);
    let _body = rt::guard(&raw mut body);
    if Type::IsVoidOrNever(type_) {
        {
            rt::temp!(t_35, string);
            rt::temp!(t_34, string);
            rt::temp!(t_36, string);
            rt::temp!(t_33, string);
            rt::temp!(t_32, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut body, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_32.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_33.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_34.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8(
                                            t_35.p(),
                                            c"  torque_rust::".as_ptr(),
                                            &raw const rust_name,
                                        );
                                        t_35.live()
                                    },
                                    c"(".as_ptr(),
                                );
                                t_34.live()
                            },
                            {
                                Join(t_36.p(), &raw const arguments);
                                t_36.live()
                            },
                        );
                        t_33.live()
                    },
                    c");\n".as_ptr(),
                );
                t_32.live()
            })
        };
    } else if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
        string::op_assign_i8_ptr(&raw mut rust_type, rt::ok!(CType(type_)));
        {
            rt::temp!(t_37, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut return_type, {
                rt::ok!(Type::TagglifiedCppTypeName(t_37.p(), type_));
                t_37.live()
            })
        };
        {
            rt::temp!(t_44, string);
            rt::temp!(t_43, string);
            rt::temp!(t_45, string);
            rt::temp!(t_42, string);
            rt::temp!(t_41, string);
            rt::temp!(t_40, string);
            rt::temp!(t_39, string);
            rt::temp!(t_38, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut body, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_38.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_39.p(), c"  return ".as_ptr(), {
                            rt::ok!(BorderSignature::FromRust(t_40.p(), type_, {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                    t_41.p(),
                                    {
                                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                            t_42.p(),
                                            {
                                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                    t_43.p(),
                                                    {
                                                        op_add_i8_char_traits_i8_allocator_i8(
                                                            t_44.p(),
                                                            c"torque_rust::".as_ptr(),
                                                            &raw const rust_name,
                                                        );
                                                        t_44.live()
                                                    },
                                                    c"(".as_ptr(),
                                                );
                                                t_43.live()
                                            },
                                            {
                                                Join(t_45.p(), &raw const arguments);
                                                t_45.live()
                                            },
                                        );
                                        t_42.live()
                                    },
                                    c")".as_ptr(),
                                );
                                t_41.live()
                            }));
                            t_40.live()
                        });
                        t_39.live()
                    },
                    c";\n".as_ptr(),
                );
                t_38.live()
            })
        };
    } else {
        {
            rt::temp!(t_46, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut return_type, {
                rt::ok!(Type::GetGeneratedTypeName(t_46.p(), type_));
                t_46.live()
            })
        };
        let mut lowered = rt::room!(vector_const_Type_ptr);
        rt::ok!(LowerType(&raw mut lowered, type_));
        let _lowered = rt::guard(&raw mut lowered);
        if vector_const_Type_ptr::size(&raw const lowered) > 1 {
            string::op_add_assign_i8_ptr(&raw mut rust_name, c"_to".as_ptr());
            {
                rt::temp!(t_47, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut declared, {
                    string::ctor_0(t_47.p(), c"compiler::Node**".as_ptr(), rt::zeroed!(allocator_i8));
                    t_47.live()
                });
            }
            {
                rt::temp!(t_48, string);
                vector_string::__Cr_push_back_string_ref_dcb97(&raw mut arguments, {
                    string::ctor_0(t_48.p(), c"nodes".as_ptr(), rt::zeroed!(allocator_i8));
                    t_48.live()
                });
            }
            {
                rt::temp!(t_55, string);
                rt::temp!(t_54, string);
                rt::temp!(t_53, string);
                rt::temp!(t_52, string);
                rt::temp!(t_51, string);
                rt::temp!(t_56, string);
                rt::temp!(t_50, string);
                rt::temp!(t_49, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut body, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_49.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_50.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_51.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                                                t_52.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_53.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                                                t_54.p(),
                                                                c"  compiler::Node* nodes[".as_ptr(),
                                                                {
                                                                    to_string_usize(
                                                                        t_55.p(),
                                                                        vector_const_Type_ptr::size(&raw const lowered),
                                                                    );
                                                                    t_55.live()
                                                                },
                                                            );
                                                            t_54.live()
                                                        },
                                                        c"];\n  torque_rust::".as_ptr(),
                                                    );
                                                    t_53.live()
                                                },
                                                &raw const rust_name,
                                            );
                                            t_52.live()
                                        },
                                        c"(".as_ptr(),
                                    );
                                    t_51.live()
                                },
                                {
                                    Join(t_56.p(), &raw const arguments);
                                    t_56.live()
                                },
                            );
                            t_50.live()
                        },
                        c");\n".as_ptr(),
                    );
                    t_49.live()
                })
            };
            let mut next: usize = 0;
            {
                rt::temp!(t_59, string);
                rt::temp!(t_58, string);
                rt::temp!(t_57, string);
                string::op_add_assign_string_ref(&raw mut body, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_57.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_58.p(), c"  return ".as_ptr(), {
                                rt::ok!(StructOf(t_59.p(), type_, &raw mut next));
                                t_59.live()
                            });
                            t_58.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_57.live()
                })
            };
        } else if Type::StructSupertype(type_).to_bool() {
            string::op_assign_i8_ptr(&raw mut rust_type, *kNode.p());
            let mut next: usize = 0;
            {
                rt::temp!(t_65, string);
                rt::temp!(t_64, string);
                rt::temp!(t_66, string);
                rt::temp!(t_63, string);
                rt::temp!(t_62, string);
                rt::temp!(t_67, string);
                rt::temp!(t_61, string);
                rt::temp!(t_60, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut body, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_60.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_61.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_62.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_63.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_64.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8(
                                                                t_65.p(),
                                                                c"  compiler::Node* nodes[] = {torque_rust::".as_ptr(),
                                                                &raw const rust_name,
                                                            );
                                                            t_65.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_64.live()
                                                },
                                                {
                                                    Join(t_66.p(), &raw const arguments);
                                                    t_66.live()
                                                },
                                            );
                                            t_63.live()
                                        },
                                        c")};\n  return ".as_ptr(),
                                    );
                                    t_62.live()
                                },
                                {
                                    rt::ok!(StructOf(t_67.p(), type_, &raw mut next));
                                    t_67.live()
                                },
                            );
                            t_61.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_60.live()
                })
            };
        } else {
            string::op_assign_i8_ptr(&raw mut rust_type, *kNode.p());
            {
                rt::temp!(t_74, string);
                rt::temp!(t_73, string);
                rt::temp!(t_75, string);
                rt::temp!(t_72, string);
                rt::temp!(t_71, string);
                rt::temp!(t_70, string);
                rt::temp!(t_69, string);
                rt::temp!(t_68, string);
                string::__Cr_op_assign_string_ref_7549b(&raw mut body, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_68.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_3740(t_69.p(), c"  return ".as_ptr(), {
                                rt::ok!(BorderSignature::Typed(t_70.p(), type_, {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_71.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                                t_72.p(),
                                                {
                                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                                        t_73.p(),
                                                        {
                                                            op_add_i8_char_traits_i8_allocator_i8(
                                                                t_74.p(),
                                                                c"torque_rust::".as_ptr(),
                                                                &raw const rust_name,
                                                            );
                                                            t_74.live()
                                                        },
                                                        c"(".as_ptr(),
                                                    );
                                                    t_73.live()
                                                },
                                                {
                                                    Join(t_75.p(), &raw const arguments);
                                                    t_75.live()
                                                },
                                            );
                                            t_72.live()
                                        },
                                        c")".as_ptr(),
                                    );
                                    t_71.live()
                                }));
                                t_70.live()
                            });
                            t_69.live()
                        },
                        c";\n".as_ptr(),
                    );
                    t_68.live()
                })
            };
        }
    }
    {
        rt::temp!(t_76, string);
        rt::temp!(t_77, string);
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
                                                            op_shl_i8_char_traits_i8_allocator_i8(
                                                                op_shl_char_traits_i8_i8_ptr(
                                                                    cc,
                                                                    c"namespace torque_rust {\n".as_ptr(),
                                                                ),
                                                                &raw const rust_type,
                                                            ),
                                                            c" ".as_ptr(),
                                                        ),
                                                        &raw const rust_name,
                                                    ),
                                                    c"(".as_ptr(),
                                                ),
                                                {
                                                    Join(t_76.p(), &raw const declared);
                                                    t_76.live()
                                                },
                                            ),
                                            c");\n}\n".as_ptr(),
                                        ),
                                        &raw const return_type,
                                    ),
                                    c" TorqueGeneratedExportedMacrosAssembler::".as_ptr(),
                                ),
                                Callable::ReadableName(macro_ as *const Callable),
                            ),
                            c"(".as_ptr(),
                        ),
                        {
                            Join(t_77.p(), &raw const parameters);
                            t_77.live()
                        },
                    ),
                    c") {\n".as_ptr(),
                ),
                &raw const body,
            ),
            c"}\n".as_ptr(),
        )
    };
}

impl RustBorder {
    // static
    pub unsafe fn TypeName(ret: *mut string, type_: *const Type) {
        if !((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
            string::ctor_0(
                ret,
                if rt::ok!(MatchLazy(type_)).to_bool() {
                    c"Lazy".as_ptr() as *const [i8; 5]
                } else {
                    c"Node".as_ptr() as *const [i8; 5]
                } as *const i8,
                rt::zeroed!(allocator_i8),
            );
            return;
        }
        match rt::ok!(KindOf(type_)) {
            constexpr_kind::kInteger => {
                string::ctor_0(ret, c"isize".as_ptr(), rt::zeroed!(allocator_i8));
            }
            constexpr_kind::kLiteral => {
                string::ctor_0(ret, c"i128".as_ptr(), rt::zeroed!(allocator_i8));
            }
            constexpr_kind::kBool => {
                string::ctor_0(ret, c"bool".as_ptr(), rt::zeroed!(allocator_i8));
            }
            constexpr_kind::kFloat => {
                string::ctor_0(ret, c"f64".as_ptr(), rt::zeroed!(allocator_i8));
            }
            constexpr_kind::kString => {
                string::ctor_0(ret, c"Str".as_ptr(), rt::zeroed!(allocator_i8));
            }
            _ => {}
        }
    }

    // static
    pub unsafe fn Constant(ret: *mut string, type_: *const Type, cpp: *const string) {
        if op_eq_i8_char_traits_i8_allocator_i8(cpp, c"true".as_ptr())
            || op_eq_i8_char_traits_i8_allocator_i8(cpp, c"false".as_ptr())
        {
            string::__Cr_ctor_string_ref_366d5(ret, cpp);
            return;
        }
        let kind = rt::ok!(KindOf(type_));
        if (kind == constexpr_kind::kInteger || kind == constexpr_kind::kLiteral)
            && string::find_first_not_of(cpp, c"0123456789".as_ptr(), 0) == usize::MAX
        {
            string::__Cr_ctor_string_ref_366d5(ret, cpp);
            return;
        }
        // Rust can't name a constant that points to a string, and C++ has no
        // constexpr IntegerLiteral.
        let is_function: bool = kind == constexpr_kind::kString
            || kind == constexpr_kind::kLiteral
            || string::find_i8_ptr_usize_const(cpp, c"ca_".as_ptr(), 0) != usize::MAX
            || string::find_i8_ptr_usize_const(cpp, c"state_".as_ptr(), 0) != usize::MAX;
        let mut base_name = rt::room!(string);
        NameOfConstant(&raw mut base_name, cpp);
        let _base_name = rt::guard(&raw mut base_name);
        let mut name = rt::room!(string);
        string::__Cr_ctor_string_ref_366d5(&raw mut name, &raw const base_name);
        let _name = rt::guard(&raw mut name);
        let border: *mut Self = ContextualVariable_RustBorder_RustBorder::Get();
        let mut i: i32 = 2;
        loop {
            {
                let mut definition = rt::room!(string);
                if is_function {
                    ConstantFunction(&raw mut definition, kind, &raw const name, cpp);
                } else {
                    ConstantDefinition(&raw mut definition, kind, &raw const name, cpp);
                }
                let _definition = rt::guard(&raw mut definition);
                let mut parts: pair_36a0 = {
                    rt::temp!(t_1, pair_const_string_string);
                    map_string_string::__Cr_insert_pair_const_string_string_ref_54ac8(
                        if is_function { &raw mut (*border).functions_ } else { &raw mut (*border).constants_ },
                        {
                            pair_const_string_string::__Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_66183(
                                t_1.p(),
                                &raw mut name,
                                &raw mut definition,
                            );
                            t_1.live()
                        },
                    )
                };
                let it: *mut __map_iterator_5ad6 = get_0_5a54(&raw mut parts);
                let is_new: *mut bool = get_1_ce82(&raw mut parts);
                if *is_new
                    || op_eq_i8_char_traits_i8_allocator_i8_string_ref(
                        &raw const (*__map_iterator_5ad6::__Cr_op_arrow_const_aa0b3(it)).second,
                        &raw const definition,
                    )
                {
                    break;
                }
                {
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, string);
                    rt::temp!(t_2, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut name, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_2.p(),
                            {
                                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                    t_3.p(),
                                    &raw const base_name,
                                    c"_".as_ptr(),
                                );
                                t_3.live()
                            },
                            {
                                to_string_i32(t_4.p(), i);
                                t_4.live()
                            },
                        );
                        t_2.live()
                    })
                };
            }
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_5, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8(t_5.p(), c"border::".as_ptr(), &raw const name);
                    t_5.live()
                },
                if is_function { c"(state_)".as_ptr() } else { rt::EMPTY.as_ptr() },
            );
        }
    }

    // static
    pub unsafe fn Enumerator(ret: *mut string, cpp: *const string) {
        rt::ok!(Self::Constant(ret, rt::ok!(TypeOracle::GetConstInt31Type()), cpp));
    }

    // static
    pub unsafe fn BuiltinId(ret: *mut string, name: *const string) {
        op_add_i8_char_traits_i8_allocator_i8(ret, c"builtin::".as_ptr(), name);
    }

    // static
    pub unsafe fn Literal_IntegerLiteral_ref(ret: *mut string, value: *const IntegerLiteral) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(
                ret,
                if (*value).is_negative() { c"-".as_ptr() } else { rt::EMPTY.as_ptr() },
                {
                    to_string_usize(t_1.p(), (*value).absolute_value());
                    t_1.live()
                },
            );
        }
    }

    // static
    pub unsafe fn Literal(ret: *mut string, value: f64) {
        rt::large!(s, stringstream);
        stringstream::ctor(s);
        let _s = rt::guard(s);
        ostream::op_shl_f64(
            op_shl_i8_char_traits_i8((s as *mut u8).add(16) as *mut ostream, __Cr_setprecision_i32_5d1db(15 + 1)),
            value,
        );
        stringstream::str__const(ret, s);
        let _text = rt::guard(ret);
        if string::find_first_of(ret, c".e".as_ptr(), 0) == usize::MAX {
            string::op_add_assign_i8_ptr(ret, c".0".as_ptr());
        }
        _text.forget();
    }

    // static
    pub unsafe fn StringLiteral(ret: *mut string, quoted: *const string) {
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                ret,
                {
                    op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"c".as_ptr(), quoted);
                    t_1.live()
                },
                c".as_ptr()".as_ptr(),
            );
        }
    }

    // static
    pub unsafe fn QuotedString(ret: *mut string, rust: *const string) {
        let begin = string::find(rust, b'"' as i8, 0);
        let end = string::rfind(rust, b'"' as i8, usize::MAX);
        rt::check!(begin != usize::MAX && begin < end, V8_Fatal, c"begin != std::string::npos && begin < end");
        string::substr(ret, rust, begin, end.wrapping_sub(begin).wrapping_add(1));
    }

    // static
    pub unsafe fn Convert(ret: *mut string, to: *const Type, from: *const Type, rust: *const string) {
        let kind = rt::ok!(KindOf(to));
        if kind == rt::ok!(KindOf(from)) {
            string::__Cr_ctor_string_ref_366d5(ret, rust);
            return;
        }
        match kind {
            constexpr_kind::kInteger => {
                rt::temp!(t_1, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"(".as_ptr(), rust);
                        t_1.live()
                    },
                    c" as isize)".as_ptr(),
                );
            }
            constexpr_kind::kLiteral => {
                rt::temp!(t_2, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_2.p(), c"(".as_ptr(), rust);
                        t_2.live()
                    },
                    c" as i128)".as_ptr(),
                );
            }
            constexpr_kind::kBool => {
                rt::temp!(t_3, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_3.p(), c"(".as_ptr(), rust);
                        t_3.live()
                    },
                    c" != 0)".as_ptr(),
                );
            }
            constexpr_kind::kFloat => {
                rt::temp!(t_4, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    ret,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(t_4.p(), c"(".as_ptr(), rust);
                        t_4.live()
                    },
                    c" as f64)".as_ptr(),
                );
            }
            constexpr_kind::kString => {
                {
                    ReportError_i8_array_ref_53c1(
                        c"cannot convert ".as_ptr() as *const [i8; 16],
                        from,
                        c" to a string".as_ptr() as *const [i8; 13],
                    );
                    return rt::nothing();
                };
            }
            _ => {}
        }
    }

    // static
    pub unsafe fn StaticCast(ret: *mut string, to: *const Type, from: *const Type, rust: *const string) {
        let mut converted = rt::room!(string);
        rt::ok!(Self::Convert(&raw mut converted, to, from, rust));
        let _converted = rt::guard(&raw mut converted);
        for at_1 in rt::each_in(RustBorder_StaticCast_kNarrow.p()) {
            let parts: *const pair_string_view_const_i8_ptr = at_1;
            let name: *const string_view = get_0_string_view_const_i8_ptr(parts);
            let rust_name: *const *const i8 = get_1_string_view_const_i8_ptr(parts);
            if {
                rt::temp!(t_1, string);
                op_eq_i8_char_traits_i8_1(
                    *name,
                    string::to_string_view({
                        rt::ok!(((**(to as *const *const Type_vtable)).GetConstexprGeneratedTypeName)(t_1.p(), to));
                        t_1.live()
                    }),
                )
            } {
                {
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, string);
                    rt::temp!(t_2, string);
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        ret,
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_2.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_3.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_4.p(),
                                                c"(".as_ptr(),
                                                &raw const converted,
                                            );
                                            t_4.live()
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
        string::__Cr_ctor_string_ref_366d5(ret, &raw const converted);
    }
}

pub static RustBorder_StaticCast_kNarrow: rt::Const<[pair_string_view_const_i8_ptr; 8]> = rt::Const::new([
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"int8_t".as_ptr(), __size_: 6 },
        second: c"i8".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"uint8_t".as_ptr(), __size_: 7 },
        second: c"u8".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"int16_t".as_ptr(), __size_: 7 },
        second: c"i16".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"uint16_t".as_ptr(), __size_: 8 },
        second: c"u16".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"char16_t".as_ptr(), __size_: 8 },
        second: c"u16".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"int32_t".as_ptr(), __size_: 7 },
        second: c"i32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"int31_t".as_ptr(), __size_: 7 },
        second: c"i32".as_ptr(),
    },
    pair_string_view_const_i8_ptr {
        first: string_view { __data_: c"uint32_t".as_ptr(), __size_: 8 },
        second: c"u32".as_ptr(),
    },
]);

// Of several macros with one name, the one with the fewest parameters keeps it.
// Others say how many they have, or if that isn't enough, of which types those
// are that differ: `Allocate_2`, `IntPtrConstant_constexpr_int32`. So a new one
// hardly ever changes another's name. Two declarations of the same macro are
// one function.
pub unsafe fn NameOverloads(
    name: *const string,
    macros: *mut vector_const_ExternMacro_ptr,
    names: *mut map_const_ExternMacro_ptr_string,
) {
    let mut types = NameOverloads_Lambda_1453 { _empty: 0 };
    let mut are_same = NameOverloads_Lambda_1456 { types: &raw mut types };
    let name_of = NameOverloads_Lambda_1460 { _empty: 0 };
    let mut overloads = vector_const_ExternMacro_ptr::new();
    let _overloads = rt::guard(&raw mut overloads);
    for mut macro_ in
        rt::values(vector_const_ExternMacro_ptr::begin(macros).__i_, vector_const_ExternMacro_ptr::end(macros).__i_)
    {
        if none_of_da6b(
            vector_const_ExternMacro_ptr::begin(&raw mut overloads),
            vector_const_ExternMacro_ptr::end(&raw mut overloads),
            NameOverloads_Lambda_1469 { are_same: &raw mut are_same, macro_: &raw mut macro_ },
        ) {
            vector_const_ExternMacro_ptr::push_back(&raw mut overloads, &raw const macro_);
        }
    }
    stable_sort_c919(
        vector_const_ExternMacro_ptr::begin(&raw mut overloads),
        vector_const_ExternMacro_ptr::end(&raw mut overloads),
        NameOverloads_Lambda_1474 { types: &raw mut types },
    );
    let first: *const vector_const_Type_ptr = NameOverloads_Lambda_1453::call(
        &raw const types,
        *vector_const_ExternMacro_ptr::op_index(&raw mut overloads, 0),
    );
    let mut taken = unordered_set_string::__Cr_new_ba8a5();
    let _taken = rt::guard(&raw mut taken);
    for overload in rt::values(
        vector_const_ExternMacro_ptr::begin(&raw mut overloads).__i_,
        vector_const_ExternMacro_ptr::end(&raw mut overloads).__i_,
    ) {
        let own: *const vector_const_Type_ptr = NameOverloads_Lambda_1453::call(&raw const types, overload);
        let mut other_types = rt::room!(string);
        string::ctor(&raw mut other_types);
        let _other_types = rt::guard(&raw mut other_types);
        let mut all_types = rt::room!(string);
        string::ctor(&raw mut all_types);
        let _all_types = rt::guard(&raw mut all_types);
        let mut i: usize = 0;
        while i < vector_const_Type_ptr::size(own) {
            if i >= vector_const_Type_ptr::size(first)
                || *vector_const_Type_ptr::op_index_const(own, i) != *vector_const_Type_ptr::op_index_const(first, i)
            {
                {
                    rt::temp!(t_1, string);
                    string::op_add_assign_string_ref(&raw mut other_types, {
                        rt::ok!(NameOverloads_Lambda_1460::call(
                            t_1.p(),
                            &raw const name_of,
                            *vector_const_Type_ptr::op_index_const(own, i)
                        ));
                        t_1.live()
                    })
                };
            }
            {
                rt::temp!(t_2, string);
                string::op_add_assign_string_ref(&raw mut all_types, {
                    rt::ok!(NameOverloads_Lambda_1460::call(
                        t_2.p(),
                        &raw const name_of,
                        *vector_const_Type_ptr::op_index_const(own, i)
                    ));
                    t_2.live()
                })
            };
            i = i.wrapping_add(1);
        }
        let is_only_one_of_its_size: bool = count_if_151f(
            vector_const_ExternMacro_ptr::begin(&raw mut overloads),
            vector_const_ExternMacro_ptr::end(&raw mut overloads),
            NameOverloads_Lambda_1489 { types: &raw mut types, own },
        ) == 1;
        let mut full_name = rt::room!(string);
        string::ctor(&raw mut full_name);
        let _full_name = rt::guard(&raw mut full_name);
        {
            rt::temp!(t_3, [string; 3]);
            let range_3: initializer_list_string = {
                rt::temp!(t_5, string);
                rt::temp!(t_6, string);
                rt::temp!(t_7, string);
                {
                    let a_4 = t_3.p() as *mut string;
                    if is_only_one_of_its_size
                        && overload != *vector_const_ExternMacro_ptr::op_index(&raw mut overloads, 0)
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(a_4, c"_".as_ptr(), {
                            to_string_usize(t_5.p(), vector_const_Type_ptr::size(own));
                            t_5.live()
                        });
                    } else {
                        string::__Cr_ctor_string_ref_366d5(a_4, &raw const other_types);
                    }
                    let _part = rt::part(a_4);
                    string::__Cr_ctor_string_ref_366d5(a_4.add(1), &raw const all_types);
                    let _part_2 = rt::part(a_4.add(1));
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        a_4.add(2),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                                t_6.p(),
                                &raw const all_types,
                                c"_to".as_ptr(),
                            );
                            t_6.live()
                        },
                        {
                            rt::ok!(NameOverloads_Lambda_1460::call(
                                t_7.p(),
                                &raw const name_of,
                                (*Callable::signature(overload as *const Callable)).return_type
                            ));
                            t_7.live()
                        },
                    );
                }
                initializer_list_string { __begin_: t_3.live() as *const string, __size_: 3 }
            };
            for what in rt::each(range_3.begin(), range_3.end()) {
                {
                    rt::temp!(t_8, string);
                    string::__Cr_op_assign_string_ref_7549b(&raw mut full_name, {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(t_8.p(), name, what);
                        t_8.live()
                    })
                };
                if unordered_set_string::__Cr_insert_string_ref_1e412(&raw mut taken, &raw const full_name).second {
                    break;
                }
            }
        }
        for macro_ in
            rt::values(vector_const_ExternMacro_ptr::begin(macros).__i_, vector_const_ExternMacro_ptr::end(macros).__i_)
        {
            if NameOverloads_Lambda_1456::call(&raw const are_same, macro_, overload) {
                string::__Cr_op_assign_string_ref_d0e05(
                    map_const_ExternMacro_ptr_string::op_index(names, &raw const macro_),
                    &raw const full_name,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1453 {
    pub _empty: u8,
}

impl NameOverloads_Lambda_1453 {
    #[inline]
    pub unsafe fn call(this: *const Self, macro_: *const ExternMacro) -> *const vector_const_Type_ptr {
        &raw const (*Callable::signature(macro_ as *const Callable)).parameter_types.types
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1456 {
    pub types: *mut NameOverloads_Lambda_1453,
}

impl NameOverloads_Lambda_1456 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool {
        op_eq_const_Type_ptr_2185(
            NameOverloads_Lambda_1453::call((*this).types, a),
            NameOverloads_Lambda_1453::call((*this).types, b),
        ) && (*Callable::signature(a as *const Callable)).return_type
            == (*Callable::signature(b as *const Callable)).return_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1460 {
    pub _empty: u8,
}

impl NameOverloads_Lambda_1460 {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, type_: *const Type) {
        // Not every constexpr type has a simple name.
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(ret, c"_".as_ptr(), {
                NameFor(t_1.p(), {
                    if ((**(type_ as *const *const Type_vtable)).IsConstexpr)(type_) {
                        rt::ok!(Type::ToString(t_2.p(), type_));
                    } else {
                        rt::ok!(Type::SimpleName(t_2.p(), type_));
                    }
                    t_2.live()
                });
                t_1.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1469 {
    pub are_same: *mut NameOverloads_Lambda_1456,
    pub macro_: *mut *const ExternMacro,
}

impl NameOverloads_Lambda_1469 {
    #[inline]
    pub unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool {
        NameOverloads_Lambda_1456::call((*this).are_same, it, *(*this).macro_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1474 {
    pub types: *mut NameOverloads_Lambda_1453,
}

impl NameOverloads_Lambda_1474 {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const ExternMacro, b: *const ExternMacro) -> bool {
        vector_const_Type_ptr::size(NameOverloads_Lambda_1453::call((*this).types, a))
            < vector_const_Type_ptr::size(NameOverloads_Lambda_1453::call((*this).types, b))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameOverloads_Lambda_1489 {
    pub types: *mut NameOverloads_Lambda_1453,
    pub own: *const vector_const_Type_ptr,
}

impl NameOverloads_Lambda_1489 {
    #[inline]
    pub unsafe fn call(this: *const Self, it: *const ExternMacro) -> bool {
        vector_const_Type_ptr::size(NameOverloads_Lambda_1453::call((*this).types, it))
            == vector_const_Type_ptr::size((*this).own)
    }
}

impl RustBorder {
    // static
    pub unsafe fn ExternMacroName(ret: *mut string, macro_: *const ExternMacro) {
        let border: *mut Self = ContextualVariable_RustBorder_RustBorder::Get();
        if map_const_ExternMacro_ptr_string::empty(&raw const (*border).extern_macro_names_) {
            let mut overloads = rt::room!(map_string_a747);
            map_string_a747::ctor(&raw mut overloads);
            let _overloads = rt::guard(&raw mut overloads);
            let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
            for declarable in rt::each(
                vector_unique_ptr_Declarable::begin(range_1).__i_,
                vector_unique_ptr_Declarable::end_const(range_1).__i_,
            ) {
                let it = ExternMacro::torque_DynamicCast_Declarable_ptr_cf544((*declarable).get());
                if !it.is_null() {
                    vector_const_ExternMacro_ptr::push_back(
                        map_string_a747::op_index(&raw mut overloads, Callable::ExternalName(it as *const Callable)),
                        &raw const it as *const *const ExternMacro,
                    );
                }
            }
            let mut begin_2 = map_string_a747::begin(&raw mut overloads);
            let end_2 = map_string_a747::end(&raw mut overloads);
            while op_ne___map_iterator_f29f_ref(begin_2, end_2) {
                let parts: *mut pair_const_string_7ce9 = __map_iterator_f29f::op_deref(&raw const begin_2);
                let name: *const string = get_0_const_string_9f06(parts);
                let macros: *mut vector_const_ExternMacro_ptr = get_1_const_string_8d76(parts);
                rt::ok!(NameOverloads(name, macros, &raw mut (*border).extern_macro_names_));
                __map_iterator_f29f::op_inc(&raw mut begin_2);
            }
        }
        let name: *const string =
            map_const_ExternMacro_ptr_string::at(&raw mut (*border).extern_macro_names_, &raw const macro_);
        if !map_string_string::contains(&raw const (*border).functions_, name) {
            {
                rt::temp!(t_1, string);
                rt::ok!(ExternMacroFunction(t_1.p(), name, macro_));
                let a_2 = t_1.live();
                string::__Cr_op_assign_string_ref_7549b(
                    map_string_string::__Cr_op_index_string_ref_a1574(&raw mut (*border).functions_, name),
                    a_2,
                )
            };
        }
        string::__Cr_ctor_string_ref_366d5(ret, name);
    }

    // static
    pub unsafe fn TypedFunction(ret: *mut string, name: *const string, type_: *const string) {
        let mut full_name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            rt::temp!(t_2, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                &raw mut full_name,
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), name, c"_".as_ptr());
                    t_1.live()
                },
                {
                    NameFor(t_2.p(), type_);
                    t_2.live()
                },
            );
        }
        let _full_name = rt::guard(&raw mut full_name);
        {
            rt::temp!(t_3, string);
            TypedFunctionDefinition(t_3.p(), &raw const full_name, name, type_);
            let a_4 = t_3.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_string_string::__Cr_op_index_string_ref_a1574(
                    &raw mut (*ContextualVariable_RustBorder_RustBorder::Get()).functions_,
                    &raw const full_name,
                ),
                a_4,
            )
        };
        op_add_i8_char_traits_i8_allocator_i8(ret, c"border::".as_ptr(), &raw const full_name);
    }
}

// `src/builtins/array-at.tq` is `builtins/array_at.rs`, the module
// `builtins::array_at`.
pub unsafe fn ModulePath(ret: *mut vector_string, source: SourceId) {
    let mut path = rt::room!(string);
    rt::ok!(SourceFileMap::PathFromV8RootWithoutExtension(&raw mut path, source));
    let _path = rt::guard(&raw mut path);
    if string::starts_with(&raw const path, c"src/".as_ptr()) {
        {
            rt::temp!(t_1, string);
            string::__Cr_op_assign_string_ref_7549b(&raw mut path, {
                string::substr(t_1.p(), &raw const path, 4, usize::MAX);
                t_1.live()
            })
        };
    }
    replace___wrap_iter_i8_ptr_i8(
        string::begin(&raw mut path),
        string::end(&raw mut path),
        &(b'-' as i8),
        &(b'_' as i8),
    );
    *ret = vector_string::__Cr_new_47bef();
    let _parts = rt::guard(ret);
    rt::large!(s, stringstream);
    stringstream::__Cr_ctor_string_ref_u32_e9045(s, &raw const path, ios_base::in_ | ios_base::out);
    let _s = rt::guard(s);
    {
        let mut part = rt::room!(string);
        string::ctor(&raw mut part);
        let _part = rt::guard(&raw mut part);
        while ios::to_bool(rt::virtual_base_const::<istream, ios>(
            rt::ok!(getline_i8_char_traits_i8_allocator_i8_i8(s as *mut istream, &raw mut part, b'/' as i8)),
            -3,
        )) {
            // The keywords of Rust that are no keywords of Torque.
            if ModulePath_kKeywords_guard.begin() {
                {
                    rt::large_temp!(t_2, [string; 23]);
                    unordered_set_string::ctor(
                        ModulePath_kKeywords.start(),
                        initializer_list_string {
                            __begin_: {
                                {
                                    let a_3 = t_2.p() as *mut string;
                                    string::ctor_0(a_3, c"async".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(1), c"await".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(2), c"crate".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(3), c"dyn".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(4), c"enum".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(5), c"fn".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(6), c"impl".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(7), c"in".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(8), c"loop".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(9), c"match".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(10), c"mod".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(11), c"move".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(12), c"mut".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(13), c"pub".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(14), c"ref".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(15), c"self".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(16), c"static".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(17), c"struct".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(18), c"super".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(19), c"trait".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(20), c"unsafe".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(21), c"use".as_ptr(), rt::zeroed!(allocator_i8));
                                    string::ctor_0(a_3.add(22), c"where".as_ptr(), rt::zeroed!(allocator_i8));
                                }
                                t_2.live()
                            } as *const string,
                            __size_: 23,
                        },
                    );
                }
                rt::at_exit(ModulePath_kKeywords.start());
                ModulePath_kKeywords_guard.end();
            }
            {
                rt::temp!(t_4, string);
                vector_string::__Cr_push_back_string_ref_dcb97(ret, {
                    if unordered_set_string::contains(ModulePath_kKeywords.p(), &raw const part) {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
                            t_4.p(),
                            &raw const part,
                            c"_".as_ptr(),
                        );
                    } else {
                        string::__Cr_ctor_string_ref_366d5(t_4.p(), &raw const part);
                    }
                    t_4.live()
                });
            }
        }
    }
    _parts.forget();
}

// The keywords of Rust that are no keywords of Torque.
pub static ModulePath_kKeywords: rt::Late<unordered_set_string> = rt::Late::zeroed();

pub static ModulePath_kKeywords_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn Joined(ret: *mut string, parts: *const vector_string, count: usize, separator: *const string) {
    string::ctor(ret);
    let _text = rt::guard(ret);
    for i in 0..count {
        {
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            string::op_add_assign_string_ref(ret, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
                    t_1.p(),
                    {
                        if i != 0 {
                            string::__Cr_ctor_string_ref_366d5(t_2.p(), separator);
                        } else {
                            string::ctor_0(t_2.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator_i8));
                        }
                        t_2.live()
                    },
                    vector_string::__Cr_op_index_usize_const_2ca33(parts, i),
                );
                t_1.live()
            })
        };
    }
    _text.forget();
}

impl RustBorder {
    // static
    pub unsafe fn AddFile(source: SourceId, code: *const string) {
        let border: *mut Self = ContextualVariable_RustBorder_RustBorder::Get();
        let mut path = rt::room!(vector_string);
        rt::ok!(ModulePath(&raw mut path, source));
        let _path = rt::guard(&raw mut path);
        {
            rt::temp!(t_3, string);
            rt::temp!(t_2, string);
            rt::temp!(t_1, string);
            rt::temp!(t_7, string);
            rt::temp!(t_6, string);
            rt::temp!(t_5, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_3.p(),
                                c"// Written by Torque from ".as_ptr(),
                                SourceFileMap::PathFromV8Root(source),
                            );
                            t_3.live()
                        },
                        c".\nuse crate::torque_generated::*;\nuse crate::torque_runtime::*;\n\n".as_ptr(),
                    );
                    t_2.live()
                },
                code,
            );
            let a_4 = t_1.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_string_string::__Cr_op_index_string_ref_5a9b9(&raw mut (*border).files_, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_5.p(),
                        {
                            Joined(t_6.p(), &raw const path, vector_string::__Cr_size_const_63bba(&raw const path), {
                                string::ctor_0(t_7.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                                t_7.live()
                            });
                            t_6.live()
                        },
                        c".rs".as_ptr(),
                    );
                    t_5.live()
                }),
                a_4,
            )
        };
        // Its place in the tree of modules.
        let mut i = vector_string::__Cr_size_const_63bba(&raw const path);
        while {
            let v_8 = i;
            i = v_8.wrapping_sub(1);
            v_8
        } > 0
        {
            let parent: *mut string = {
                rt::temp!(t_11, string);
                rt::temp!(t_10, string);
                rt::temp!(t_9, string);
                map_string_string::__Cr_op_index_string_ref_5a9b9(&raw mut (*border).files_, {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_9.p(),
                        {
                            Joined(t_10.p(), &raw const path, i, {
                                string::ctor_0(t_11.p(), c"/".as_ptr(), rt::zeroed!(allocator_i8));
                                t_11.live()
                            });
                            t_10.live()
                        },
                        if i != 0 { c"/mod.rs".as_ptr() } else { c"mod.rs".as_ptr() },
                    );
                    t_9.live()
                })
            };
            let mut declaration = rt::room!(string);
            {
                rt::temp!(t_12, string);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    &raw mut declaration,
                    {
                        op_add_i8_char_traits_i8_allocator_i8(
                            t_12.p(),
                            c"pub mod ".as_ptr(),
                            vector_string::__Cr_op_index_usize_const_2ca33(&raw const path, i),
                        );
                        t_12.live()
                    },
                    c";\n".as_ptr(),
                );
            }
            let _declaration = rt::guard(&raw mut declaration);
            if string::find_string_ref(parent, &raw const declaration, 0) != usize::MAX {
                break;
            }
            string::op_add_assign_string_ref(parent, &raw const declaration);
        }
        {
            rt::temp!(t_16, string);
            rt::temp!(t_15, string);
            rt::temp!(t_14, string);
            rt::temp!(t_13, string);
            rt::temp!(t_18, string);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_13.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_14.p(), c"pub use ".as_ptr(), {
                        Joined(t_15.p(), &raw const path, vector_string::__Cr_size_const_63bba(&raw const path), {
                            string::ctor_0(t_16.p(), c"::".as_ptr(), rt::zeroed!(allocator_i8));
                            t_16.live()
                        });
                        t_15.live()
                    });
                    t_14.live()
                },
                c"::*;\n".as_ptr(),
            );
            let a_17 = t_13.live() as *const string;
            string::op_add_assign_string_ref(
                map_string_string::__Cr_op_index_string_ref_5a9b9(&raw mut (*border).files_, {
                    string::ctor_0(t_18.p(), c"mod.rs".as_ptr(), rt::zeroed!(allocator_i8));
                    t_18.live()
                }),
                a_17,
            )
        };
        let mut kPrefix = rt::room!(string);
        string::ctor_0(&raw mut kPrefix, c"border::".as_ptr(), rt::zeroed!(allocator_i8));
        let _kPrefix = rt::guard(&raw mut kPrefix);
        let mut at = string::find_string_ref(code, &raw const kPrefix, 0);
        while at != usize::MAX {
            at = at.wrapping_add(string::size(&raw const kPrefix));
            let mut end = at;
            while isalnum(*string::op_index_const(code, end) as u8 as i32) != 0
                || *string::op_index_const(code, end) as u8 == b'_'
            {
                end = end.wrapping_add(1);
            }
            {
                rt::temp!(t_19, string);
                set_string::__Cr_insert_string_ref_7deed(&raw mut (*border).used_, {
                    string::substr(t_19.p(), code, at, end.wrapping_sub(at));
                    t_19.live()
                })
            };
            at = string::find_string_ref(code, &raw const kPrefix, at);
        }
    }
}

// A list for a macro in port/modules/: it puts its lines behind those that it
// is given, and calls the next macro with all of them.
pub unsafe fn WriteRustList(out: *mut ostream, name: *const string, lines: *const string) {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_i8_char_traits_i8_allocator_i8(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(out, c"\nmacro_rules! ".as_ptr()),
                            name,
                        ),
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

// The function of MachineType that gives it, as MachineTypeString() in
// implementation-visitor.cc and MachineTypeOf<> in tnode.h have it.
pub unsafe fn MachineTypeName(ret: *mut string, type_: *const Type) {
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetSmiType())) {
        string::ctor_0(ret, c"TaggedSigned".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetHeapObjectType())) {
        string::ctor_0(ret, c"TaggedPointer".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if ((**(type_ as *const *const Type_vtable)).IsSubtypeOf)(type_, rt::ok!(TypeOracle::GetTaggedType())) {
        string::ctor_0(ret, c"AnyTagged".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if MachineTypeName_kUntagged_guard.begin() {
        {
            rt::large_temp!(t_1, [pair_const_string_string; 17]);
            unordered_map_string_string::ctor(
                MachineTypeName_kUntagged.start(),
                initializer_list_pair_const_string_string {
                    __begin_: {
                        {
                            let a_2 = t_1.p() as *mut pair_const_string_string;
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_57c9b(a_2, c"BoolT".as_ptr() as *const [i8; 6], c"Int32".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_11b04(a_2.add(1), c"Int8T".as_ptr() as *const [i8; 6], c"Int8".as_ptr() as *const [i8; 5]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b44e4(a_2.add(2), c"Uint8T".as_ptr() as *const [i8; 7], c"Uint8".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b44e4(a_2.add(3), c"Int16T".as_ptr() as *const [i8; 7], c"Int16".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7e8b0(a_2.add(4), c"Uint16T".as_ptr() as *const [i8; 8], c"Uint16".as_ptr() as *const [i8; 7]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b44e4(a_2.add(5), c"Int32T".as_ptr() as *const [i8; 7], c"Int32".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7e8b0(a_2.add(6), c"Uint32T".as_ptr() as *const [i8; 8], c"Uint32".as_ptr() as *const [i8; 7]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b44e4(a_2.add(7), c"Int64T".as_ptr() as *const [i8; 7], c"Int64".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7e8b0(a_2.add(8), c"Uint64T".as_ptr() as *const [i8; 8], c"Uint64".as_ptr() as *const [i8; 7]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_ddb6d(a_2.add(9), c"AdditiveSafeIntegerT".as_ptr() as *const [i8; 21], c"Int64".as_ptr() as *const [i8; 6]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7e8b0(a_2.add(10), c"IntPtrT".as_ptr() as *const [i8; 8], c"IntPtr".as_ptr() as *const [i8; 7]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_08847(a_2.add(11), c"UintPtrT".as_ptr() as *const [i8; 9], c"UintPtr".as_ptr() as *const [i8; 8]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b7e87(a_2.add(12), c"RawPtrT".as_ptr() as *const [i8; 8], c"Pointer".as_ptr() as *const [i8; 8]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e4e40(a_2.add(13), c"Float16RawBitsT".as_ptr() as *const [i8; 16], c"Uint16".as_ptr() as *const [i8; 7]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_08847(a_2.add(14), c"Float32T".as_ptr() as *const [i8; 9], c"Float32".as_ptr() as *const [i8; 8]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_08847(a_2.add(15), c"Float64T".as_ptr() as *const [i8; 9], c"Float64".as_ptr() as *const [i8; 8]);
                            pair_const_string_string::__Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_08847(a_2.add(16), c"Simd128T".as_ptr() as *const [i8; 9], c"Simd128".as_ptr() as *const [i8; 8]);
                        }
                        t_1.live()
                    } as *const pair_const_string_string,
                    __size_: 17,
                },
            );
        }
        rt::at_exit(MachineTypeName_kUntagged.start());
        MachineTypeName_kUntagged_guard.end();
    }
    let it: __hash_map_const_iterator_a900 = {
        rt::temp!(t_3, string);
        unordered_map_string_string::find_const(MachineTypeName_kUntagged.p(), {
            rt::ok!(Type::GetGeneratedTNodeTypeName(t_3.p(), type_));
            t_3.live()
        })
    };
    if op_eq___hash_map_const_iterator_a900_ref(
        it,
        unordered_map_string_string::end_const(MachineTypeName_kUntagged.p()),
    ) {
        {
            torque_ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95_29a04(
                c"no MachineType in Rust for a parameter of type ".as_ptr() as *const [i8; 48],
                type_,
            );
            return rt::nothing();
        };
    }
    string::__Cr_ctor_string_ref_366d5(ret, &raw const (*it.op_arrow()).second);
}

pub static MachineTypeName_kUntagged: rt::Late<unordered_map_string_string> = rt::Late::zeroed();

pub static MachineTypeName_kUntagged_guard: rt::StaticGuard = rt::StaticGuard::new();

// What Torque adds to the lists of all builtins and all descriptors, like
// builtin-definitions.h.
pub unsafe fn BuiltinLists(ret: *mut string) {
    rt::large!(builtins, stringstream);
    stringstream::ctor(builtins);
    let _builtins = rt::guard(builtins);
    rt::large!(descriptors, stringstream);
    stringstream::ctor(descriptors);
    let _descriptors = rt::guard(descriptors);
    let mut kLine = rt::room!(string);
    {
        rt::temp!(t_1, string);
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
            &raw mut kLine,
            {
                string::ctor_0(t_1.p(), *kIndent.p(), rt::zeroed!(allocator_i8));
                t_1.live()
            },
            *kIndent.p(),
        );
    }
    let _kLine = rt::guard(&raw mut kLine);
    let range_1: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
    for declarable in rt::each(
        vector_unique_ptr_Declarable::begin(range_1).__i_,
        vector_unique_ptr_Declarable::end_const(range_1).__i_,
    ) {
        let builtin = Builtin::DynamicCast((*declarable).get()) as *const Builtin;
        if builtin.is_null() || Callable::IsExternal(builtin as *const Callable) {
            continue;
        }
        let name: *const string = Callable::ExternalName(builtin as *const Callable);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        (builtins as *mut u8).add(16) as *mut ostream,
                        &raw const kLine,
                    ),
                    if Builtin::IsStub(builtin) {
                        c"TFC(".as_ptr() as *const [i8; 5]
                    } else {
                        c"TFJ(".as_ptr() as *const [i8; 5]
                    } as *const i8,
                ),
                name,
            ),
            c", ".as_ptr(),
        );
        if Builtin::IsStub(builtin) {
            op_shl_i8_char_traits_i8_allocator_i8((builtins as *mut u8).add(16) as *mut ostream, name);
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_i8_char_traits_i8_allocator_i8(
                    (descriptors as *mut u8).add(16) as *mut ostream,
                    &raw const kLine,
                ),
                name,
            );
            if !Builtin::HasCustomInterfaceDescriptor(builtin) {
                let signature: *const Signature = Callable::signature(builtin as *const Callable);
                let has_context = rt::ok!(Signature::HasContextParameter(signature));
                let mut results = rt::room!(vector_const_Type_ptr);
                rt::ok!(LowerType(&raw mut results, (*signature).return_type));
                let _results = rt::guard(&raw mut results);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_usize(
                                op_shl_char_traits_i8_i8_ptr(
                                    (descriptors as *mut u8).add(16) as *mut ostream,
                                    c"(".as_ptr(),
                                ),
                                vector_const_Type_ptr::size(&raw const results),
                            ),
                            c", ".as_ptr(),
                        ),
                        if has_context { c"true".as_ptr() } else { c"false".as_ptr() },
                    ),
                    c",".as_ptr(),
                );
                for type_ in rt::values(
                    vector_const_Type_ptr::begin_const(&raw const results).__i_,
                    vector_const_Type_ptr::end_const(&raw const results).__i_,
                ) {
                    {
                        rt::temp!(t_2, string);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (descriptors as *mut u8).add(16) as *mut ostream,
                                c" ".as_ptr(),
                            ),
                            {
                                rt::ok!(MachineTypeName(t_2.p(), type_));
                                t_2.live()
                            },
                        )
                    };
                }
                let parameters: *const vector_const_Type_ptr = &raw const (*signature).parameter_types.types;
                let mut i = if has_context { 1i32 } else { 0i32 } as usize;
                while i < vector_const_Type_ptr::size(parameters) {
                    {
                        rt::temp!(t_3, string);
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                (descriptors as *mut u8).add(16) as *mut ostream,
                                c" ".as_ptr(),
                            ),
                            {
                                rt::ok!(MachineTypeName(
                                    t_3.p(),
                                    *vector_const_Type_ptr::op_index_const(parameters, i)
                                ));
                                t_3.live()
                            },
                        )
                    };
                    i = i.wrapping_add(1);
                }
                op_shl_char_traits_i8_i8_ptr((descriptors as *mut u8).add(16) as *mut ostream, c")".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr((descriptors as *mut u8).add(16) as *mut ostream, c"\n".as_ptr());
        } else if Builtin::IsVarArgsJavaScript(builtin) {
            op_shl_char_traits_i8_i8_ptr(
                (builtins as *mut u8).add(16) as *mut ostream,
                c"kDontAdaptArgumentsSentinel".as_ptr(),
            );
        } else {
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(
                    op_shl_char_traits_i8_i8_ptr(
                        (builtins as *mut u8).add(16) as *mut ostream,
                        c"JSParameterCount(".as_ptr(),
                    ),
                    Signature::ExplicitCount(Callable::signature(builtin as *const Callable)),
                ),
                c")".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr((builtins as *mut u8).add(16) as *mut ostream, c")\n".as_ptr());
    }
    rt::large!(out, stringstream);
    stringstream::ctor(out);
    let _out = rt::guard(out);
    op_shl_char_traits_i8_i8_ptr((out as *mut u8).add(16) as *mut ostream, c"//! The builtins that are written in Torque, and the descriptors of those that JavaScript\n//! can't call. Written by Torque.\n".as_ptr());
    {
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        WriteRustList(
            (out as *mut u8).add(16) as *mut ostream,
            {
                string::ctor_0(t_4.p(), c"torque_list".as_ptr(), rt::zeroed!(allocator_i8));
                t_4.live()
            },
            {
                stringstream::str__const(t_5.p(), builtins);
                t_5.live()
            },
        );
    }
    {
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        WriteRustList(
            (out as *mut u8).add(16) as *mut ostream,
            {
                string::ctor_0(t_6.p(), c"torque_descriptor_list".as_ptr(), rt::zeroed!(allocator_i8));
                t_6.live()
            },
            {
                stringstream::str__const(t_7.p(), descriptors);
                t_7.live()
            },
        );
    }
    stringstream::str__const(ret, out);
}

impl RustBorder {
    // static
    pub unsafe fn Files(ret: *mut map_string_string) {
        let border: *mut Self = ContextualVariable_RustBorder_RustBorder::Get();
        rt::large!(h, stringstream);
        stringstream::ctor(h);
        let _h = rt::guard(h);
        rt::large!(cc, stringstream);
        stringstream::ctor(cc);
        let _cc = rt::guard(cc);
        op_shl_char_traits_i8_i8_ptr(
            (h as *mut u8).add(16) as *mut ostream,
            c"// The constants of V8 that Torque's Rust code names, and the functions that it calls.\n".as_ptr(),
        );
        {
            let mut include_guard = rt::room!(IncludeGuardScope);
            {
                rt::temp!(t_1, string);
                IncludeGuardScope::ctor(&raw mut include_guard, (h as *mut u8).add(16) as *mut ostream, {
                    string::ctor_0(t_1.p(), c"torque-border.h".as_ptr(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
            let _include_guard = rt::guard(&raw mut include_guard);
            let range_1: *const set_CppInclude = GlobalContext::CppIncludes();
            let mut begin_1 = set_CppInclude::begin(range_1);
            let end_1 = set_CppInclude::end(range_1);
            while op_ne___tree_const_iterator_CppInclude_d6fb_ref(begin_1, end_1) {
                let include: *const CppInclude = __tree_const_iterator_CppInclude_d6fb::op_deref(&raw const begin_1);
                if CppInclude::csa_selected(include) {
                    {
                        rt::temp!(t_2, string);
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(
                                    (h as *mut u8).add(16) as *mut ostream,
                                    c"#include ".as_ptr(),
                                ),
                                {
                                    StringLiteralQuote(t_2.p(), &raw const (*include).include_path);
                                    t_2.live()
                                },
                            ),
                            c"\n".as_ptr(),
                        )
                    };
                }
                __tree_const_iterator_CppInclude_d6fb::op_inc(&raw mut begin_1);
            }
            op_shl_char_traits_i8_i8_ptr((h as *mut u8).add(16) as *mut ostream, c"#include \"src/builtins/torque-runtime.h\"\n#include \"src/codegen/code-stub-assembler-inl.h\"\n#include \"torque-generated/csa-types.h\"\n#include \"torque-generated/exported-macros-assembler.h\"\n\n".as_ptr());
            let mut namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_3, [string; 3]);
                NamespaceScope::ctor(
                    &raw mut namespaces,
                    (h as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_4 = t_3.p() as *mut string;
                                string::ctor_0(a_4, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_4.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_4.add(2), c"torque_border".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_3.live()
                        } as *const string,
                        __size_: 3,
                    },
                );
            }
            let _namespaces = rt::guard(&raw mut namespaces);
            let mut begin_2 = map_string_string::__Cr_begin_9e3db(&raw mut (*border).constants_);
            let end_2 = map_string_string::__Cr_end_16cc6(&raw mut (*border).constants_);
            while op_ne___map_iterator_5ad6_ref(begin_2, end_2) {
                let parts: *const pair_const_string_string =
                    __map_iterator_5ad6::__Cr_op_deref_const_e2603(&raw const begin_2);
                let name: *const string = get_0_const_string_string(parts);
                let definition: *const string = get_1_const_string_string(parts);
                if set_string::contains(&raw const (*border).used_, name) {
                    op_shl_i8_char_traits_i8_allocator_i8((h as *mut u8).add(16) as *mut ostream, definition);
                }
                __map_iterator_5ad6::__Cr_op_inc_90a14(&raw mut begin_2);
            }
        }
        op_shl_char_traits_i8_i8_ptr((cc as *mut u8).add(16) as *mut ostream, c"// The functions of V8 that Torque's Rust code calls.\n#include \"torque_generated/torque-border.h\"\n\n#include \"src/builtins/builtins.h\"\n\n".as_ptr());
        {
            let mut namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_5, [string; 3]);
                NamespaceScope::ctor(
                    &raw mut namespaces,
                    (cc as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_6 = t_5.p() as *mut string;
                                string::ctor_0(a_6, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_6.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_6.add(2), c"torque_border".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_5.live()
                        } as *const string,
                        __size_: 3,
                    },
                );
            }
            let _namespaces_2 = rt::guard(&raw mut namespaces);
            let mut begin_3 = map_string_string::__Cr_begin_9e3db(&raw mut (*border).functions_);
            let end_3 = map_string_string::__Cr_end_16cc6(&raw mut (*border).functions_);
            while op_ne___map_iterator_5ad6_ref(begin_3, end_3) {
                let parts_2: *const pair_const_string_string =
                    __map_iterator_5ad6::__Cr_op_deref_const_e2603(&raw const begin_3);
                let name: *const string = get_0_const_string_string(parts_2);
                let definition: *const string = get_1_const_string_string(parts_2);
                if set_string::contains(&raw const (*border).used_, name) {
                    op_shl_i8_char_traits_i8_allocator_i8((cc as *mut u8).add(16) as *mut ostream, definition);
                }
                __map_iterator_5ad6::__Cr_op_inc_90a14(&raw mut begin_3);
            }
        }
        {
            let mut namespaces = rt::room!(NamespaceScope);
            {
                rt::temp!(t_7, [string; 2]);
                NamespaceScope::ctor(
                    &raw mut namespaces,
                    (cc as *mut u8).add(16) as *mut ostream,
                    initializer_list_string {
                        __begin_: {
                            {
                                let a_8 = t_7.p() as *mut string;
                                string::ctor_0(a_8, c"v8".as_ptr(), rt::zeroed!(allocator_i8));
                                string::ctor_0(a_8.add(1), c"internal".as_ptr(), rt::zeroed!(allocator_i8));
                            }
                            t_7.live()
                        } as *const string,
                        __size_: 2,
                    },
                );
            }
            let _namespaces_3 = rt::guard(&raw mut namespaces);
            let range_4: *const vector_unique_ptr_Declarable = GlobalContext::AllDeclarables();
            for declarable in rt::each(
                vector_unique_ptr_Declarable::begin(range_4).__i_,
                vector_unique_ptr_Declarable::end_const(range_4).__i_,
            ) {
                let macro_ = TorqueMacro::torque_DynamicCast_Declarable_ptr_33d36((*declarable).get());
                if !macro_.is_null() && TorqueMacro::IsExportedToCSA(macro_) {
                    let mut position_activator = rt::room!(ContextualVariable_e4cb_Scope);
                    ContextualVariable_e4cb_Scope::ctor_SourcePosition(
                        &raw mut position_activator,
                        &mut Declarable::Position(macro_ as *const Declarable),
                    );
                    let _position_activator = rt::guard(&raw mut position_activator);
                    rt::ok!(WriteExportedMacro((cc as *mut u8).add(16) as *mut ostream, macro_));
                }
            }
        }
        map_string_string::__Cr_ctor_map_string_string_ref_9729a(ret, &raw const (*border).files_);
        let _files = rt::guard(ret);
        {
            rt::temp!(t_9, string);
            rt::temp!(t_11, string);
            rt::ok!(BuiltinLists(t_9.p()));
            let a_10 = t_9.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_string_string::__Cr_op_index_string_ref_5a9b9(ret, {
                    string::ctor_0(t_11.p(), c"torque_builtins.rs".as_ptr(), rt::zeroed!(allocator_i8));
                    t_11.live()
                }),
                a_10,
            )
        };
        {
            rt::temp!(t_12, string);
            rt::temp!(t_14, string);
            stringstream::str__const(t_12.p(), h);
            let a_13 = t_12.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_string_string::__Cr_op_index_string_ref_5a9b9(ret, {
                    string::ctor_0(t_14.p(), c"torque-border.h".as_ptr(), rt::zeroed!(allocator_i8));
                    t_14.live()
                }),
                a_13,
            )
        };
        {
            rt::temp!(t_15, string);
            rt::temp!(t_17, string);
            stringstream::str__const(t_15.p(), cc);
            let a_16 = t_15.live();
            string::__Cr_op_assign_string_ref_7549b(
                map_string_string::__Cr_op_index_string_ref_5a9b9(ret, {
                    string::ctor_0(t_17.p(), c"torque-border.cc".as_ptr(), rt::zeroed!(allocator_i8));
                    t_17.live()
                }),
                a_16,
            )
        };
        _files.forget();
    }
}

pub static RustGenerator_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque13RustGeneratorE", TorqueCodeGenerator_TYPE_INFO.p()));

// `torque -output-rust` writes the macros and builtins as Rust, where
// CSAGenerator writes C++. Both build the same graphs, with the same
// CodeAssembler.
//
// The Rust has no types of nodes: Torque has checked them already. Each node is
// a `Node`, and each struct is the row of its nodes. Values that Torque's
// program computes itself (constexpr) are an isize for all integers and enums,
// a bool, an f64, or a `Str`, C's string. What needs C++'s types is a function
// or a constant of the border.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGenerator_vtable {
    pub EmitSourcePosition: unsafe fn(*mut RustGenerator, SourcePosition, bool),
    pub EmitInstruction: unsafe fn(*mut RustGenerator, *const PushUninitializedInstruction, *mut Stack_string),
    pub EmitInstruction_2: unsafe fn(*mut RustGenerator, *const PushBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_3: unsafe fn(*mut RustGenerator, *const LoadReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_4: unsafe fn(*mut RustGenerator, *const StoreReferenceInstruction, *mut Stack_string),
    pub EmitInstruction_5: unsafe fn(*mut RustGenerator, *const LoadBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_6: unsafe fn(*mut RustGenerator, *const StoreBitFieldInstruction, *mut Stack_string),
    pub EmitInstruction_7: unsafe fn(*mut RustGenerator, *const CallCsaMacroInstruction, *mut Stack_string),
    pub EmitInstruction_8: unsafe fn(*mut RustGenerator, *const CallIntrinsicInstruction, *mut Stack_string),
    pub EmitInstruction_9: unsafe fn(*mut RustGenerator, *const NamespaceConstantInstruction, *mut Stack_string),
    pub EmitInstruction_10: unsafe fn(*mut RustGenerator, *const CallCsaMacroAndBranchInstruction, *mut Stack_string),
    pub EmitInstruction_11: unsafe fn(*mut RustGenerator, *const CallBuiltinInstruction, *mut Stack_string),
    pub EmitInstruction_12: unsafe fn(*mut RustGenerator, *const CallRuntimeInstruction, *mut Stack_string),
    pub EmitInstruction_13: unsafe fn(*mut RustGenerator, *const CallBuiltinPointerInstruction, *mut Stack_string),
    pub EmitInstruction_14: unsafe fn(*mut RustGenerator, *const BranchInstruction, *mut Stack_string),
    pub EmitInstruction_15: unsafe fn(*mut RustGenerator, *const ConstexprBranchInstruction, *mut Stack_string),
    pub EmitInstruction_16: unsafe fn(*mut RustGenerator, *const GotoInstruction, *mut Stack_string),
    pub EmitInstruction_17: unsafe fn(*mut RustGenerator, *const GotoExternalInstruction, *mut Stack_string),
    pub EmitInstruction_18: unsafe fn(*mut RustGenerator, *const MakeLazyNodeInstruction, *mut Stack_string),
    pub EmitInstruction_19: unsafe fn(*mut RustGenerator, *const ReturnInstruction, *mut Stack_string),
    pub EmitInstruction_20: unsafe fn(*mut RustGenerator, *const PrintErrorInstruction, *mut Stack_string),
    pub EmitInstruction_21: unsafe fn(*mut RustGenerator, *const AbortInstruction, *mut Stack_string),
    pub EmitInstruction_22: unsafe fn(*mut RustGenerator, *const UnsafeCastInstruction, *mut Stack_string),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustGenerator {
    pub base: TorqueCodeGenerator,
    pub linkage_: optional_Kind,
    pub indent_: string,
    // What a block declares: its nodes, and variables and lazy nodes.
    pub nodes_: vector_string,
    pub declarations_: stringstream,
}

impl rt::Destroy for RustGenerator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustGenerator) { RustGenerator::dtor(this) }
}

pub static RustGenerator_VTABLE: rt::Const<(rt::VTable<RustGenerator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: RustGenerator_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: RustGenerator_vtable {
        EmitSourcePosition: RustGenerator::EmitSourcePosition,
        EmitInstruction: RustGenerator::EmitInstruction_PushUninitializedInstruction_ref,
        EmitInstruction_2: RustGenerator::EmitInstruction_PushBuiltinPointerInstruction_ref,
        EmitInstruction_3: RustGenerator::EmitInstruction_LoadReferenceInstruction_ref,
        EmitInstruction_4: RustGenerator::EmitInstruction_StoreReferenceInstruction_ref,
        EmitInstruction_5: RustGenerator::EmitInstruction_LoadBitFieldInstruction_ref,
        EmitInstruction_6: RustGenerator::EmitInstruction_StoreBitFieldInstruction_ref,
        EmitInstruction_7: RustGenerator::EmitInstruction_CallCsaMacroInstruction_ref,
        EmitInstruction_8: RustGenerator::EmitInstruction_CallIntrinsicInstruction_ref,
        EmitInstruction_9: RustGenerator::EmitInstruction_NamespaceConstantInstruction_ref,
        EmitInstruction_10: RustGenerator::EmitInstruction_CallCsaMacroAndBranchInstruction_ref,
        EmitInstruction_11: RustGenerator::EmitInstruction_CallBuiltinInstruction_ref,
        EmitInstruction_12: RustGenerator::EmitInstruction_CallRuntimeInstruction_ref,
        EmitInstruction_13: RustGenerator::EmitInstruction_CallBuiltinPointerInstruction_ref,
        EmitInstruction_14: RustGenerator::EmitInstruction_BranchInstruction_ref,
        EmitInstruction_15: RustGenerator::EmitInstruction_ConstexprBranchInstruction_ref,
        EmitInstruction_16: RustGenerator::EmitInstruction,
        EmitInstruction_17: RustGenerator::EmitInstruction_GotoExternalInstruction_ref,
        EmitInstruction_18: RustGenerator::EmitInstruction_MakeLazyNodeInstruction_ref,
        EmitInstruction_19: RustGenerator::EmitInstruction_ReturnInstruction_ref,
        EmitInstruction_20: RustGenerator::EmitInstruction_PrintErrorInstruction_ref,
        EmitInstruction_21: RustGenerator::EmitInstruction_AbortInstruction_ref,
        EmitInstruction_22: RustGenerator::EmitInstruction_UnsafeCastInstruction_ref,
    },
},));

impl RustGenerator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const RustGenerator_VTABLE.0.0.slots as *const rt::Table;
        stringstream::dtor(&raw mut (*this).declarations_);
        vector_string::__Cr_dtor_81355(&raw mut (*this).nodes_);
        string::dtor(&raw mut (*this).indent_);
        TorqueCodeGenerator::dtor(this as *mut TorqueCodeGenerator);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, cfg: *const ControlFlowGraph, out: *mut ostream, linkage: optional_Kind) {
        TorqueCodeGenerator::ctor(this as *mut TorqueCodeGenerator, cfg, out);
        (*this).base.vptr = &raw const RustGenerator_VTABLE.0.0.slots as *const rt::Table;
        (*this).linkage_ = linkage;
        string::ctor_0(&raw mut (*this).indent_, c"    ".as_ptr(), rt::zeroed!(allocator_i8));
        (*this).nodes_ = vector_string::__Cr_new_47bef();
        stringstream::ctor(&raw mut (*this).declarations_);
    }

    #[inline]
    pub unsafe fn Line(this: *mut Self) -> *mut ostream {
        op_shl_i8_char_traits_i8_allocator_i8(
            TorqueCodeGenerator::out(this as *mut TorqueCodeGenerator),
            &raw const (*this).indent_,
        )
    }
}

// The border between the Rust that Torque writes and V8's C++, torque-border.h
// and torque-border.cc. It has the functions that the Rust code calls and the
// constants that it names: Clang resolves overloads, default arguments and
// conversions there. In the other direction, it has V8's builtins and exported
// macros, which call Rust.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RustBorder {
    // C++ text of all constants and functions that somebody has asked for. The
    // code of a macro that is only inlined is never written, so not all of them
    // are used.
    pub constants_: map_string_string,
    pub functions_: map_string_string,
    pub extern_macro_names_: map_const_ExternMacro_ptr_string,
    pub used_: set_string,
    pub files_: map_string_string,
}

impl rt::Destroy for RustBorder {
    #[inline(always)]
    unsafe fn destroy(this: *mut RustBorder) { RustBorder::dtor(this) }
}

impl RustBorder {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_string_string::__Cr_ctor_a92e4(&raw mut (*this).constants_);
        map_string_string::__Cr_ctor_a92e4(&raw mut (*this).functions_);
        map_const_ExternMacro_ptr_string::ctor(&raw mut (*this).extern_macro_names_);
        set_string::__Cr_ctor_0ca7a(&raw mut (*this).used_);
        map_string_string::__Cr_ctor_a92e4(&raw mut (*this).files_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_string::__Cr_dtor_b6faa(&raw mut (*this).files_);
        set_string::__Cr_dtor_c3e43(&raw mut (*this).used_);
        map_const_ExternMacro_ptr_string::dtor(&raw mut (*this).extern_macro_names_);
        map_string_string::__Cr_dtor_b6faa(&raw mut (*this).functions_);
        map_string_string::__Cr_dtor_b6faa(&raw mut (*this).constants_);
    }
}
