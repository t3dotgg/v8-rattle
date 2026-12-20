// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.cc, src/torque/utils.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, op_shl_char_traits_i8_u8,
    op_shl_i8_char_traits_i8_allocator_i8, ostream, ostream_vtable,
};
use crate::lib::__algorithm::replace::replace;
use crate::lib::__algorithm::transform::transform;
use crate::lib::__functional::operations::__Cr_equal_to_7c429;
use crate::lib::__hash_table::{__Cr___hash_table_761e3, __Cr_op_ne_T_T_abc4b};
use crate::lib::__ios::fpos::streampos;
use crate::lib::__iterator::access::{__Cr_begin_T_23_2e67b, __Cr_end_T_28_45b61};
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_c1179;
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator___wrap_iter_string_ptr};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__locale_dir::locale::locale;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_const_Type_ptr_01d5};
use crate::lib::__utility::exception_guard::__exception_guard_exceptions;
use crate::lib::__utility::pair::pair_const_string_const_string;
use crate::lib::__vector::vector::{
    GenericParameters, __Cr_vector_Block_ptr_27b0a, __Cr_vector_a38e9, vector_DefinitionLocation, vector_TorqueMessage,
    vector__ConstructTransaction, vector___destroy_vector, vector_const_Type_ptr, vector_optional_const_Type_ptr,
    vector_pair_string_string, vector_string,
};
use crate::lib::ctype::{isdigit, islower, isupper, isxdigit, tolower, toupper};
use crate::lib::fstream::{ifstream, ofstream};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base, ios_base_seekdir, ios_vtable};
use crate::lib::istream::istream;
use crate::lib::queue::queue_Block_ptr;
use crate::lib::set::set_const_Type_ptr_TypeLess;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::streambuf::streambuf;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_set::{
    unordered_set, unordered_set_2d68, unordered_set_Block_ptr, unordered_set_UnionType_hash_UnionType,
};
use crate::src::base::bits::CountTrailingZeros_usize_64;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::base::hashing::hash;
use crate::src::base::iterator::{base_Reversed_T_104_3096f, iterator_range};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::Use;
use crate::src::torque::ast::{GenericParameter, Identifier};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::any_of::any_of___wrap_iter_const_i8_ptr_Lambda;
use crate::src::torque::copies::lib::__algorithm::find::{find_const_i8_ptr_ptr_string, find_const_i8_ptr_ptr_string_view};
use crate::src::torque::copies::lib::__algorithm::transform::transform_3741;
use crate::src::torque::copies::lib::__ostream::basic_ostream::{op_shl_i8_char_traits_i8, ostream_TYPE_INFO};
use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::streambuf::streambuf_TYPE_INFO;
use crate::src::torque::copies::src::base::contextual::ContextualVariable_TorqueMessages_aba8_top_;
use crate::src::torque::declarable::{
    Callable, CurrentScope, Declarable, Macro, QualifiedName, Scope, SpecializationRequester, op_shl_Callable_ref,
    op_shl_Lambda, op_shl_QualifiedName_ref,
};
use crate::src::torque::instructions::{DefinitionLocation, op_shl_Lambda_199, op_shl_Lambda_412};
use crate::src::torque::rust_generator::{RustGenerator_EmitBlockWithDeclarations_Lambda, WriteFunctionHead_Lambda};
use crate::src::torque::source_positions::{CurrentSourcePosition, SourcePosition};
use crate::src::torque::types::{
    AbstractType, AggregateType, BuiltinPointerType, ClassType, Type, UnionType, UnionType_Extend_Lambda,
    op_shl_vector_const_Type_ptr_ref,
};
use rt::offset_of;

impl ContextualVariable<TorqueMessages, vector_TorqueMessage> {
    /// Same as `Top()`, but non-inline and exported to DLLs/libraries.
    /// If there is a linking error for `ExportedTop()`, then the contextual
    /// variable probably needs to be exported using EXPORT_CONTEXTUAL_VARIABLE.
    pub unsafe fn base_ExportedTop_252b4() -> *mut *mut ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage> {
        ContextualVariable_TorqueMessages_aba8_top_.p()
    }
}

pub unsafe fn StringLiteralUnquote(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::local!(result, stringstream);
    stringstream::ctor(result);
    let _result = rt::guard(result);
    let mut i: usize = 1;
    while i < <basic_string<i8>>::__Cr_length_const_f9999(s).wrapping_sub(1) {
        if *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i) == 92 {
            i += 1;
            match *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i) as u8 {
                b'n' => {
                    op_shl_char_traits_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        b'\n' as i8,
                    );
                }
                b'r' => {
                    op_shl_char_traits_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        13,
                    );
                }
                b't' => {
                    op_shl_char_traits_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        9,
                    );
                }
                b'\'' | b'"' | b'\\' => {
                    op_shl_char_traits_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i),
                    );
                }
                _ => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
            }
        } else {
            op_shl_char_traits_i8(
                (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i),
            );
        }
        i = i.wrapping_add(1);
    }
    stringstream::str__const(ret, result);
}

pub unsafe fn StringLiteralQuote(ret: *mut basic_string<i8>, s: *const basic_string<i8>) {
    rt::local!(result, stringstream);
    stringstream::ctor(result);
    let _result = rt::guard(result);
    op_shl_char_traits_i8((result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, b'"' as i8);
    {
        let mut i: usize = 0;
        while i < <basic_string<i8>>::__Cr_length_const_f9999(s) {
            match *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i) as u8 {
                b'\n' => {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"\\n".as_ptr(),
                    );
                }
                b'\r' => {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"\\r".as_ptr(),
                    );
                }
                b'\t' => {
                    op_shl_char_traits_i8_i8_ptr(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"\\t".as_ptr(),
                    );
                }
                b'"' | b'\\' => {
                    op_shl_char_traits_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                            c"\\".as_ptr(),
                        ),
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i),
                    );
                }
                _ => {
                    op_shl_char_traits_i8(
                        (result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(s, i),
                    );
                }
            }
            i += 1;
        }
    }
    op_shl_char_traits_i8((result as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, b'"' as i8);
    stringstream::str__const(ret, result);
}

pub static kFileUriPrefix: rt::Const<[i8; 8]> = rt::Const::new(rt::chars(b"file://"));

pub const kFileUriPrefixLength: i32 = (size_of::<[i8; 8]>() - 1) as i32;

pub unsafe fn HexCharToInt(c: u8) -> i32 {
    if isdigit(c as i32) != 0 {
        return c as i32 - b'0' as i32;
    }
    if isupper(c as i32) != 0 {
        return c as i32 - b'A' as i32 + 10;
    }
    c as i32 - b'a' as i32 + 10
}

pub unsafe fn FileUriDecode(ret: *mut optional_string, uri: basic_string_view<i8, char_traits_i8>) {
    // Abort decoding of URIs that don't start with "file://".
    if uri.__Cr_rfind_i8_ptr_usize_const_d608f(kFileUriPrefix.p() as *const i8, usize::MAX) != 0 {
        *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
        return;
    }
    let path: basic_string_view<i8, char_traits_i8> =
        uri.__Cr_substr_usize_usize_const_c71a1(kFileUriPrefixLength as usize, usize::MAX);
    rt::local!(decoded, ostringstream);
    ostringstream::ctor(decoded);
    let _decoded = rt::guard(decoded);
    let mut iter: __wrap_iter<*const i8> = path.begin();
    let end: __wrap_iter<*const i8> = path.end();
    while !__Cr_op_eq_T_T_1f82b::<i8>(iter, end) {
        'next: {
            let c = *iter.op_deref();
            // Normal characters are appended.
            if c as u8 != b'%' {
                op_shl_char_traits_i8(decoded as *mut ostream, c);
                break 'next;
            }
            // If '%' is not followed by at least two hex digits, we abort.
            if __Cr_distance_T_T_73_c1179::<i8>(iter, end) <= 2 {
                *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            let first = *(*__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut iter)).op_deref() as u8;
            let second = *(*__wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut iter)).op_deref() as u8;
            if isxdigit(first as i32) == 0 || isxdigit(second as i32) == 0 {
                *ret = optional_string::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            // An escaped hex value needs converting.
            let value = HexCharToInt(first).wrapping_mul(16).wrapping_add(HexCharToInt(second)) as u8;
            op_shl_char_traits_i8_u8(decoded as *mut ostream, value);
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut iter);
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        optional_string::__Cr_ctor_string_ref_389_f6363(ret, {
            ostringstream::str__const(t_1.p(), decoded);
            t_1.live()
        });
    }
}

impl MessageBuilder {
    pub unsafe fn ctor(this: *mut Self, message: *const basic_string<i8>, kind: TorqueMessage_Kind) {
        TorqueMessage::ctor(&raw mut (*this).message_);

        (*this).extra_messages_ = vector_TorqueMessage::new();

        let mut position: __Cr_optional_15d95<SourcePosition> = __Cr_optional_15d95::<SourcePosition>::__Cr_new_0c043();
        if ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_HasScope_a1420() {
            __Cr_optional_15d95::<SourcePosition>::op_assign_SourcePosition_ref_0(
                &raw mut position,
                ContextualVariable::<CurrentSourcePosition, SourcePosition>::base_Get_1eb56(),
            );
        }
        {
            rt::temp!(t_1, TorqueMessage);
            TorqueMessage::torque_op_assign_TorqueMessage_ref_f0bb5(&raw mut (*this).message_, {
                let v_2 = t_1.p();
                <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*v_2).message, message);
                (*v_2).position = position;
                (*v_2).kind = kind;
                t_1.live()
            });
        }
        if ContextualVariable::<CurrentScope, *mut Scope>::base_HasScope_14c5a() {
            // Traverse the parent scopes to find one that was created to represent a
            // specialization of something generic. If we find one, then log it and
            // continue walking the scope tree of the code that requested that
            // specialization. This allows us to collect the stack of locations that
            // caused a specialization.
            let mut scope = *ContextualVariable::<CurrentScope, *mut Scope>::base_Get_20bd7();
            while !scope.is_null() {
                rt::local!(requester, SpecializationRequester);
                SpecializationRequester::ctor(requester, Scope::GetSpecializationRequester(scope));
                let _requester = rt::guard(requester);
                if !SpecializationRequester::IsNone(requester) {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        rt::temp!(t_3, TorqueMessage);
                        vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_ff891(
                            &raw mut (*this).extra_messages_,
                            {
                                {
                                    let v_4 = t_3.p();
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        &raw mut (*v_4).message,
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8(
                                                t_5.p(),
                                                c"Note: in specialization ".as_ptr(),
                                                &raw const (*requester).name,
                                            );
                                            t_5.live()
                                        },
                                        c" requested here".as_ptr(),
                                    );

                                    (*v_4).position = __Cr_optional_15d95::<SourcePosition>::__Cr_new_T_389_566ab(
                                        &raw mut (*requester).position,
                                    );
                                    (*v_4).kind = kind;
                                }
                                t_3.live()
                            },
                        );
                    }
                    scope = (*requester).scope;
                } else {
                    scope = Declarable::ParentScope(scope as *const Declarable);
                }
            }
        }
    }

    pub unsafe fn Report(this: *const Self) {
        vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_4f2ed(
            ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
            &raw const (*this).message_,
        );
        for message in rt::each(
            vector_TorqueMessage::begin_const(&raw const (*this).extra_messages_).__i_,
            vector_TorqueMessage::end_const(&raw const (*this).extra_messages_).__i_,
        ) {
            vector_TorqueMessage::__Cr_push_back_TorqueMessage_ref_4f2ed(
                ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
                message,
            );
        }
    }

    pub unsafe fn Throw(this: *const Self) {
        let thrown_1 = rt::exception::<TorqueAbortCompilation>();
        rt::throw_plain(thrown_1, &[rt::Kind(c"N2v88internal6torque22TorqueAbortCompilationE", 0)]);
        return rt::nothing();
    }
}

pub unsafe fn ContainsUnderscore(s: basic_string_view<i8, char_traits_i8>) -> bool {
    if s.empty() {
        return false;
    }
    s.__Cr_find_i8_ptr_usize_const_b9ed5(c"_".as_ptr(), 0) != usize::MAX
}

pub unsafe fn ContainsUpperCase(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(s) {
        return false;
    }
    any_of___wrap_iter_const_i8_ptr_Lambda(
        <basic_string<i8>>::__Cr_begin_const_a7072(s),
        <basic_string<i8>>::__Cr_end_const_83253(s),
        ContainsUpperCase_Lambda { _empty: 0 },
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsUpperCase_Lambda {
    pub _empty: u8,
}

impl ContainsUpperCase_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> i32 { isupper(c as i32) }
}

/// Torque has some namespace constants that are used like language level
/// keywords, e.g.: 'True', 'Undefined', etc.
/// These do not need to follow the default naming convention for constants.
pub unsafe fn IsKeywordLikeName(s: basic_string_view<i8, char_traits_i8>) -> bool {
    find_const_i8_ptr_ptr_string_view(
        __Cr_begin_T_23_2e67b::<*const i8, 7>(IsKeywordLikeName_keyword_like_constants.p()),
        __Cr_end_T_28_45b61::<*const i8, 7>(IsKeywordLikeName_keyword_like_constants.p()),
        &raw const s,
    ) != __Cr_end_T_28_45b61::<*const i8, 7>(IsKeywordLikeName_keyword_like_constants.p())
}

pub static IsKeywordLikeName_keyword_like_constants: rt::Const<[*const i8; 7]> = rt::Const::new([
    c"True".as_ptr(),
    c"False".as_ptr(),
    c"TheHole".as_ptr(),
    c"TdzHole".as_ptr(),
    c"PromiseHole".as_ptr(),
    c"Null".as_ptr(),
    c"Undefined".as_ptr(),
]);

/// Untagged/MachineTypes like 'int32', 'intptr' etc. follow a 'all-lowercase'
/// naming convention and are those exempt from the normal type convention.
pub unsafe fn IsMachineType(s: *const basic_string<i8>) -> bool {
    find_const_i8_ptr_ptr_string(
        __Cr_begin_T_23_2e67b::<*const i8, 23>(IsMachineType_machine_types.p()),
        __Cr_end_T_28_45b61::<*const i8, 23>(IsMachineType_machine_types.p()),
        s,
    ) != __Cr_end_T_28_45b61::<*const i8, 23>(IsMachineType_machine_types.p())
}

pub static IsMachineType_machine_types: rt::Const<[*const i8; 23]> = rt::Const::new([
    c"void".as_ptr(),
    c"never".as_ptr(),
    c"int8".as_ptr(),
    c"uint8".as_ptr(),
    c"int16".as_ptr(),
    c"uint16".as_ptr(),
    c"int31".as_ptr(),
    c"uint31".as_ptr(),
    c"int32".as_ptr(),
    c"uint32".as_ptr(),
    c"int64".as_ptr(),
    c"uint64".as_ptr(),
    c"intptr".as_ptr(),
    c"uintptr".as_ptr(),
    c"float16_raw_bits".as_ptr(),
    c"float32".as_ptr(),
    c"float64".as_ptr(),
    c"float64_or_undefined_or_hole".as_ptr(),
    c"bool".as_ptr(),
    c"string".as_ptr(),
    c"bint".as_ptr(),
    c"char8".as_ptr(),
    c"char16".as_ptr(),
]);

pub unsafe fn IsLowerCamelCase(s: basic_string_view<i8, char_traits_i8>) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.op_index(0) as u8 == b'_' {
        start = 1;
    }
    islower(*s.op_index(start) as i32) != 0
        && !ContainsUnderscore(s.__Cr_substr_usize_usize_const_c71a1(start, usize::MAX))
}

pub unsafe fn IsUpperCamelCase(s: basic_string_view<i8, char_traits_i8>) -> bool {
    if s.empty() {
        return false;
    }
    let mut start: usize = 0;
    if *s.op_index(0) as u8 == b'_' {
        start = 1;
    }
    isupper(*s.op_index(start) as i32) != 0
}

pub unsafe fn IsSnakeCase(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(s) {
        return false;
    }
    !ContainsUpperCase(s)
}

pub unsafe fn IsValidNamespaceConstName(s: basic_string_view<i8, char_traits_i8>) -> bool {
    if s.empty() {
        return false;
    }
    if IsKeywordLikeName(s) {
        return true;
    }
    *s.op_index(0) as u8 == b'k' && IsUpperCamelCase(s.__Cr_substr_usize_usize_const_c71a1(1, usize::MAX))
}

pub unsafe fn IsValidTypeName(s: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_empty_const_672c8(s) {
        return false;
    }
    if IsMachineType(s) {
        return true;
    }
    IsUpperCamelCase(<basic_string<i8>>::to_string_view(s))
}

pub unsafe fn CapifyStringWithUnderscores(ret: *mut basic_string<i8>, camellified_string: *const basic_string<i8>) {
    // Special case: JSAbc yields JS_ABC, not JSABC, for any Abc.
    let js_position: usize = <basic_string<i8>>::find_i8_ptr_usize_const(camellified_string, c"JS".as_ptr(), 0);
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    let mut previousWasLowerOrDigit = false;
    let mut index: usize = 0;
    while index < <basic_string<i8>>::__Cr_size_const_a6eef(camellified_string) {
        'next: {
            let current = *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(camellified_string, index);
            if (previousWasLowerOrDigit && isupper(current as i32) != 0)
                || (js_position != usize::MAX && index == js_position.wrapping_add(2))
            {
                <basic_string<i8>>::op_add_assign(ret, b'_' as i8);
            }
            if current as u8 == b'.' || current as u8 == b'-' {
                <basic_string<i8>>::op_add_assign(ret, b'_' as i8);
                previousWasLowerOrDigit = false;
                break 'next;
            }
            <basic_string<i8>>::op_add_assign(ret, toupper(current as i32) as i8);
            previousWasLowerOrDigit = islower(current as i32) != 0 || isdigit(current as i32) != 0;
        }
        index += 1;
    }
    core::mem::forget(_result);
}

pub unsafe fn CamelifyString(ret: *mut basic_string<i8>, underscore_string: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    let mut word_beginning = true;
    for mut current in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(underscore_string).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(underscore_string).__i_,
    ) {
        if current as u8 == b'_' || current as u8 == b'-' {
            word_beginning = true;
            continue;
        }
        if word_beginning {
            current = toupper(current as i32) as i8;
        }
        <basic_string<i8>>::op_add_assign(ret, current);
        word_beginning = false;
    }
    core::mem::forget(_result);
}

pub unsafe fn SnakeifyString(ret: *mut basic_string<i8>, camel_string: *const basic_string<i8>) {
    <basic_string<i8>>::ctor(ret);
    let _result = rt::guard(ret);
    let mut previousWasLower = false;
    for current in rt::values(
        <basic_string<i8>>::__Cr_begin_const_a7072(camel_string).__i_,
        <basic_string<i8>>::__Cr_end_const_83253(camel_string).__i_,
    ) {
        if previousWasLower && isupper(current as i32) != 0 {
            <basic_string<i8>>::op_add_assign(ret, b'_' as i8);
        }
        <basic_string<i8>>::op_add_assign(ret, tolower(current as i32) as i8);
        previousWasLower = islower(current as i32) != 0;
    }
    core::mem::forget(_result);
}

pub unsafe fn DashifyString(ret: *mut basic_string<i8>, underscore_string: *const basic_string<i8>) {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, underscore_string);
    let _result = rt::guard(ret);
    replace(<basic_string<i8>>::__Cr_begin_97e26(ret), <basic_string<i8>>::end(ret), &(b'_' as i8), &(b'-' as i8));
    core::mem::forget(_result);
}

pub unsafe fn UnderlinifyPath(ret: *mut basic_string<i8>, path: *mut basic_string<i8>) {
    replace(<basic_string<i8>>::__Cr_begin_97e26(path), <basic_string<i8>>::end(path), &(b'-' as i8), &(b'_' as i8));
    replace(<basic_string<i8>>::__Cr_begin_97e26(path), <basic_string<i8>>::end(path), &(b'/' as i8), &(b'_' as i8));
    replace(<basic_string<i8>>::__Cr_begin_97e26(path), <basic_string<i8>>::end(path), &92, &(b'_' as i8));
    replace(<basic_string<i8>>::__Cr_begin_97e26(path), <basic_string<i8>>::end(path), &(b'.' as i8), &(b'_' as i8));
    transform(
        <basic_string<i8>>::__Cr_begin_97e26(path),
        <basic_string<i8>>::end(path),
        <basic_string<i8>>::__Cr_begin_97e26(path),
        Some(toupper),
    );
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, path);
}

pub unsafe fn StartsWithSingleUnderscore(str_: *const basic_string<i8>) -> bool {
    <basic_string<i8>>::__Cr_length_const_f9999(str_) >= 2
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, 0) as u8 == b'_'
        && *<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, 1) as u8 != b'_'
}

pub unsafe fn ReplaceFileContentsIfDifferent(file_path: *const basic_string<i8>, contents: *const basic_string<i8>) {
    rt::local!(old_contents_stream, ifstream);
    ifstream::ctor(old_contents_stream, <basic_string<i8>>::__Cr_c_str_const_e0295(file_path), ios_base::in_);
    let _old_contents_stream = rt::guard(old_contents_stream);
    rt::local!(old_contents, basic_string<i8>);
    <basic_string<i8>>::ctor(old_contents);
    let _old_contents = rt::guard(old_contents);
    let mut file_exists = false;
    if ios::good(rt::virtual_base_const::<ifstream, ios>(old_contents_stream, -3)) {
        file_exists = true;
        let eos: istreambuf_iterator_i8 = istreambuf_iterator_i8::new();
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(old_contents, {
                <basic_string<i8>>::ctor_istreambuf_iterator_i8_0(
                    t_1.p(),
                    istreambuf_iterator_i8::new_istream_ref(old_contents_stream as *mut istream),
                    eos,
                    rt::zeroed!(allocator<i8>),
                );
                t_1.live()
            });
        }
        ifstream::close(old_contents_stream);
    }
    if !file_exists || !op_eq_i8_char_traits_i8_allocator_i8_string_ref(old_contents, contents) {
        rt::local!(new_contents_stream, ofstream);
        ofstream::ctor(new_contents_stream);
        let _new_contents_stream = rt::guard(new_contents_stream);
        ofstream::open(new_contents_stream, <basic_string<i8>>::__Cr_c_str_const_e0295(file_path), ios_base::out);
        op_shl_i8_char_traits_i8_allocator_i8(new_contents_stream as *mut ostream, contents);
        ofstream::close(new_contents_stream);
    }
}

impl IfDefScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, d: *mut basic_string<i8>) {
        (*this).os_ = os;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).d_, d);

        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#ifdef ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#endif  // ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).d_);
    }
}

impl NamespaceScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, namespaces: initializer_list<basic_string<i8>>) {
        (*this).os_ = os;
        vector_string::__Cr_ctor_initializer_list_string_bb016(&raw mut (*this).d_, namespaces);

        for s in rt::each(vector_string::begin(&raw mut (*this).d_).__i_, vector_string::end(&raw mut (*this).d_).__i_)
        {
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"namespace ".as_ptr()),
                    s,
                ),
                c" {\n".as_ptr(),
            );
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        let range_1: iterator_range<reverse_iterator___wrap_iter_string_ptr> =
            base_Reversed_T_104_3096f::<basic_string<i8>>(&raw mut (*this).d_);
        let mut begin_1: reverse_iterator___wrap_iter_string_ptr = range_1.base_begin_const_9c209();
        let end_1: reverse_iterator___wrap_iter_string_ptr = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_5f9c1::<basic_string<i8>>(begin_1, end_1) {
            let ns = begin_1.__Cr_op_deref_const_390b9() as *const basic_string<i8>;
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr((*this).os_, c"}  // namespace ".as_ptr()),
                    ns,
                ),
                c"\n".as_ptr(),
            );
            reverse_iterator___wrap_iter_string_ptr::__Cr_op_inc_993af(&raw mut begin_1);
        }
        vector_string::__Cr_dtor_81355(&raw mut (*this).d_);
    }
}

impl IncludeGuardScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream, file_name: *mut basic_string<i8>) {
        (*this).os_ = os;
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                &raw mut (*this).d_,
                {
                    op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"V8_GEN_TORQUE_GENERATED_".as_ptr(), {
                        CapifyStringWithUnderscores(t_2.p(), file_name);
                        t_2.live()
                    });
                    t_1.live()
                },
                c"_".as_ptr(),
            );
        }

        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#ifndef ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#define ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n\n".as_ptr(),
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr((*this).os_, c"#endif  // ".as_ptr()),
                &raw const (*this).d_,
            ),
            c"\n".as_ptr(),
        );
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).d_);
    }
}

impl IncludeObjectMacrosScope {
    pub unsafe fn ctor(this: *mut Self, os: *mut ostream) {
        (*this).os_ = os;
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n// Has to be the last include (doesn't have include guards):\n#include \"src/objects/object-macros.h\"\n".as_ptr());
    }

    pub unsafe fn dtor(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr((*this).os_, c"\n#include \"src/objects/object-macros-undef.h\"\n".as_ptr());
    }
}

impl ResidueClass {
    /// 2^AlignmentLog2() is the larget power of 2 that divides all elements of the
    /// congruence class.
    pub unsafe fn AlignmentLog2(this: *const Self) -> usize {
        if (*this).value_ == 0 {
            return (*this).modulus_log_2_;
        }
        CountTrailingZeros_usize_64((*this).value_) as usize
    }
}

pub unsafe fn op_shl_ResidueClass_ref(os: *mut ostream, a: *const ResidueClass) -> *mut ostream {
    if ResidueClass::SingleValue(a).base.base.base.base.base.__Cr_has_value_const_bef97() {
        return ostream::op_shl_usize(
            os,
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_cb595(&mut ResidueClass::SingleValue(a)),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), (*a).value_),
                c" mod 2^".as_ptr(),
            ),
            (*a).modulus_log_2_,
        ),
        c"]".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessage {
    pub message: basic_string<i8>,
    pub position: __Cr_optional_15d95<SourcePosition>,
    pub kind: TorqueMessage_Kind,
}

impl rt::Destroy for TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueMessage) { TorqueMessage::dtor(this) }
}

impl TorqueMessage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).message);
        (*this).position = __Cr_optional_15d95::<SourcePosition>::__Cr_new_0c043();
    }

    #[inline]
    pub unsafe fn torque_ctor_TorqueMessage_ref_1fdcd(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn torque_ctor_TorqueMessage_ref_49033(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
    }

    #[inline]
    pub unsafe fn torque_op_assign_TorqueMessage_ref_60102(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn torque_op_assign_TorqueMessage_ref_f0bb5(this: *mut Self, p1: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).message, &raw mut (*p1).message);
        (*this).position = (*p1).position;
        (*this).kind = (*p1).kind;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message); }
}

pub type TorqueMessage_Kind = i32;
pub mod torque_message_kind {
    pub const kError: i32 = 0;
    pub const kLint: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueMessages {
    pub _empty: u8,
}

pub unsafe fn ToString_i8_array_ref_40<const N: usize>(ret: *mut basic_string<i8>, args: *const [i8; N]) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_c9601<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
    args_4: *const Type,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3ccf(
    ret: *mut basic_string<i8>,
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Type_ref_40<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const Type,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_40_9f723<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3634(
    ret: *mut basic_string<i8>,
    args: *const [i8; 11],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 2],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 13] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_i32(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_10,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_11 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_i32(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_12,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_13 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9d65(
    ret: *mut basic_string<i8>,
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_isize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_40_66651<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e45a(
    ret: *mut basic_string<i8>,
    args: *const [i8; 12],
    args_2: *mut basic_string<i8>,
    args_3: *mut *const i8,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_3,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_i8_ptr_ref_i8_array_ref_string_ref<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_i8_ptr_ref_i8_array_ref_QualifiedN<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const QualifiedName,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_QualifiedName_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4c9b(
    ret: *mut basic_string<i8>,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_868a(
    ret: *mut basic_string<i8>,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_i32(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_6d967<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_a942(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 48],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 21],
    args_8: *mut basic_string<i8>,
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_10 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4947(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const basic_string<i8>,
    args_9: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_fba91<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_0187(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ef73(
    ret: *mut basic_string<i8>,
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_QualifiedName_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_617a(
    ret: *mut basic_string<i8>,
    args: *const [i8; 15],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Type_ref_i8_array_ref_40<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_227c3<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_bfb7(
    ret: *mut basic_string<i8>,
    args: *const [i8; 17],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 7],
    args_6: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__6d087<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Identifier_ptr_ref_i8_array_ref_40<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; M],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::ast::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_16e5(
    ret: *mut basic_string<i8>,
    args: *const [i8; 18],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(ostream::op_shl_void_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_5 as *const rt::c_void,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_40_cbdc9<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e988(
    ret: *mut basic_string<i8>,
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 43],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_6a58(
    ret: *mut basic_string<i8>,
    args: *const [i8; 22],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_i<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut usize,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4d8e(
    ret: *mut basic_string<i8>,
    args: *const [i8; 24],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::source_positions::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Macro_ref(ret: *mut basic_string<i8>, args: *const [i8; 25], args_2: *const Macro) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(op_shl_Callable_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const Callable
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_167c(
    ret: *mut basic_string<i8>,
    args: *const [i8; 25],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 11],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 27],
    args_8: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_955c(
    ret: *mut basic_string<i8>,
    args: *const [i8; 26],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_40_d094d<const N: usize, const M: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_2133(
    ret: *mut basic_string<i8>,
    args: *const [i8; 27],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(op_shl_vector_const_Type_ptr_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::source_positions::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_2413(
    ret: *mut basic_string<i8>,
    args: *const [i8; 32],
    args_2: *mut i32,
    args_3: *const [i8; 5],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_i32(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f26(
    ret: *mut basic_string<i8>,
    args: *const [i8; 36],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(op_shl_vector_const_Type_ptr_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_b82e(
    ret: *mut basic_string<i8>,
    args: *const [i8; 36],
    args_2: *const Type,
    args_3: *const [i8; 29],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4a36(
    ret: *mut basic_string<i8>,
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const Type
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_744f(
    ret: *mut basic_string<i8>,
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 3] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const Type
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_aea4(
    ret: *mut basic_string<i8>,
    args: *const [i8; 42],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 33],
    args_4: *mut basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9709(
    ret: *mut basic_string<i8>,
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::ast::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_e274(
    ret: *mut basic_string<i8>,
    args: *const [i8; 44],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3855(
    ret: *mut basic_string<i8>,
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_Identifier_ptr_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 46],
    args_2: *mut *mut Identifier,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::ast::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_AbstractType_ref(
    ret: *mut basic_string<i8>,
    args: *const [i8; 49],
    args_2: *const AbstractType,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const Type
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_6e953<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
    args_6: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_173e(
    ret: *mut basic_string<i8>,
    args: *const [i8; 59],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 11],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::ast::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_64fd(
    ret: *mut basic_string<i8>,
    args: *const [i8; 64],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6
            ))),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_usize_ref_40<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut usize,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_2,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__c1d1f<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_8a7a1<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__fe477<
    const N: usize,
    const M: usize,
    const K: usize,
    const L: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
    args_7: *const [i8; L],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_3e73(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 10],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 10],
    args_8: *mut basic_string<i8>,
    args_9: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 9] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_99a9(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 12],
    args_4: *mut ResidueClass,
    args_5: *const [i8; 9],
    args_6: *mut usize,
    args_7: *const [i8; 15],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_ResidueClass_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__ec793<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; N],
    args_4: *mut usize,
    args_5: *const [i8; M],
    args_6: *mut usize,
    args_7: *const [i8; K],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_4f93(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 17],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 19],
    args_8: *const basic_string<i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_674e(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *mut *const i8,
    args_5: *const [i8; 9],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_27af(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string_view<i8, char_traits_i8>,
    args_5: *const [i8; 10],
    args_6: *mut basic_string_view<i8, char_traits_i8>,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_cf75(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 10],
    args_6: *mut *const i8,
    args_7: *const [i8; 11],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ef3e(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut basic_string_view<i8, char_traits_i8>,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_ebae(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 43],
    args_4: *mut bool,
    args_5: *const [i8; 15],
    args_6: *const bool,
    args_7: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_bool(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_bool(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_46bb(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(op_shl_vector_const_Type_ptr_ref(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_c21d(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 65],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut usize,
    args_7: *const [i8; 13],
    args_8: *mut usize,
    args_9: *const [i8; 5],
    args_10: *mut usize,
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 10] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_9 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_10,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_08c1(
    ret: *mut basic_string<i8>,
    args: *const [i8; 7],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 33],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 5] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(ostream::op_shl_usize(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_4,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_array_ref_9cc4(
    ret: *mut basic_string<i8>,
    args: *const [i8; 9],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 60],
    args_4: *const Type,
    args_5: *const [i8; 15],
    args_6: *mut *mut Identifier,
    args_7: *const [i8; 176],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 7] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3 as *const i8,
            )),
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5 as *const i8,
            )),
            Use::new::<ostream>(crate::src::torque::ast::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_6,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_i8_ptr_ref_5502(
    ret: *mut basic_string<i8>,
    args: *mut *const i8,
    args_2: *const [i8; 37],
    args_3: *mut *const i8,
    args_4: *const [i8; 12],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args_3,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_0d53(
    ret: *mut basic_string<i8>,
    args: *const basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 20],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 21],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_usize_ref(ret: *mut basic_string<i8>, args: *const usize) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<ostream>(ostream::op_shl_usize(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            *args,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_ClassType_ref_i8_array_ref(
    ret: *mut basic_string<i8>,
    args: *const ClassType,
    args_2: *const [i8; 54],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args as *const Type
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_Type_ref_i8_array_ref(ret: *mut basic_string<i8>, args: *const Type, args_2: *const [i8; 55]) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 2] = [
            Use::new::<ostream>(rt::ok!(crate::src::torque::types::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args
            ))),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_387b(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 17],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 6] = [
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_1ba5(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 45],
    args_7: *const basic_string<i8>,
    args_8: *const [i8; 2],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 8] = [
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_5,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_6 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_7,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_8 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_40(ret: *mut basic_string<i8>, args: *mut basic_string<i8>) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            args,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_string_ref_i8_array_ref_string_ref_i8_array_ref<const N: usize>(
    ret: *mut basic_string<i8>,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 2],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; N],
) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 4] = [
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_2 as *const i8,
            )),
            Use::new::<ostream>(op_shl_i8_char_traits_i8_allocator_i8(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_3,
            )),
            Use::new::<ostream>(op_shl_char_traits_i8_i8_ptr(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                args_4 as *const i8,
            )),
        ];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString(ret: *mut basic_string<i8>, args: *mut usize) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<ostream>(ostream::op_shl_usize(
            (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
            *args,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn ToString_SourcePosition_ref(ret: *mut basic_string<i8>, args: *mut SourcePosition) {
    rt::local!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] =
            [Use::new::<ostream>(crate::src::torque::source_positions::op_shl(
                (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                *args,
            ))];
    }
    stringstream::str__const(ret, stream);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MessageBuilder {
    pub message_: TorqueMessage,
    pub extra_messages_: vector_TorqueMessage,
}

impl rt::Destroy for MessageBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut MessageBuilder) {
        let _hidden = rt::hide_thrown();
        MessageBuilder::dtor(this)
    }
}

impl MessageBuilder {
    #[inline]
    pub unsafe fn Position(this: *mut Self, mut position: SourcePosition) -> *mut Self {
        __Cr_optional_15d95::<SourcePosition>::op_assign_SourcePosition_ref_0(
            &raw mut (*this).message_.position,
            &raw mut position,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // This will also get called in case the error is thrown.
        Self::Report(this);
        vector_TorqueMessage::__Cr_dtor_1d9fc(&raw mut (*this).extra_messages_);
        TorqueMessage::dtor(&raw mut (*this).message_);
    }
}

/// Used for throwing exceptions. Retrieve TorqueMessage from the contextual
/// for specific error information.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueAbortCompilation {
    pub _empty: u8,
}

pub unsafe fn Message_Kind_i8_array_ref_75<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_40::<N>(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_3e8c5<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_c9601::<N, M>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_aabc(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 10],
    args_3: *mut usize,
    args_4: *const [i8; 19],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 8],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3ccf(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_Type_ref_75<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const Type,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_Type_ref_40::<N>(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_75_d8699<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_40_9f723::<N>(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8aa8(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 11],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 2],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 3],
    args_7: *mut usize,
    args_8: *const [i8; 12],
    args_9: *mut usize,
    args_10: *const [i8; 10],
    args_11: *const i32,
    args_12: *const [i8; 5],
    args_13: *const i32,
    args_14: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3634(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                    args_12,
                    args_13,
                    args_14,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_158f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 11],
    args_3: *mut isize,
    args_4: *const [i8; 17],
    args_5: *const Type,
    args_6: *const [i8; 17],
    args_7: *const Type,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_9d65(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_75_863e3<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_40_66651::<N, M>(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_694e(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 12],
    args_3: *mut basic_string<i8>,
    args_4: *mut *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e45a(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_i8_ptr_ref_i8_array_ref_strin<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut *const i8,
    args_4: *const [i8; M],
    args_5: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_i8_ptr_ref_i8_array_ref_string_ref::<N, M>(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_i8_ptr_ref_i8_array_ref_Quali<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut *const i8,
    args_4: *const [i8; M],
    args_5: *const QualifiedName,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_i8_ptr_ref_i8_array_ref_QualifiedN::<N, M>(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_b726(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 21],
    args_5: *const *const i8,
    args_6: *const [i8; 2],
    args_7: *mut usize,
    args_8: *const [i8; 22],
    args_9: *const usize,
    args_10: *const [i8; 58],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4c9b(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_6169(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 13],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 40],
    args_5: *const i32,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_868a(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_7387d<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; K],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_6d967::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e3f2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 14],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 48],
    args_7: *mut basic_string<i8>,
    args_8: *const [i8; 21],
    args_9: *mut basic_string<i8>,
    args_10: *const basic_string<i8>,
    args_11: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_a942(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3170(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 14],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 6],
    args_7: *mut usize,
    args_8: *const [i8; 26],
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4947(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_a4291<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_fba91::<N, M>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a426(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 3],
    args_5: *mut *const i8,
    args_6: *const [i8; 33],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_0187(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_ab0c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 14],
    args_3: *const QualifiedName,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_ef73(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_Type_ref_i8_array_ref_Type_re<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const Type,
    args_4: *const [i8; M],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_Type_ref_i8_array_ref_Type_ref_40::<N, M>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5
                ));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3948(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 15],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 27],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_617a(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_Type_ref_i8_array_ref_75<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const Type,
    args_4: *const [i8; M],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_Type_ref_i8_array_ref_40::<N, M>(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_26edb<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 14],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 27],
    args_7: *mut basic_string<i8>,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_227c3::<N>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5e79(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 17],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 15],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 7],
    args_7: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_bfb7(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_734d7<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *mut usize,
    args_6: *const [i8; K],
    args_7: *mut usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__6d087::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_Identifier_ptr_ref_i8_array_r<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; M],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_Identifier_ptr_ref_i8_array_ref_40::<N, M>(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1f9b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 18],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 8],
    args_5: *const i8,
    args_6: *mut *mut Scope,
    args_7: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_16e5(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_75_3a0b9<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_40_cbdc9::<N>(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_c78c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *mut *const i8,
    args_4: *const [i8; 3],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 43],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e988(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8fc4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 22],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 15],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_6a58(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_usize_ref_i8_array_ref_usize_<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut usize,
    args_4: *const [i8; M],
    args_5: *mut usize,
    args_6: *const [i8; K],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_usize_ref_i8_array_ref_usize_ref_i::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_e702(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 24],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 58],
    args_5: *mut SourcePosition,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4d8e(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_Macro_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 25],
    args_3: *const Macro,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_Macro_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_06d4(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 25],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 6],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 11],
    args_7: *const basic_string<i8>,
    args_8: *const [i8; 27],
    args_9: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_167c(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_f37b(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 26],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 6],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 27],
    args_7: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_955c(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_75_73497<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; M],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_40_d094d::<N, M>(t_1.p(), args, args_3, args_4);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_466c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 27],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 14],
    args_5: *const vector_const_Type_ptr,
    args_6: *const [i8; 15],
    args_7: *mut SourcePosition,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_2133(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_277f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 32],
    args_3: *mut i32,
    args_4: *const [i8; 5],
    args_5: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_2413(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9411(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 36],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 14],
    args_5: *const vector_const_Type_ptr,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_4f26(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_eb09(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 36],
    args_3: *const Type,
    args_4: *const [i8; 29],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_b82e(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_55ed(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 37],
    args_3: *mut AggregateType,
    args_4: *const [i8; 20],
    args_5: *const Type,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_4a36(t_1.p(), args, args_3, args_4, args_5));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_49b5(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 39],
    args_3: *const BuiltinPointerType,
    args_4: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_744f(t_1.p(), args, args_3, args_4));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5719(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 42],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 33],
    args_5: *mut basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_aea4(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_76c3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 43],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 18],
    args_5: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_9709(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_911f(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 44],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 22],
    args_5: *mut basic_string<i8>,
    args_6: *const [i8; 3],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_e274(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_aeeb(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 45],
    args_3: *const Type,
    args_4: *const [i8; 21],
    args_5: *const Type,
    args_6: *const [i8; 16],
    args_7: *mut usize,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_3855(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_Identifier_ptr_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 46],
    args_3: *mut *mut Identifier,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_Identifier_ptr_ref(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_AbstractType_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 49],
    args_3: *const AbstractType,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_AbstractType_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_33389<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; K],
    args_7: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_6e953::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9be2(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 59],
    args_3: *mut *mut Identifier,
    args_4: *const [i8; 11],
    args_5: *const Type,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_173e(t_1.p(), args, args_3, args_4, args_5, args_6));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_9e26(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 64],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 15],
    args_5: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_6: *const [i8; 17],
    args_7: *const Type,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_64fd(t_1.p(), args, args_3, args_4, args_5, args_6, args_7));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_i8_array_ref_usize_ref_75<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_usize_ref_40::<N>(t_1.p(), args, args_3);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_f2c7f<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 13],
    args_5: *mut usize,
    args_6: *const [i8; 10],
    args_7: *mut basic_string<i8>,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__c1d1f::<N>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_7eeed<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; K],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_string_ref_8a7a1::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_c13e7<
    const N: usize,
    const M: usize,
    const K: usize,
    const L: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; N],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; M],
    args_5: *mut usize,
    args_6: *const [i8; K],
    args_7: *mut usize,
    args_8: *const [i8; L],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__fe477::<N, M, K, L>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_477c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 10],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 6],
    args_7: *mut usize,
    args_8: *const [i8; 10],
    args_9: *mut basic_string<i8>,
    args_10: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_3e73(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8364(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 12],
    args_5: *mut ResidueClass,
    args_6: *const [i8; 9],
    args_7: *mut usize,
    args_8: *const [i8; 15],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_99a9(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_fea03<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; N],
    args_5: *mut usize,
    args_6: *const [i8; M],
    args_7: *mut usize,
    args_8: *const [i8; K],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                torque_ToString_i8_array_ref_string_ref_i8_array_ref_usize_ref__ec793::<N, M, K>(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_1a39(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 17],
    args_5: *mut usize,
    args_6: *const [i8; 5],
    args_7: *mut basic_string<i8>,
    args_8: *const [i8; 19],
    args_9: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_4f93(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_cb65(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 21],
    args_5: *mut *const i8,
    args_6: *const [i8; 9],
    args_7: *mut basic_string<i8>,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_674e(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_a417(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 22],
    args_5: *mut basic_string_view<i8, char_traits_i8>,
    args_6: *const [i8; 10],
    args_7: *mut basic_string_view<i8, char_traits_i8>,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_27af(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3f17(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 3],
    args_5: *mut *const i8,
    args_6: *const [i8; 10],
    args_7: *mut *const i8,
    args_8: *const [i8; 11],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_cf75(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_3daa(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 3],
    args_5: *mut basic_string_view<i8, char_traits_i8>,
    args_6: *const [i8; 38],
    args_7: *const Type,
    args_8: *const [i8; 5],
    args_9: *mut basic_string_view<i8, char_traits_i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_ef3e(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9
                ));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_382a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 43],
    args_5: *mut bool,
    args_6: *const [i8; 15],
    args_7: *const bool,
    args_8: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_ebae(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_8c5d(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 57],
    args_5: *mut vector_const_Type_ptr,
    args_6: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_46bb(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_0401(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 65],
    args_5: *mut usize,
    args_6: *const [i8; 5],
    args_7: *mut usize,
    args_8: *const [i8; 13],
    args_9: *mut usize,
    args_10: *const [i8; 5],
    args_11: *mut usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_c21d(
                    t_1.p(),
                    args,
                    args_3,
                    args_4,
                    args_5,
                    args_6,
                    args_7,
                    args_8,
                    args_9,
                    args_10,
                    args_11,
                );
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_2113(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 7],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 6],
    args_5: *mut usize,
    args_6: *const [i8; 33],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_array_ref_08c1(t_1.p(), args, args_3, args_4, args_5, args_6);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_array_ref_5104(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const [i8; 9],
    args_3: *mut basic_string<i8>,
    args_4: *const [i8; 60],
    args_5: *const Type,
    args_6: *const [i8; 15],
    args_7: *mut *mut Identifier,
    args_8: *const [i8; 176],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_i8_array_ref_9cc4(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_i8_ptr_ref_cabc(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut *const i8,
    args_3: *const [i8; 37],
    args_4: *mut *const i8,
    args_5: *const [i8; 12],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_i8_ptr_ref_5502(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_b7f3(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 20],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 21],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_0d53(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_ClassType_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const ClassType,
    args_3: *const [i8; 54],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_ClassType_ref_i8_array_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Type_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *const Type,
    args_3: *const [i8; 55],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                rt::ok!(ToString_Type_ref_i8_array_ref(t_1.p(), args, args_3));
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_aa8c(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 35],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 17],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_387b(t_1.p(), args, args_3, args_4, args_5, args_6, args_7);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_string_ref_086a(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 35],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 45],
    args_8: *const basic_string<i8>,
    args_9: *const [i8; 2],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_1ba5(t_1.p(), args, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message(ret: *mut MessageBuilder, kind: TorqueMessage_Kind, args: *mut basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_40(t_1.p(), args);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Message_Kind_string_ref_i8_array_ref_string_ref_i8_arra<const N: usize>(
    ret: *mut MessageBuilder,
    kind: TorqueMessage_Kind,
    args: *mut basic_string<i8>,
    args_3: *const [i8; 2],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; N],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        MessageBuilder::ctor(
            ret,
            {
                ToString_string_ref_i8_array_ref_string_ref_i8_array_ref::<N>(t_1.p(), args, args_3, args_4, args_5);
                t_1.live()
            },
            kind,
        );
    }
}

pub unsafe fn Error_i8_array_ref_80<const N: usize>(ret: *mut MessageBuilder, args: *const [i8; N]) {
    Message_Kind_i8_array_ref_75::<N>(ret, torque_message_kind::kError, args);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a1b9d<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_3e8c5::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
    );
}

pub unsafe fn Error_i8_array_ref_4e72(
    ret: *mut MessageBuilder,
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    Message_i8_array_ref_aabc(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_i8_array_ref_Type_ref_80<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const Type,
) {
    rt::ok!(Message_Kind_i8_array_ref_Type_ref_75::<N>(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_80_ba955<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_75_d8699::<N>(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn Error_i8_array_ref_7862(
    ret: *mut MessageBuilder,
    args: *const [i8; 11],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 2],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
    args_6: *mut usize,
    args_7: *const [i8; 12],
    args_8: *mut usize,
    args_9: *const [i8; 10],
    args_10: *const i32,
    args_11: *const [i8; 5],
    args_12: *const i32,
    args_13: *const [i8; 11],
) {
    Message_i8_array_ref_8aa8(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
        args_11,
        args_12,
        args_13,
    );
}

pub unsafe fn Error_i8_array_ref_99e4(
    ret: *mut MessageBuilder,
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::ok!(Message_i8_array_ref_158f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_80_0127d<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_75_863e3::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn Error_i8_array_ref_i8_ptr_ref_i8_array_ref_string_ref<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    Message_Kind_i8_array_ref_i8_ptr_ref_i8_array_ref_strin::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
    );
}

pub unsafe fn Error_i8_array_ref_i8_ptr_ref_i8_array_ref_QualifiedN<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const QualifiedName,
) {
    Message_Kind_i8_array_ref_i8_ptr_ref_i8_array_ref_Quali::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
    );
}

pub unsafe fn Error_i8_array_ref_9dfb(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    Message_i8_array_ref_b726(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn Error_i8_array_ref_1433(
    ret: *mut MessageBuilder,
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_6169(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_fd5bd<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_7387d::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
    );
}

pub unsafe fn Error_i8_array_ref_c81d(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 48],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 21],
    args_8: *mut basic_string<i8>,
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    Message_i8_array_ref_e3f2(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
    );
}

pub unsafe fn Error_i8_array_ref_cddb(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const basic_string<i8>,
    args_9: *const [i8; 2],
) {
    Message_i8_array_ref_3170(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_5bfe1<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_a4291::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
    );
}

pub unsafe fn Error_i8_array_ref_e1b6(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    Message_i8_array_ref_a426(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_7545(
    ret: *mut MessageBuilder,
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    Message_i8_array_ref_ab0c(ret, torque_message_kind::kError, args, args_2, args_3);
}

pub unsafe fn Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
    args_4: *const Type,
) {
    rt::ok!(Message_Kind_i8_array_ref_Type_ref_i8_array_ref_Type_re::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4
    ));
}

pub unsafe fn Error_i8_array_ref_dd1c(
    ret: *mut MessageBuilder,
    args: *const [i8; 15],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_3948(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_Type_ref_i8_array_ref_80<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
) {
    rt::ok!(Message_Kind_i8_array_ref_Type_ref_i8_array_ref_75::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3
    ));
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_945d1<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 2],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_26edb::<N>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
}

pub unsafe fn Error_i8_array_ref_d2e9(
    ret: *mut MessageBuilder,
    args: *const [i8; 17],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 7],
    args_6: *mut basic_string<i8>,
) {
    Message_i8_array_ref_5e79(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_usize_ref__c884d<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_734d7::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
    );
}

pub unsafe fn Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; M],
) {
    Message_Kind_i8_array_ref_Identifier_ptr_ref_i8_array_r::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn Error_i8_array_ref_6184(
    ret: *mut MessageBuilder,
    args: *const [i8; 18],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    Message_i8_array_ref_1f9b(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_80_9533b<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_75_3a0b9::<N>(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn Error_i8_array_ref_28dd(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 43],
) {
    Message_i8_array_ref_c78c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_ece4(
    ret: *mut MessageBuilder,
    args: *const [i8; 22],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_8fc4(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_i<const N: usize, const M: usize, const K: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut usize,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
) {
    Message_Kind_i8_array_ref_usize_ref_i8_array_ref_usize_::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
    );
}

pub unsafe fn Error_i8_array_ref_cad3(
    ret: *mut MessageBuilder,
    args: *const [i8; 24],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    Message_i8_array_ref_e702(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_Macro_ref(ret: *mut MessageBuilder, args: *const [i8; 25], args_2: *const Macro) {
    rt::ok!(Message_i8_array_ref_Macro_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_i8_array_ref_025a(
    ret: *mut MessageBuilder,
    args: *const [i8; 25],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 11],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 27],
    args_8: *mut basic_string<i8>,
) {
    Message_i8_array_ref_06d4(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error_i8_array_ref_fc58(
    ret: *mut MessageBuilder,
    args: *const [i8; 26],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
) {
    Message_i8_array_ref_f37b(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1<const N: usize, const M: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_75_73497::<N, M>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn Error_i8_array_ref_3390(
    ret: *mut MessageBuilder,
    args: *const [i8; 27],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::ok!(Message_i8_array_ref_466c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn Error_i8_array_ref_5ceb(
    ret: *mut MessageBuilder,
    args: *const [i8; 32],
    args_2: *mut i32,
    args_3: *const [i8; 5],
    args_4: *const basic_string<i8>,
) {
    Message_i8_array_ref_277f(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_a0c8(
    ret: *mut MessageBuilder,
    args: *const [i8; 36],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_9411(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_9856(
    ret: *mut MessageBuilder,
    args: *const [i8; 36],
    args_2: *const Type,
    args_3: *const [i8; 29],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_eb09(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_19b6(
    ret: *mut MessageBuilder,
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::ok!(Message_i8_array_ref_55ed(ret, torque_message_kind::kError, args, args_2, args_3, args_4));
}

pub unsafe fn Error_i8_array_ref_db0d(
    ret: *mut MessageBuilder,
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_49b5(ret, torque_message_kind::kError, args, args_2, args_3));
}

pub unsafe fn Error_i8_array_ref_d3c6(
    ret: *mut MessageBuilder,
    args: *const [i8; 42],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 33],
    args_4: *mut basic_string<i8>,
) {
    Message_i8_array_ref_5719(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_bce2(
    ret: *mut MessageBuilder,
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const basic_string<i8>,
) {
    Message_i8_array_ref_76c3(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_i8_array_ref_fa46(
    ret: *mut MessageBuilder,
    args: *const [i8; 44],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string<i8>,
    args_5: *const [i8; 3],
) {
    Message_i8_array_ref_911f(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_58f7(
    ret: *mut MessageBuilder,
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_aeeb(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7
    ));
}

pub unsafe fn Error_i8_array_ref_Identifier_ptr_ref(
    ret: *mut MessageBuilder,
    args: *const [i8; 46],
    args_2: *mut *mut Identifier,
) {
    Message_i8_array_ref_Identifier_ptr_ref(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn Error_i8_array_ref_AbstractType_ref(
    ret: *mut MessageBuilder,
    args: *const [i8; 49],
    args_2: *const AbstractType,
) {
    rt::ok!(Message_i8_array_ref_AbstractType_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a7e6b<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
    args_6: *const basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_33389::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
    );
}

pub unsafe fn Error_i8_array_ref_1cbd(
    ret: *mut MessageBuilder,
    args: *const [i8; 59],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 11],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::ok!(Message_i8_array_ref_9be2(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5));
}

pub unsafe fn Error_i8_array_ref_6b3f(
    ret: *mut MessageBuilder,
    args: *const [i8; 64],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 15],
    args_4: *mut ListPrintAdaptor_vector_const_Type_ptr_Lambda,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::ok!(Message_i8_array_ref_9e26(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6));
}

pub unsafe fn Error_i8_array_ref_usize_ref_80<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut usize,
) {
    Message_Kind_i8_array_ref_usize_ref_75::<N>(ret, torque_message_kind::kError, args, args_2);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_usize_ref__559e5<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 13],
    args_4: *mut usize,
    args_5: *const [i8; 10],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_f2c7f::<N>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_c4905<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_strin_7eeed::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
    );
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_usize_ref__1e3f3<
    const N: usize,
    const M: usize,
    const K: usize,
    const L: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
    args_6: *mut usize,
    args_7: *const [i8; L],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_c13e7::<N, M, K, L>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
}

pub unsafe fn Error_i8_array_ref_903d(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 10],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 10],
    args_8: *mut basic_string<i8>,
    args_9: *const [i8; 11],
) {
    Message_i8_array_ref_477c(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
    );
}

pub unsafe fn Error_i8_array_ref_0a74(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 12],
    args_4: *mut ResidueClass,
    args_5: *const [i8; 9],
    args_6: *mut usize,
    args_7: *const [i8; 15],
) {
    Message_i8_array_ref_8364(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn torque_Error_i8_array_ref_string_ref_i8_array_ref_usize_ref__5334b<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; N],
    args_4: *mut usize,
    args_5: *const [i8; M],
    args_6: *mut usize,
    args_7: *const [i8; K],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_usize_fea03::<N, M, K>(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
    );
}

pub unsafe fn Error_i8_array_ref_cdf8(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 17],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 19],
    args_8: *const basic_string<i8>,
) {
    Message_i8_array_ref_1a39(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error_i8_array_ref_b0cc(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *mut *const i8,
    args_5: *const [i8; 9],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_cb65(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_4133(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *mut basic_string_view<i8, char_traits_i8>,
    args_5: *const [i8; 10],
    args_6: *mut basic_string_view<i8, char_traits_i8>,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_a417(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_5d56(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 10],
    args_6: *mut *const i8,
    args_7: *const [i8; 11],
) {
    Message_i8_array_ref_3f17(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_6268(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut basic_string_view<i8, char_traits_i8>,
    args_5: *const [i8; 38],
    args_6: *const Type,
    args_7: *const [i8; 5],
    args_8: *mut basic_string_view<i8, char_traits_i8>,
) {
    rt::ok!(Message_i8_array_ref_3daa(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8
    ));
}

pub unsafe fn Error_i8_array_ref_5bd3(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 43],
    args_4: *mut bool,
    args_5: *const [i8; 15],
    args_6: *const bool,
    args_7: *const [i8; 2],
) {
    Message_i8_array_ref_382a(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6, args_7);
}

pub unsafe fn Error_i8_array_ref_687c(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    Message_i8_array_ref_8c5d(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_3226(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 65],
    args_4: *mut usize,
    args_5: *const [i8; 5],
    args_6: *mut usize,
    args_7: *const [i8; 13],
    args_8: *mut usize,
    args_9: *const [i8; 5],
    args_10: *mut usize,
) {
    Message_i8_array_ref_0401(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
        args_9,
        args_10,
    );
}

pub unsafe fn Error_i8_array_ref_ca7b(
    ret: *mut MessageBuilder,
    args: *const [i8; 7],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *mut usize,
    args_5: *const [i8; 33],
) {
    Message_i8_array_ref_2113(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5);
}

pub unsafe fn Error_i8_array_ref_1f99(
    ret: *mut MessageBuilder,
    args: *const [i8; 9],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 60],
    args_4: *const Type,
    args_5: *const [i8; 15],
    args_6: *mut *mut Identifier,
    args_7: *const [i8; 176],
) {
    rt::ok!(Message_i8_array_ref_5104(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7
    ));
}

pub unsafe fn Error_i8_ptr_ref_f894(
    ret: *mut MessageBuilder,
    args: *mut *const i8,
    args_2: *const [i8; 37],
    args_3: *mut *const i8,
    args_4: *const [i8; 12],
) {
    Message_i8_ptr_ref_cabc(ret, torque_message_kind::kError, args, args_2, args_3, args_4);
}

pub unsafe fn Error_ClassType_ref_i8_array_ref(
    ret: *mut MessageBuilder,
    args: *const ClassType,
    args_2: *const [i8; 54],
) {
    rt::ok!(Message_ClassType_ref_i8_array_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_Type_ref_i8_array_ref(ret: *mut MessageBuilder, args: *const Type, args_2: *const [i8; 55]) {
    rt::ok!(Message_Type_ref_i8_array_ref(ret, torque_message_kind::kError, args, args_2));
}

pub unsafe fn Error_string_ref_dca7(
    ret: *mut MessageBuilder,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 17],
) {
    Message_string_ref_aa8c(ret, torque_message_kind::kError, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Error_string_ref_4487(
    ret: *mut MessageBuilder,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 45],
    args_7: *const basic_string<i8>,
    args_8: *const [i8; 2],
) {
    Message_string_ref_086a(
        ret,
        torque_message_kind::kError,
        args,
        args_2,
        args_3,
        args_4,
        args_5,
        args_6,
        args_7,
        args_8,
    );
}

pub unsafe fn Error(ret: *mut MessageBuilder, args: *mut basic_string<i8>) {
    Message(ret, torque_message_kind::kError, args);
}

pub unsafe fn Lint<const N: usize>(ret: *mut MessageBuilder, args: *const [i8; N]) {
    Message_Kind_i8_array_ref_75::<N>(ret, torque_message_kind::kLint, args);
}

pub unsafe fn Lint_i8_array_ref_3734(
    ret: *mut MessageBuilder,
    args: *const [i8; 12],
    args_2: *mut basic_string<i8>,
    args_3: *mut *const i8,
) {
    Message_i8_array_ref_694e(ret, torque_message_kind::kLint, args, args_2, args_3);
}

pub unsafe fn Lint_i8_array_ref_string_ref_84<const N: usize>(
    ret: *mut MessageBuilder,
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
) {
    torque_Message_Kind_i8_array_ref_string_ref_75_d8699::<N>(ret, torque_message_kind::kLint, args, args_2);
}

pub unsafe fn Lint_i8_array_ref_87a3(
    ret: *mut MessageBuilder,
    args: *const [i8; 8],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 17],
) {
    torque_Message_Kind_i8_array_ref_string_ref_i8_array_ref_75_863e3::<8, 17>(
        ret,
        torque_message_kind::kLint,
        args,
        args_2,
        args_3,
    );
}

pub unsafe fn Lint_string_ref_ec03(
    ret: *mut MessageBuilder,
    args: *const basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 20],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 21],
) {
    Message_string_ref_b7f3(ret, torque_message_kind::kLint, args, args_2, args_3, args_4, args_5, args_6);
}

pub unsafe fn Lint_string_ref_i8_array_ref_string_ref_i8_array_ref<const N: usize>(
    ret: *mut MessageBuilder,
    args: *mut basic_string<i8>,
    args_2: *const [i8; 2],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; N],
) {
    Message_Kind_string_ref_i8_array_ref_string_ref_i8_arra::<N>(
        ret,
        torque_message_kind::kLint,
        args,
        args_2,
        args_3,
        args_4,
    );
}

pub unsafe fn ReportError<const N: usize>(args: *const [i8; N]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_80::<N>(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_21e9d<
    const N: usize,
    const M: usize,
>(
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *mut basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_a1b9d::<N, M>(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_1b08(
    args: *const [i8; 10],
    args_2: *mut usize,
    args_3: *const [i8; 19],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 8],
    args_6: *mut usize,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_4e72(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Type_ref_95<const N: usize>(args: *const [i8; N], args_2: *const Type) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_Type_ref_80::<N>(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_95_9c839<const N: usize>(
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_80_ba955::<N>(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_c6b9(
    args: *const [i8; 11],
    args_2: *mut isize,
    args_3: *const [i8; 17],
    args_4: *const Type,
    args_5: *const [i8; 17],
    args_6: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_99e4(t_1.p(), args, args_2, args_3, args_4, args_5, args_6));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_i8_ptr_ref_i8_array_ref_string_ref<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_i8_ptr_ref_i8_array_ref_string_ref::<N, M>(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_i8_ptr_ref_i8_array_ref_QualifiedN<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *mut *const i8,
    args_3: *const [i8; M],
    args_4: *const QualifiedName,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_i8_ptr_ref_i8_array_ref_QualifiedN::<N, M>(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fc27(
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 21],
    args_4: *const *const i8,
    args_5: *const [i8; 2],
    args_6: *mut usize,
    args_7: *const [i8; 22],
    args_8: *const usize,
    args_9: *const [i8; 58],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_9dfb(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_e58db<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_80_0127d::<N, M>(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_8f2d(
    args: *const [i8; 13],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 40],
    args_4: *const i32,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_1433(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_string_ref_4c997<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; M],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; K],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_fd5bd::<N, M, K>(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_2e55(
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 48],
    args_6: *mut basic_string<i8>,
    args_7: *const [i8; 21],
    args_8: *mut basic_string<i8>,
    args_9: *const basic_string<i8>,
    args_10: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_c81d(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
                args_6,
                args_7,
                args_8,
                args_9,
                args_10,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_5cbd(
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 6],
    args_6: *mut usize,
    args_7: *const [i8; 26],
    args_8: *const basic_string<i8>,
    args_9: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_cddb(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_4dd3(
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 22],
    args_4: *const basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_string_ref_5bfe1::<14, 22>(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_93bd(
    args: *const [i8; 14],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 3],
    args_4: *mut *const i8,
    args_5: *const [i8; 33],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_e1b6(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_5891(
    args: *const [i8; 14],
    args_2: *const QualifiedName,
    args_3: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_7545(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Type_ref_i8_array_ref_Type_ref_95<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_Type_ref_i8_array_ref_Type_ref_80::<N, M>(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4
            ));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_ee7d(
    args: *const [i8; 15],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 27],
    args_4: *const Type,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_dd1c(t_1.p(), args, args_2, args_3, args_4, args_5));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Type_ref_i8_array_ref_95<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *const Type,
    args_3: *const [i8; M],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_Type_ref_i8_array_ref_80::<N, M>(t_1.p(), args, args_2, args_3));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_f9f8(
    args: *const [i8; 17],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 22],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_Identifier_ptr_ref_i8_array_ref_80::<17, 22>(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_082e(
    args: *const [i8; 18],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 8],
    args_4: *const i8,
    args_5: *mut *mut Scope,
    args_6: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_6184(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_95_63f03<const N: usize>(
    args: *const [i8; N],
    args_2: *const basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_80_9533b::<N>(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d26d(
    args: *const [i8; 22],
    args_2: *mut *const i8,
    args_3: *const [i8; 3],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 43],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_28dd(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_usize_ref_i8_array_ref_usize_ref_i<
    const N: usize,
    const M: usize,
    const K: usize,
>(
    args: *const [i8; N],
    args_2: *mut usize,
    args_3: *const [i8; M],
    args_4: *mut usize,
    args_5: *const [i8; K],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_usize_ref_i8_array_ref_usize_ref_i::<N, M, K>(
                t_1.p(),
                args,
                args_2,
                args_3,
                args_4,
                args_5,
            );
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_95f3(
    args: *const [i8; 24],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 58],
    args_4: *mut SourcePosition,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_cad3(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Macro_ref(args: *const [i8; 25], args_2: *const Macro) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_Macro_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_cb4a(
    args: *const [i8; 25],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 11],
    args_6: *const basic_string<i8>,
    args_7: *const [i8; 27],
    args_8: *mut basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_025a(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_fcc7(
    args: *const [i8; 26],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 6],
    args_4: *const basic_string<i8>,
    args_5: *const [i8; 27],
    args_6: *mut basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_fc58(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn torque_ReportError_i8_array_ref_string_ref_i8_array_ref_95_18edb<const N: usize, const M: usize>(
    args: *const [i8; N],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; M],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            torque_Error_i8_array_ref_string_ref_i8_array_ref_80_a32d1::<N, M>(t_1.p(), args, args_2, args_3);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_66da(
    args: *const [i8; 27],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 15],
    args_6: *mut SourcePosition,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_3390(t_1.p(), args, args_2, args_3, args_4, args_5, args_6));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7f49(
    args: *const [i8; 36],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 14],
    args_4: *const vector_const_Type_ptr,
    args_5: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_a0c8(t_1.p(), args, args_2, args_3, args_4, args_5));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_b068(
    args: *const [i8; 37],
    args_2: *mut AggregateType,
    args_3: *const [i8; 20],
    args_4: *const Type,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_19b6(t_1.p(), args, args_2, args_3, args_4));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_61e3(
    args: *const [i8; 39],
    args_2: *const BuiltinPointerType,
    args_3: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_db0d(t_1.p(), args, args_2, args_3));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_a0d5(
    args: *const [i8; 42],
    args_2: *mut basic_string<i8>,
    args_3: *const [i8; 33],
    args_4: *mut basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_d3c6(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_7f9b(
    args: *const [i8; 43],
    args_2: *mut *mut Identifier,
    args_3: *const [i8; 18],
    args_4: *const basic_string<i8>,
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_bce2(t_1.p(), args, args_2, args_3, args_4);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_a16c(
    args: *const [i8; 45],
    args_2: *const Type,
    args_3: *const [i8; 21],
    args_4: *const Type,
    args_5: *const [i8; 16],
    args_6: *mut usize,
    args_7: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_58f7(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_Identifier_ptr_ref(args: *const [i8; 46], args_2: *mut *mut Identifier) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_Identifier_ptr_ref(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_AbstractType_ref(args: *const [i8; 49], args_2: *const AbstractType) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_i8_array_ref_AbstractType_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_usize_ref_95<const N: usize>(args: *const [i8; N], args_2: *mut usize) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_usize_ref_80::<N>(t_1.p(), args, args_2);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_i8_array_ref_d0be(
    args: *const [i8; 7],
    args_2: *const basic_string<i8>,
    args_3: *const [i8; 57],
    args_4: *mut vector_const_Type_ptr,
    args_5: *const [i8; 2],
) -> ! {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_i8_array_ref_687c(t_1.p(), args, args_2, args_3, args_4, args_5);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_ClassType_ref_i8_array_ref(args: *const ClassType, args_2: *const [i8; 54]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_ClassType_ref_i8_array_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_Type_ref_i8_array_ref(args: *const Type, args_2: *const [i8; 55]) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            rt::ok!(Error_Type_ref_i8_array_ref(t_1.p(), args, args_2));
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string_ref_5b24(
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 17],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_string_ref_dca7(t_1.p(), args, args_2, args_3, args_4, args_5, args_6);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string_ref_96b2(
    args: *mut basic_string<i8>,
    args_2: *const [i8; 3],
    args_3: *const basic_string<i8>,
    args_4: *const [i8; 35],
    args_5: *const basic_string<i8>,
    args_6: *const [i8; 45],
    args_7: *const basic_string<i8>,
    args_8: *const [i8; 2],
) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error_string_ref_4487(t_1.p(), args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
            t_1.live()
        });
        return rt::nothing();
    }
}

pub unsafe fn ReportError_string(args: *mut basic_string<i8>) {
    rt::temp!(t_1, MessageBuilder);
    {
        MessageBuilder::Throw({
            Error(t_1.p(), args);
            t_1.live()
        });
        return rt::nothing();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Deduplicator<T> {
    pub storage_: unordered_set<
        T,
        hash<T>,
        __Cr_equal_to_7c429<T>,
        allocator<T>,
        __Cr___hash_table_761e3<T, hash<T>, __Cr_equal_to_7c429<T>>,
    >,
    pub _of: std::marker::PhantomData<T>,
}

impl rt::Destroy for Deduplicator<BuiltinPointerType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator<BuiltinPointerType>) {
        Deduplicator::<BuiltinPointerType>::torque_dtor_9b96d(this)
    }
}

impl<T: Copy> Deduplicator<T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            storage_: unordered_set::<
                T,
                hash<T>,
                __Cr_equal_to_7c429<T>,
                allocator<T>,
                __Cr___hash_table_761e3<T, hash<T>, __Cr_equal_to_7c429<T>>,
            >::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        unordered_set::<
            T,
            hash<T>,
            __Cr_equal_to_7c429<T>,
            allocator<T>,
            __Cr___hash_table_761e3<T, hash<T>, __Cr_equal_to_7c429<T>>,
        >::ctor(&raw mut (*this).storage_, &raw mut (*p1).storage_);
    }
}

impl Deduplicator<BuiltinPointerType> {
    #[inline]
    pub unsafe fn torque_dtor_9b96d(this: *mut Self) { unordered_set_2d68::__Cr_dtor_a9ee4(&raw mut (*this).storage_); }

    #[inline]
    pub unsafe fn Add_BuiltinPointerType(this: *mut Self, x: *mut BuiltinPointerType) -> *const BuiltinPointerType {
        unordered_set_2d68::insert_BuiltinPointerType_ref(&raw mut (*this).storage_, x).first.op_deref()
    }
}

impl rt::Destroy for Deduplicator<UnionType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Deduplicator<UnionType>) { Deduplicator::<UnionType>::torque_dtor_62a9d(this) }
}

impl Deduplicator<UnionType> {
    #[inline]
    pub unsafe fn torque_dtor_62a9d(this: *mut Self) {
        unordered_set_UnionType_hash_UnionType::__Cr_dtor_5f079(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn Add(this: *mut Self, x: *mut UnionType) -> *const UnionType {
        unordered_set_UnionType_hash_UnionType::insert_UnionType_ref(&raw mut (*this).storage_, x).first.op_deref()
    }
}

pub unsafe fn DereferenceIfPointer_const_Type(x: *const Type) -> *const Type { x }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListPrintAdaptor<T, L> {
    pub list: *const T,
    pub separator: *const basic_string<i8>,
    pub transformer: L,
}

pub type ListPrintAdaptor_vector_const_Type_ptr_Lambda =
    ListPrintAdaptor<vector_const_Type_ptr, PrintList_Lambda<vector_const_Type_ptr>>;

pub type ListPrintAdaptor_vector_const_Type_ptr_fn_ref =
    ListPrintAdaptor<vector_const_Type_ptr, Option<unsafe fn(*mut basic_string<i8>, *const Type)>>;

pub type ListPrintAdaptor_vector_string_Lambda = ListPrintAdaptor<vector_string, PrintList_Lambda<vector_string>>;

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_const_Type_ptr_Lambda,
) -> *mut ostream {
    let mut first = true;
    for e in
        rt::each(vector_const_Type_ptr::begin_const((*l).list).__i_, vector_const_Type_ptr::end_const((*l).list).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        rt::ok!(crate::src::torque::types::op_shl(
            os,
            DereferenceIfPointer_const_Type(PrintList_Lambda::<vector_const_Type_ptr>::call_Type_ptr_ref(
                &raw const (*l).transformer,
                *e
            ))
        ));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_GenericParameters_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor<GenericParameters, *mut op_shl_Lambda>,
) -> *mut ostream {
    let mut first = true;
    for e in rt::each(GenericParameters::begin_const((*l).list).__i_, GenericParameters::end_const((*l).list).__i_) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(os, {
                op_shl_Lambda::call(t_1.p(), (*l).transformer, e);
                t_1.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_fn_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_const_Type_ptr_fn_ref,
) -> *mut ostream {
    let mut first = true;
    for e in
        rt::each(vector_const_Type_ptr::begin_const((*l).list).__i_, vector_const_Type_ptr::end_const((*l).list).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(os, {
                rt::ok!(rt::known((*l).transformer)(t_1.p(), *e));
                t_1.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_Block_ptr_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor<__Cr_vector_Block_ptr_27b0a, *mut op_shl_Lambda_412>,
) -> *mut ostream {
    let mut first = true;
    for e in rt::each(
        __Cr_vector_Block_ptr_27b0a::begin_const((*l).list).__i_,
        __Cr_vector_Block_ptr_27b0a::end_const((*l).list).__i_,
    ) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        ostream::op_shl_usize(os, op_shl_Lambda_412::call((*l).transformer, *e));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor<vector_const_Type_ptr, *mut op_shl_Lambda_199>,
) -> *mut ostream {
    let mut first = true;
    for e in
        rt::each(vector_const_Type_ptr::begin_const((*l).list).__i_, vector_const_Type_ptr::end_const((*l).list).__i_)
    {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        rt::ok!(crate::src::torque::types::op_shl(os, op_shl_Lambda_199::call((*l).transformer, *e)));
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_string_Lambda_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor_vector_string_Lambda,
) -> *mut ostream {
    let mut first = true;
    for e in rt::each(vector_string::begin_const((*l).list).__i_, vector_string::end_const((*l).list).__i_) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(os, {
                PrintList_Lambda::<vector_string>::call(t_1.p(), &raw const (*l).transformer, e);
                t_1.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_vector_string_Lambda_ref_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor<vector_string, *mut RustGenerator_EmitBlockWithDeclarations_Lambda>,
) -> *mut ostream {
    let mut first = true;
    for e in rt::each(vector_string::begin_const((*l).list).__i_, vector_string::end_const((*l).list).__i_) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(os, {
                RustGenerator_EmitBlockWithDeclarations_Lambda::call(t_1.p(), (*l).transformer, e);
                t_1.live()
            });
        }
    }
    os
}

#[inline]
pub unsafe fn op_shl_ListPrintAdaptor_fa98_ref(
    os: *mut ostream,
    l: *const ListPrintAdaptor<vector_pair_string_string, *mut WriteFunctionHead_Lambda>,
) -> *mut ostream {
    let mut first = true;
    for e in rt::each(
        vector_pair_string_string::begin_const((*l).list).__i_,
        vector_pair_string_string::end_const((*l).list).__i_,
    ) {
        if first {
            first = false;
        } else {
            op_shl_i8_char_traits_i8_allocator_i8(os, (*l).separator);
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_i8_char_traits_i8_allocator_i8(os, {
                WriteFunctionHead_Lambda::call_pair_string_string(t_1.p(), (*l).transformer, e);
                t_1.live()
            });
        }
    }
    os
}

pub unsafe fn PrintList<T: Copy>(
    list: *const __Cr_vector_a38e9<T, allocator<T>>,
    separator: *const basic_string<i8>,
) -> ListPrintAdaptor<__Cr_vector_a38e9<T, allocator<T>>, PrintList_Lambda<__Cr_vector_a38e9<T, allocator<T>>>> {
    let id = PrintList_Lambda::<__Cr_vector_a38e9<T, allocator<T>>> { _empty: 0, _of: std::marker::PhantomData };
    ListPrintAdaptor::<__Cr_vector_a38e9<T, allocator<T>>, PrintList_Lambda<__Cr_vector_a38e9<T, allocator<T>>>> {
        list,
        separator,
        transformer: id,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintList_Lambda<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl PrintList_Lambda<vector_const_Type_ptr> {
    #[inline]
    pub unsafe fn call_Type_ptr_ref(this: *const Self, el: *const Type) -> *const Type { el }
}

impl PrintList_Lambda<vector_string> {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: *const Self, el: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, el);
    }
}

pub unsafe fn PrintList_T<T: Copy, U: Copy>(
    list: *const __Cr_vector_a38e9<T, allocator<T>>,
    separator: *const basic_string<i8>,
    transformer: U,
) -> ListPrintAdaptor<__Cr_vector_a38e9<T, allocator<T>>, U> {
    ListPrintAdaptor::<__Cr_vector_a38e9<T, allocator<T>>, U> { list, separator, transformer }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_GenericParameters(
    os: *mut ostream,
    list: *const GenericParameters,
    transform: *mut op_shl_Lambda,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_ListPrintAdaptor_GenericParameters_Lambda_ref_ref(
            os,
            &PrintList_T::<GenericParameter, *mut op_shl_Lambda>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform,
            ),
        );
    }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_const_Type_ptr(
    os: *mut ostream,
    list: *const vector_const_Type_ptr,
    transform: *mut op_shl_Lambda_199,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref_ref(
            os,
            &PrintList_T::<*const Type, *mut op_shl_Lambda_199>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform
            )
        ));
    }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_Block_ptr(
    os: *mut ostream,
    list: *const __Cr_vector_Block_ptr_27b0a,
    transform: *mut op_shl_Lambda_412,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_ListPrintAdaptor_vector_Block_ptr_Lambda_ref_ref(
            os,
            &PrintList_T::<*mut Block, *mut op_shl_Lambda_412>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform,
            ),
        );
    }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_pair_string_string(
    os: *mut ostream,
    list: *const vector_pair_string_string,
    transform: *mut WriteFunctionHead_Lambda,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_ListPrintAdaptor_fa98_ref(
            os,
            &PrintList_T::<pair_const_string_const_string, *mut WriteFunctionHead_Lambda>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform,
            ),
        );
    }
}

pub unsafe fn PrintCommaSeparatedList_Lambda_vector_string(
    os: *mut ostream,
    list: *const vector_string,
    transform: *mut RustGenerator_EmitBlockWithDeclarations_Lambda,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_ListPrintAdaptor_vector_string_Lambda_ref_ref(
            os,
            &PrintList_T::<basic_string<i8>, *mut RustGenerator_EmitBlockWithDeclarations_Lambda>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform,
            ),
        );
    }
}

pub unsafe fn PrintCommaSeparatedList_fn_ref_vector_const_Type_ptr(
    os: *mut ostream,
    list: *const vector_const_Type_ptr,
    transform: Option<unsafe fn(*mut basic_string<i8>, *const Type)>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_fn_ref_ref(
            os,
            &PrintList_T::<*const Type, Option<unsafe fn(*mut basic_string<i8>, *const Type)>>(
                list,
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                transform
            )
        ));
    }
}

pub unsafe fn PrintCommaSeparatedList_vector_const_Type_ptr(os: *mut ostream, list: *const vector_const_Type_ptr) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::ok!(op_shl_ListPrintAdaptor_vector_const_Type_ptr_Lambda_ref(
            os,
            &PrintList::<*const Type>(list, {
                <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            })
        ));
    }
}

pub unsafe fn PrintCommaSeparatedList_vector_string(os: *mut ostream, list: *const vector_string) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_shl_ListPrintAdaptor_vector_string_Lambda_ref(
            os,
            &PrintList::<basic_string<i8>>(list, {
                <basic_string<i8>>::ctor_0(t_1.p(), c", ".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BottomOffset {
    pub offset: usize,
}

impl BottomOffset {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).offset = (*this).offset.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_add(self, x: usize) -> Self { Self { offset: self.offset.wrapping_add(x) } }

    #[inline]
    pub unsafe fn op_sub(self, x: usize) -> Self { Self { offset: self.offset.wrapping_sub(x) } }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.offset < other.offset }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.offset == other.offset }
}

#[inline]
pub unsafe fn op_shl_BottomOffset(out: *mut ostream, from_bottom: BottomOffset) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"BottomOffset{".as_ptr()), from_bottom.offset),
        c"}".as_ptr(),
    )
}

/// An iterator-style range of stack slots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackRange {
    pub begin_: BottomOffset,
    pub end_: BottomOffset,
}

impl StackRange {
    #[inline]
    pub unsafe fn new(begin: BottomOffset, end: BottomOffset) -> Self { Self { begin_: begin, end_: end } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.begin_.op_eq(other.begin_) && self.end_.op_eq(other.end_) }

    #[inline]
    pub unsafe fn Extend(this: *mut Self, adjacent: Self) { (*this).end_ = adjacent.end_; }

    #[inline]
    pub unsafe fn Size(self) -> usize { self.end_.offset.wrapping_sub(self.begin_.offset) }

    #[inline]
    pub unsafe fn begin(self) -> BottomOffset { self.begin_ }

    #[inline]
    pub unsafe fn end(self) -> BottomOffset { self.end_ }
}

#[inline]
pub unsafe fn op_shl(out: *mut ostream, range: StackRange) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_BottomOffset(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_BottomOffset(op_shl_char_traits_i8_i8_ptr(out, c"StackRange{".as_ptr()), range.begin()),
                c", ".as_ptr(),
            ),
            range.end(),
        ),
        c"}".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack<T> {
    pub elements_: __Cr_vector_a38e9<T, allocator<T>>,
}

impl rt::Destroy for Stack<*const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<*const Type>) { Stack::<*const Type>::torque_dtor_5c787(this) }
}

impl<T: Copy> Stack<T> {
    #[inline]
    pub unsafe fn new_T(p1: *mut Self) -> Self {
        Self { elements_: __Cr_vector_a38e9::<T, allocator<T>>::__Cr_new_T_8c437(&raw mut (*p1).elements_) }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self)
    where
        __exception_guard_exceptions<vector___destroy_vector<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>>:
            rt::Destroy,
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_7b1d7(&raw mut (*this).elements_, &raw const (*p1).elements_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_op_assign_T_9e5ab(
            &raw mut (*this).elements_,
            &raw const (*p1).elements_,
        );
        this
    }

    #[inline]
    pub unsafe fn torque_dtor_5c787(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_29b11(&raw mut (*this).elements_);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { elements_: __Cr_vector_a38e9::<T, allocator<T>>::new() } }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __Cr_vector_a38e9::<T, allocator<T>>::size(&raw const (*this).elements_)
    }

    #[inline]
    pub unsafe fn Peek(this: *const Self, from_bottom: BottomOffset) -> *const T {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_at_usize_const_a20f9(
            &raw const (*this).elements_,
            from_bottom.offset,
        )
    }

    #[inline]
    pub unsafe fn Poke(this: *mut Self, from_bottom: BottomOffset, x: T) {
        *__Cr_vector_a38e9::<T, allocator<T>>::__Cr_at_usize_82b2d(&raw mut (*this).elements_, from_bottom.offset) = x;
    }

    #[inline]
    pub unsafe fn TopRange(this: *const Self, slot_count: usize) -> StackRange {
        StackRange::new(Self::AboveTop(this).op_sub(slot_count), Self::AboveTop(this))
    }

    #[inline]
    pub unsafe fn Top(this: *const Self) -> *const T { Self::Peek(this, Self::AboveTop(this).op_sub(1)) }

    #[inline]
    pub unsafe fn torque_Pop_13727(this: *mut Self) -> T {
        let result = *__Cr_vector_a38e9::<T, allocator<T>>::back(&raw mut (*this).elements_);
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_pop_back_a6347(&raw mut (*this).elements_);
        result
    }

    /// The invalid offset above the top element. This is useful for StackRange.
    #[inline]
    pub unsafe fn AboveTop(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::Size(this) } }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> *const T {
        __Cr_vector_a38e9::<T, allocator<T>>::data_const(&raw const (*this).elements_)
    }
}

impl Stack<*const Type> {
    #[inline]
    pub unsafe fn op_assign_Stack_const_Type_ptr_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_const_Type_ptr::__Cr_op_assign_T_b4737(&raw mut (*this).elements_, &raw mut (*p1).elements_);
        this
    }

    #[inline]
    pub unsafe fn Push_Type_ptr(this: *mut Self, x: *const Type) {
        vector_const_Type_ptr::__Cr_push_back_T_208ff(&raw mut (*this).elements_, x);
    }

    #[inline]
    pub unsafe fn PushMany_vector_const_Type_ptr_ref(this: *mut Self, v: *const vector_const_Type_ptr) -> StackRange {
        for x in rt::each(vector_const_Type_ptr::begin_const(v).__i_, vector_const_Type_ptr::end_const(v).__i_) {
            Self::Push_Type_ptr(this, *x);
        }
        Self::TopRange(this, vector_const_Type_ptr::size(v))
    }

    #[inline]
    pub unsafe fn torque_PopMany_usize_55a33(ret: *mut vector_const_Type_ptr, this: *mut Self, count: usize) {
        *ret = vector_const_Type_ptr::new();
        let _result = rt::guard(ret);
        vector_const_Type_ptr::__Cr_reserve_usize_8c2bb(ret, count);
        let mut it: __wrap_iter<*mut *const Type> =
            vector_const_Type_ptr::end(&raw mut (*this).elements_).__Cr_op_sub_isize_const_d33c5(count as isize);
        while !__Cr_op_eq_T_T_bc68b::<*const Type>(it, vector_const_Type_ptr::end(&raw mut (*this).elements_)) {
            vector_const_Type_ptr::__Cr_push_back_T_208ff(ret, *it.op_deref());
            __wrap_iter::<*mut *const Type>::__Cr_op_inc_0be8d(&raw mut it);
        }
        vector_const_Type_ptr::__Cr_resize_usize_72240(
            &raw mut (*this).elements_,
            vector_const_Type_ptr::size(&raw const (*this).elements_).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn torque_DeleteRange_StackRange_4b0cb(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_const_Type_ptr::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_const_Type_ptr::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_const_Type_ptr::__Cr_resize_usize_72240(
            &raw mut (*this).elements_,
            vector_const_Type_ptr::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }

    #[inline]
    pub unsafe fn op_eq_Stack_const_Type_ptr_ref(this: *const Self, other: *const Self) -> bool {
        op_eq_const_Type_ptr_2185(&raw const (*this).elements_, &raw const (*other).elements_)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Type { vector_const_Type_ptr::data(&raw mut (*this).elements_) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Type {
        Self::begin(this).add(vector_const_Type_ptr::size(&raw const (*this).elements_))
    }
}

impl rt::Destroy for Stack<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<basic_string<i8>>) { Stack::<basic_string<i8>>::torque_dtor_0ad5f(this) }
}

impl Stack<basic_string<i8>> {
    #[inline]
    pub unsafe fn ctor_Stack_string_ref(this: *mut Self, p1: *const Self) {
        vector_string::__Cr_ctor_vector_string_ref_d842b(&raw mut (*this).elements_, &raw const (*p1).elements_);
    }

    #[inline]
    pub unsafe fn op_assign_Stack_string_ref(this: *mut Self, p1: *mut Self) -> *mut Self {
        vector_string::__Cr_op_assign_vector_string_ref_837b1(&raw mut (*this).elements_, &raw mut (*p1).elements_);
        this
    }

    #[inline]
    pub unsafe fn torque_dtor_0ad5f(this: *mut Self) { vector_string::__Cr_dtor_81355(&raw mut (*this).elements_); }

    #[inline]
    pub unsafe fn Poke_string(this: *mut Self, from_bottom: BottomOffset, x: *mut basic_string<i8>) {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            vector_string::__Cr_at_usize_82b2d(&raw mut (*this).elements_, from_bottom.offset),
            x,
        );
    }

    #[inline]
    pub unsafe fn Push(this: *mut Self, x: *mut basic_string<i8>) {
        vector_string::__Cr_push_back_string_ref_dcb97(&raw mut (*this).elements_, x);
    }

    #[inline]
    pub unsafe fn PushMany(this: *mut Self, v: *const vector_string) -> StackRange {
        for x in rt::each(vector_string::begin_const(v).__i_, vector_string::end_const(v).__i_) {
            {
                rt::temp!(t_1, basic_string<i8>);
                Self::Push(this, {
                    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), x);
                    t_1.live()
                });
            }
        }
        Self::TopRange(this, vector_string::size(v))
    }

    #[inline]
    pub unsafe fn torque_Pop_20c30(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, vector_string::back(&raw mut (*this).elements_));
        let _result = rt::guard(ret);
        vector_string::__Cr_pop_back_d0901(&raw mut (*this).elements_);
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn torque_PopMany_usize_92dbf(ret: *mut vector_string, this: *mut Self, count: usize) {
        *ret = vector_string::new();
        let _result = rt::guard(ret);
        vector_string::__Cr_reserve_usize_8c2bb(ret, count);
        let mut it: __wrap_iter<*mut basic_string<i8>> =
            vector_string::end(&raw mut (*this).elements_).__Cr_op_sub_isize_const_d33c5(count as isize);
        while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(it, vector_string::end(&raw mut (*this).elements_)) {
            vector_string::__Cr_push_back_string_ref_dcb97(ret, it.op_deref());
            __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut it);
        }
        vector_string::__Cr_resize_usize_45194(
            &raw mut (*this).elements_,
            vector_string::size(&raw const (*this).elements_).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn torque_DeleteRange_StackRange_f5bff(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                vector_string::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())),
                vector_string::op_index(&raw mut (*this).elements_, i.offset),
            );
            BottomOffset::op_inc(&raw mut i);
        }
        vector_string::__Cr_resize_usize_45194(
            &raw mut (*this).elements_,
            vector_string::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> *const basic_string<i8> {
        Self::begin_const(this).add(vector_string::size(&raw const (*this).elements_))
    }
}

impl rt::Destroy for Stack<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<DefinitionLocation>) { Stack::<DefinitionLocation>::torque_dtor_5c787(this) }
}

impl Stack<DefinitionLocation> {
    #[inline]
    pub unsafe fn Push_DefinitionLocation(this: *mut Self, mut x: DefinitionLocation) {
        vector_DefinitionLocation::__Cr_push_back_T_55f55(&raw mut (*this).elements_, &raw mut x);
    }

    #[inline]
    pub unsafe fn torque_PopMany_usize_51b0c(ret: *mut vector_DefinitionLocation, this: *mut Self, count: usize) {
        *ret = vector_DefinitionLocation::new();
        let _result = rt::guard(ret);
        vector_DefinitionLocation::__Cr_reserve_usize_8c2bb(ret, count);
        let mut it: __wrap_iter<*mut DefinitionLocation> =
            vector_DefinitionLocation::end(&raw mut (*this).elements_).__Cr_op_sub_isize_const_d33c5(count as isize);
        while !__Cr_op_eq_T_T_bc68b::<DefinitionLocation>(
            it,
            vector_DefinitionLocation::end(&raw mut (*this).elements_),
        ) {
            vector_DefinitionLocation::__Cr_push_back_T_55f55(ret, it.op_deref());
            __wrap_iter::<*mut DefinitionLocation>::__Cr_op_inc_0be8d(&raw mut it);
        }
        vector_DefinitionLocation::__Cr_resize_usize_d43da(
            &raw mut (*this).elements_,
            vector_DefinitionLocation::size(&raw const (*this).elements_).wrapping_sub(count),
        );
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn torque_DeleteRange_StackRange_b650a(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_DefinitionLocation::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_DefinitionLocation::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_DefinitionLocation::__Cr_resize_usize_d43da(
            &raw mut (*this).elements_,
            vector_DefinitionLocation::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }
}

pub static kBaseNamespaceName: rt::Const<*const i8> = rt::Const::new(c"base".as_ptr());

pub static kTestNamespaceName: rt::Const<*const i8> = rt::Const::new(c"test".as_ptr());

/// Erase elements of a container that has a constant-time erase function, like
/// std::set or std::list. Calling this on std::vector would have quadratic
/// complexity.
pub unsafe fn EraseIf_7d0e(container: *mut set_const_Type_ptr_TypeLess, f: UnionType_Extend_Lambda) {
    let mut it: __tree_const_iterator_const_Type_ptr_01d5 =
        set_const_Type_ptr_TypeLess::__Cr_begin_23251::<__Cr___tree_node_c55ed<*const Type, *const Type>>(container);
    while __Cr_op_ne_T_T_76893::<*const Type, __Cr___tree_node_c55ed<*const Type, *const Type>>(
        it,
        set_const_Type_ptr_TypeLess::__Cr_end_f4c17::<__Cr___tree_node_c55ed<*const Type, *const Type>>(container),
    ) {
        if UnionType_Extend_Lambda::call(
            &raw const f,
            *__tree_const_iterator_const_Type_ptr_01d5::__Cr_op_deref_const_5e1ef(&raw const it),
        ) {
            it = set_const_Type_ptr_TypeLess::erase___tree_const_iterator_const_Type_ptr_01d5(container, it);
        } else {
            __tree_const_iterator_const_Type_ptr_01d5::op_inc(&raw mut it);
        }
    }
}

pub static NullStreambuf_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque13NullStreambufE", streambuf_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf {
    pub base: streambuf,
    pub buffer_: [i8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullStreambuf_vtable {
    pub destroy: unsafe extern "C" fn(*mut NullStreambuf),
    pub delete: unsafe extern "C" fn(*mut NullStreambuf),
    pub imbue: unsafe extern "C" fn(*mut NullStreambuf, *const locale),
    pub setbuf: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> *mut streambuf,
    pub seekoff: unsafe extern "C" fn(*mut NullStreambuf, i64, ios_base_seekdir, u32) -> streampos,
    pub seekpos: unsafe extern "C" fn(*mut NullStreambuf, streampos, u32) -> streampos,
    pub sync: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub showmanyc: unsafe extern "C" fn(*mut NullStreambuf) -> isize,
    pub xsgetn: unsafe extern "C" fn(*mut NullStreambuf, *mut i8, isize) -> isize,
    pub underflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub uflow: unsafe extern "C" fn(*mut NullStreambuf) -> i32,
    pub pbackfail: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
    pub xsputn: unsafe extern "C" fn(*mut NullStreambuf, *const i8, isize) -> isize,
    pub overflow: unsafe extern "C" fn(*mut NullStreambuf, i32) -> i32,
}

impl rt::Destroy for NullStreambuf {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullStreambuf) { NullStreambuf::dtor(this) }
}

unsafe extern "C" fn NullStreambuf_VTABLE_0(p0: *mut NullStreambuf) { NullStreambuf::dtor(p0) }
unsafe extern "C" fn NullStreambuf_VTABLE_1(p0: *mut NullStreambuf) {
    NullStreambuf::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullStreambuf_VTABLE_2(p0: *mut NullStreambuf, p1: *const locale) {
    streambuf::imbue(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn NullStreambuf_VTABLE_3(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> *mut streambuf {
    streambuf::setbuf(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_4(
    p0: *mut NullStreambuf,
    p1: i64,
    p2: ios_base_seekdir,
    p3: u32,
) -> streampos {
    streambuf::seekoff(p0 as *mut streambuf, p1, p2, p3)
}
unsafe extern "C" fn NullStreambuf_VTABLE_5(p0: *mut NullStreambuf, p1: streampos, p2: u32) -> streampos {
    streambuf::seekpos(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_6(p0: *mut NullStreambuf) -> i32 { streambuf::sync(p0 as *mut streambuf) }
unsafe extern "C" fn NullStreambuf_VTABLE_7(p0: *mut NullStreambuf) -> isize {
    streambuf::showmanyc(p0 as *mut streambuf)
}
unsafe extern "C" fn NullStreambuf_VTABLE_8(p0: *mut NullStreambuf, p1: *mut i8, p2: isize) -> isize {
    streambuf::xsgetn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_9(p0: *mut NullStreambuf) -> i32 {
    streambuf::underflow(p0 as *mut streambuf)
}
unsafe extern "C" fn NullStreambuf_VTABLE_10(p0: *mut NullStreambuf) -> i32 { streambuf::uflow(p0 as *mut streambuf) }
unsafe extern "C" fn NullStreambuf_VTABLE_11(p0: *mut NullStreambuf, p1: i32) -> i32 {
    streambuf::pbackfail(p0 as *mut streambuf, p1)
}
unsafe extern "C" fn NullStreambuf_VTABLE_12(p0: *mut NullStreambuf, p1: *const i8, p2: isize) -> isize {
    streambuf::xsputn(p0 as *mut streambuf, p1, p2)
}
unsafe extern "C" fn NullStreambuf_VTABLE_13(p0: *mut NullStreambuf, p1: i32) -> i32 { NullStreambuf::overflow(p0, p1) }
pub static NullStreambuf_VTABLE: rt::Const<(rt::VTable<NullStreambuf_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: NullStreambuf_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: NullStreambuf_vtable {
        destroy: NullStreambuf_VTABLE_0,
        delete: NullStreambuf_VTABLE_1,
        imbue: NullStreambuf_VTABLE_2,
        setbuf: NullStreambuf_VTABLE_3,
        seekoff: NullStreambuf_VTABLE_4,
        seekpos: NullStreambuf_VTABLE_5,
        sync: NullStreambuf_VTABLE_6,
        showmanyc: NullStreambuf_VTABLE_7,
        xsgetn: NullStreambuf_VTABLE_8,
        underflow: NullStreambuf_VTABLE_9,
        uflow: NullStreambuf_VTABLE_10,
        pbackfail: NullStreambuf_VTABLE_11,
        xsputn: NullStreambuf_VTABLE_12,
        overflow: NullStreambuf_VTABLE_13,
    },
},));

impl NullStreambuf {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        streambuf::ctor(this as *mut streambuf);
        (*this).base.vptr = &raw const NullStreambuf_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { streambuf::dtor(this as *mut streambuf); }

    #[inline]
    pub unsafe fn overflow(this: *mut Self, c: i32) -> i32 {
        streambuf::setp(
            this as *mut streambuf,
            &raw mut (*this).buffer_ as *mut i8,
            (&raw mut (*this).buffer_ as *mut i8).add(size_of::<[i8; 64]>()),
        );
        if c == char_traits_i8::__Cr_eof_28de6() { 0 } else { c }
    }
}

pub static NullOStream_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque11NullOStreamE", ostream_TYPE_INFO.p() as *const rt::TypeInfo),
);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStream_vtable {
    pub destroy: unsafe extern "C" fn(*mut NullOStream),
    pub delete: unsafe extern "C" fn(*mut NullOStream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullOStream {
    pub vptr: *const rt::Table,
    pub buffer_: NullStreambuf,
    pub base: ios,
}

impl rt::Destroy for NullOStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut NullOStream) { NullOStream::dtor(this) }
}

unsafe extern "C" fn NullOStream_VTT_0(p0: *mut ostream) { ostream::dtor(p0) }
unsafe extern "C" fn NullOStream_VTT_1(p0: *mut ostream) {
    ostream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullOStream_VTT_2(p0: *mut ios) { ostream::dtor((p0 as *mut u8).sub(136) as *mut ostream) }
unsafe extern "C" fn NullOStream_VTT_3(p0: *mut ios) {
    ostream::dtor((p0 as *mut u8).sub(136) as *mut ostream);
    rt::operator_delete((p0 as *mut u8).sub(136) as *mut rt::c_void);
}
static NullOStream_VTT_TABLES: rt::Const<(rt::VTableOf<ostream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [136],
            offset_to_top: 0,
            type_info: ostream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ostream_vtable { destroy: NullOStream_VTT_0, delete: NullOStream_VTT_1 },
        },
        rt::VTableOf {
            offsets: [-136],
            offset_to_top: -136,
            type_info: ostream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ios_vtable { destroy: NullOStream_VTT_2, delete: NullOStream_VTT_3 },
        },
    ));
pub static NullOStream_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const NullOStream_VTABLE.0.0.slots as *const rt::Table,
    &raw const NullOStream_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const NullOStream_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const NullOStream_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn NullOStream_VTABLE_0(p0: *mut NullOStream) { NullOStream::dtor(p0) }
unsafe extern "C" fn NullOStream_VTABLE_1(p0: *mut NullOStream) {
    NullOStream::dtor(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn NullOStream_VTABLE_2(p0: *mut ios) {
    NullOStream::dtor((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut NullOStream)
}
unsafe extern "C" fn NullOStream_VTABLE_3(p0: *mut ios) {
    NullOStream::dtor((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut NullOStream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(NullOStream, base)) as *mut rt::c_void);
}
pub static NullOStream_VTABLE: rt::Const<(rt::VTableOf<NullOStream_vtable, 1>, rt::VTableOf<ios_vtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(NullOStream, base) as isize],
            offset_to_top: 0,
            type_info: NullOStream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: NullOStream_vtable { destroy: NullOStream_VTABLE_0, delete: NullOStream_VTABLE_1 },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(NullOStream, base) as isize)],
            offset_to_top: -(offset_of!(NullOStream, base) as isize),
            type_info: NullOStream_TYPE_INFO.p() as *const rt::TypeInfo,
            slots: ios_vtable { destroy: NullOStream_VTABLE_2, delete: NullOStream_VTABLE_3 },
        },
    ));

impl NullOStream {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, NullOStream_VTT.p() as *const *const rt::Table);
        ios::dtor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::dtor(&raw mut (*this).buffer_);
        ostream::dtor_base(this as *mut ostream, vtt.add(1));
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ios::ctor((this as *mut u8).add(offset_of!(Self, base)) as *mut ios);

        Self::ctor_base(this, NullOStream_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        ostream::ctor_base_streambuf_ptr(this as *mut ostream, vtt.add(1), &raw mut (*this).buffer_ as *mut streambuf);

        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
        NullStreambuf::ctor(&raw mut (*this).buffer_);
    }
}

#[inline]
pub unsafe fn StringStartsWith(s: *const basic_string<i8>, prefix: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(s) < <basic_string<i8>>::__Cr_size_const_a6eef(prefix) {
        return false;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            {
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_1.p(),
                    s,
                    0,
                    <basic_string<i8>>::__Cr_size_const_a6eef(prefix),
                );
                t_1.live()
            },
            prefix,
        )
    }
}

#[inline]
pub unsafe fn StringEndsWith(s: *const basic_string<i8>, suffix: *const basic_string<i8>) -> bool {
    if <basic_string<i8>>::__Cr_size_const_a6eef(s) < <basic_string<i8>>::__Cr_size_const_a6eef(suffix) {
        return false;
    }
    {
        rt::temp!(t_1, basic_string<i8>);
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            {
                <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                    t_1.p(),
                    s,
                    <basic_string<i8>>::__Cr_size_const_a6eef(s)
                        .wrapping_sub(<basic_string<i8>>::__Cr_size_const_a6eef(suffix)),
                    usize::MAX,
                );
                t_1.live()
            },
            suffix,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfDefScope {
    pub os_: *mut ostream,
    pub d_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespaceScope {
    pub os_: *mut ostream,
    pub d_: vector_string,
}

impl rt::Destroy for NamespaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NamespaceScope) {
        let _hidden = rt::hide_thrown();
        NamespaceScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeGuardScope {
    pub os_: *mut ostream,
    pub d_: basic_string<i8>,
}

impl rt::Destroy for IncludeGuardScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut IncludeGuardScope) {
        let _hidden = rt::hide_thrown();
        IncludeGuardScope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncludeObjectMacrosScope {
    pub os_: *mut ostream,
}

/// A value of ResidueClass is a congruence class of integers modulo a power
/// of 2.
/// In contrast to common modulo arithmetic, we also allow addition and
/// multiplication of congruence classes with different modulus. In this case, we
/// do an abstract-interpretation style approximation to produce an as small as
/// possible congruence class. ResidueClass is used to represent partial
/// knowledge about offsets and sizes to validate alignment constraints.
/// ResidueClass(x,m) = {y \in Z | x == y mod 2^m} = {x+k2^m | k \in Z} where Z
/// is the set of all integers.
/// Notation: 2^x is 2 to the power of x.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResidueClass {
    /// The value is the representative of the congruence class. It's always
    /// smaller than 2^modulus_log_2_.
    pub value_: usize,
    /// Base 2 logarithm of the modulus.
    pub modulus_log_2_: usize,
}

impl ResidueClass {
    #[inline]
    pub unsafe fn new(value: usize, modulus_log_2: usize) -> Self {
        let mut this = Self { value_: value, modulus_log_2_: modulus_log_2.min(Self::kMaxModulusLog2) };
        if this.modulus_log_2_ < Self::kMaxModulusLog2 {
            this.value_ = rt::rem(this.value_, 1usize.wrapping_shl(this.modulus_log_2_ as u32));
        }
        this
    }

    /// 0 modulo 1, in other words, the class of all integers.
    #[inline]
    pub unsafe fn Unknown() -> Self { Self::new(0, 0) }

    /// If the modulus corresponds to the size of size_t, it represents a concrete
    /// value.
    #[inline]
    pub unsafe fn SingleValue(this: *const Self) -> __Cr_optional_15d95<usize> {
        if (*this).modulus_log_2_ == Self::kMaxModulusLog2 {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd((*this).value_);
        }
        __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
    }
}

#[inline]
pub unsafe fn op_add(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new((*a).value_.wrapping_add((*b).value_), (*a).modulus_log_2_.min((*b).modulus_log_2_))
}

/// Reasoning for the choice of the new modulus:
/// {x+k2^a | k \in Z} * {y+l2^b | l \in Z}
/// = {xy + xl2^b + yk2^a + kl2^(a+b)| k,l \in Z},
/// which is a subset of {xy + k2^c | k \in Z}
/// if 2^c is a common divisor of x2^b, y2^a and hence also of 2^(a+b) since
/// x<2^a and y<2^b.
/// So we use the gcd of x2^b and y2^a as the new modulus.
#[inline]
pub unsafe fn op_mul(a: *const ResidueClass, b: *const ResidueClass) -> ResidueClass {
    ResidueClass::new(
        (*a).value_.wrapping_mul((*b).value_),
        (*a).modulus_log_2_
            .wrapping_add(ResidueClass::AlignmentLog2(b))
            .min((*b).modulus_log_2_.wrapping_add(ResidueClass::AlignmentLog2(a))),
    )
}

impl ResidueClass {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = op_add(this, other);
        this
    }

    #[inline]
    pub unsafe fn op_mul_assign(this: *mut Self, other: *const Self) -> *mut Self {
        *this = op_mul(this, other);
        this
    }

    /// size_t values are modulo 2^kMaxModulusLog2, so we don't consider larger
    /// modulus.
    pub const kMaxModulusLog2: usize = 8 * size_of::<usize>();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Worklist_Block_ptr {
    pub queue_: queue_Block_ptr,
    pub contained_: unordered_set_Block_ptr,
}

impl rt::Destroy for Worklist_Block_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut Worklist_Block_ptr) { Worklist_Block_ptr::dtor(this) }
}

impl Worklist_Block_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { queue_: queue_Block_ptr::new(), contained_: unordered_set_Block_ptr::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_set_Block_ptr::__Cr_dtor_0f29f(&raw mut (*this).contained_);
        queue_Block_ptr::__Cr_dtor_177b2(&raw mut (*this).queue_);
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        queue_Block_ptr::__Cr_empty_const_db18b(&raw const (*this).queue_)
    }

    #[inline]
    pub unsafe fn Enqueue(this: *mut Self, value: *mut Block) -> bool {
        if __Cr_op_ne_T_T_abc4b::<*mut Block, *mut Block>(
            unordered_set_Block_ptr::find_Block_ptr_ref(&raw mut (*this).contained_, &raw const value),
            unordered_set_Block_ptr::__Cr_end_58833(&raw mut (*this).contained_),
        ) {
            return false;
        }
        queue_Block_ptr::push_Block_ptr_ref(&raw mut (*this).queue_, &raw const value);
        unordered_set_Block_ptr::insert_Block_ptr_ref(&raw mut (*this).contained_, &raw const value);
        true
    }

    #[inline]
    pub unsafe fn Dequeue(this: *mut Self) -> *mut Block {
        let value = *queue_Block_ptr::__Cr_front_b235f::<64>(&raw mut (*this).queue_);
        queue_Block_ptr::__Cr_pop_6e97c(&raw mut (*this).queue_);
        unordered_set_Block_ptr::erase_Block_ptr_ref(&raw mut (*this).contained_, &raw const value);
        value
    }
}

pub unsafe fn TransformVector_03a4(
    ret: *mut vector_optional_const_Type_ptr,
    v: *const vector_const_Type_ptr,
    f: TransformVector_204f_Lambda,
) {
    *ret = vector_optional_const_Type_ptr::new();
    let _result = rt::guard(ret);
    transform_3741(
        vector_const_Type_ptr::begin_const(v),
        vector_const_Type_ptr::end_const(v),
        back_inserter::<vector_optional_const_Type_ptr>(ret),
        f,
    );
    core::mem::forget(_result);
}

pub unsafe fn TransformVector_204f(ret: *mut vector_optional_const_Type_ptr, v: *const vector_const_Type_ptr) {
    TransformVector_03a4(ret, v, TransformVector_204f_Lambda { _empty: 0 });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformVector_204f_Lambda {
    pub _empty: u8,
}

impl TransformVector_204f_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, x: *const Type) -> __Cr_optional_15d95<*const Type> {
        __Cr_optional_15d95::<*const Type>::__Cr_new_T_389_124fd(x)
    }
}
