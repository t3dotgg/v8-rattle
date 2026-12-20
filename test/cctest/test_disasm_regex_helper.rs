// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-disasm-regex-helper.cc, test/cctest/test-disasm-regex-helper.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::cout;
use crate::include::v8_function::Function;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_primitive::String_;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__iterator::access::__Cr_end_T_50_592b3;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__ostream::basic_ostream::endl_i8_char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_b076};
use crate::lib::__utility::pair::pair_const_string_SymbolInfo;
use crate::lib::__vector::vector::{vector_SymbolVectorElem, vector_string};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::istream::{getline_i8_char_traits_i8_allocator_i8, istream};
use crate::lib::map::{__Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __map_const_iterator, map_string_SymbolInfo};
use crate::lib::regex::{ECMAScript, match_default, match_results, regex, regex_search_const_i8_ptr_6653, sub_match};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::opaque::__value_type_string_SymbolInfo;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_d4273,
};
use crate::src::codegen::code_reference::CodeReference;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::handles::handles::Handle;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_cef79;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::cctest::cctest::{CcTest, v8_str};
use crate::test_::cctest::copies::lib::__algorithm::find_if::find_if_d616;
use crate::test_::cctest::copies::lib::__iterator::access::end_map_string_SymbolInfo;
use crate::test_::cctest::copies::lib::regex::regex_search_char_traits_i8_a955;

pub unsafe fn DisassembleFunction(ret: *mut basic_string<i8>, function: *const i8) {
    let context = Isolate::GetCurrentContext(CcTest::isolate());
    let f = internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSFunction>(
        Utils::OpenDirectHandle_Function_ptr(
            Local::<Function>::op_deref(&Local::<Function>::v8_Cast_T_416_d5435::<Value>(
                MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&CcTest::global()),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(function)),
                )),
            )),
            false,
        ),
        SourceLocation::CurrentIfDebug(),
    );
    let isolate = CcTest::i_isolate();
    let code = Handle::<Code>::internal_new_T_Isolate_ptr_8d6f3(
        JSFunction::code(
            f.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            IsolateForSandbox::new_Isolate(isolate),
        ),
        isolate,
    );
    let begin = Code::instruction_start(code.internal_op_arrow_const_e867b().op_arrow());
    let end = Code::instruction_end(code.internal_op_arrow_const_e867b().op_arrow());
    rt::local!(os, ostringstream);
    ostringstream::ctor(os);
    let _os = rt::guard(os);
    Disassembler::Decode(
        isolate,
        os as *mut ostream,
        begin as *mut u8,
        end as *mut u8,
        CodeReference::new_Handle_Code(code),
        kNullAddress,
        0,
    );
    ostringstream::str__const(ret, os);
}

pub unsafe fn CheckDisassemblyRegexPatterns(function_name: *const i8, patterns_array: *const vector_string) -> bool {
    rt::local!(reader, istringstream);
    {
        rt::temp!(t_1, basic_string<i8>);
        DisassembleFunction(t_1.p(), function_name);
        istringstream::__Cr_ctor_string_ref_u32_f03a5(reader, t_1.live(), ios_base::in_);
    }
    let _reader = rt::guard(reader);
    let size = vector_string::size(patterns_array);
    let _match_ = rt::scoped(match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e());
    rt::local!(line, basic_string<i8>);
    <basic_string<i8>>::ctor(line);
    let _line = rt::guard(line);
    rt::local!(parser, RegexParser);
    RegexParser::ctor(parser);
    let _parser = rt::guard(parser);
    let first_pattern = vector_string::op_index_const(patterns_array, 0);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(
        getline_i8_char_traits_i8_allocator_i8(reader as *mut istream, line),
        -3,
    )) {
        let mut status = RegexParser::ProcessPattern(parser, line, first_pattern);
        if status == regex_parser_status::kSuccess {
            rt::check!(
                !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                    getline_i8_char_traits_i8_allocator_i8(reader as *mut istream, line),
                    -3
                )),
                V8_Fatal,
                c"std::getline(reader, line)"
            );
            for i in 1..size {
                let pattern = vector_string::op_index_const(patterns_array, i);
                status = RegexParser::ProcessPattern(parser, line, pattern);
                if status != regex_parser_status::kSuccess {
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(cout.p(), c"Pattern \"".as_ptr()),
                                pattern,
                            ),
                            c"\" not found".as_ptr(),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(cout.p(), c"Line: \"".as_ptr()),
                                line,
                            ),
                            c"\":".as_ptr(),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                    RegexParser::PrintSymbols(parser, cout.p());
                    return false;
                }
                rt::check!(
                    !ios::op_lnot(rt::virtual_base_const::<istream, ios>(
                        getline_i8_char_traits_i8_allocator_i8(reader as *mut istream, line),
                        -3
                    )),
                    V8_Fatal,
                    c"std::getline(reader, line)"
                );
            }
            return true;
        }
    }
    false
}

pub unsafe fn RegexCheck(
    inputs: *const vector_string,
    patterns: *const vector_string,
    expected_status: RegexParser_Status,
    func: *mut __Cr_function_703b7<*const __policy_storage, *const RegexParser>,
) {
    let size = vector_string::size(patterns);
    let _cmp = CmpEQImpl_usize_usize(size, vector_string::size(inputs));
    rt::check!(_cmp, V8_Fatal, c"size == inputs.size()");
    rt::local!(parser, RegexParser);
    RegexParser::ctor(parser);
    let _parser = rt::guard(parser);
    let mut status: RegexParser_Status = 0;
    let mut i: usize = 0;
    while i < size.wrapping_sub(1) {
        let line = vector_string::op_index_const(inputs, i);
        let pattern = vector_string::op_index_const(patterns, i);
        status = RegexParser::ProcessPattern(parser, line, pattern);
        let _cmp = base_CmpEQImpl_T_T_424_d4273(status, regex_parser_status::kSuccess);
        rt::check!(_cmp, V8_Fatal, c"status == RegexParser::Status::kSuccess");
        i = i.wrapping_add(1);
    }
    let line = vector_string::op_index_const(inputs, i);
    let pattern = vector_string::op_index_const(patterns, i);
    status = RegexParser::ProcessPattern(parser, line, pattern);
    if status != expected_status {
        RegexParser::PrintSymbols(parser, cout.p());
    }
    let _cmp = base_CmpEQImpl_T_T_424_d4273(status, expected_status);
    rt::check!(_cmp, V8_Fatal, c"status == expected_status");
    __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_call_T_const_fdabb(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_72 {
    pub _empty: u8,
}

/// Check a line against a pattern.
pub unsafe fn RegexCheckOne(
    line: *const basic_string<i8>,
    pattern: *const basic_string<i8>,
    expected_status: RegexParser_Status,
    func: *mut __Cr_function_703b7<*const __policy_storage, *const RegexParser>,
) {
    rt::local!(parser, RegexParser);
    RegexParser::ctor(parser);
    let _parser = rt::guard(parser);
    let status = RegexParser::ProcessPattern(parser, line, pattern);
    let _cmp = base_CmpEQImpl_T_T_424_d4273(status, expected_status);
    rt::check!(_cmp, V8_Fatal, c"status == expected_status");
    __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_call_T_const_fdabb(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_99 {
    pub _empty: u8,
}

pub unsafe fn TestSymbolValue(
    sym_name: *const basic_string<i8>,
    value: *const basic_string<i8>,
    p: *const RegexParser,
) {
    rt::check!(RegexParser::IsSymbolDefined(p, sym_name), V8_Fatal, c"p.IsSymbolDefined(sym_name)");
    let _cmp: bool = {
        rt::temp!(t_1, basic_string<i8>);
        RegexParser::GetSymbolMatchedValue(t_1.p(), p, sym_name);
        base_CmpEQImpl_T_T_424_52daf(<basic_string<i8>>::compare_string_ref(t_1.live(), value), 0)
    };
    rt::check!(_cmp, V8_Fatal, c"p.GetSymbolMatchedValue(sym_name).compare(value) == 0");
}

/// clang-format off
pub unsafe fn TestRegexParserSingleLines() {
    //
    // Simple one-liners for found/not found.
    //
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_1.p(), c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_1.live(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_3.p(), Lambda_99 { _empty: 0 });
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_4.p(), c" a b a bc a".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_4.live(),
            {
                <basic_string<i8>>::ctor_0(t_5.p(), c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                t_5.live()
            },
            regex_parser_status::kNotMatched,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_6.p(), Lambda_99 { _empty: 0 });
                t_6.live()
            },
        );
    }
    {
        rt::temp!(t_7, basic_string<i8>);
        rt::temp!(t_8, basic_string<i8>);
        rt::temp!(t_9, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_7.p(), c"aaabbaaa".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_7.live(),
            {
                <basic_string<i8>>::ctor_0(t_8.p(), c"ab.*?a".as_ptr(), rt::zeroed!(allocator<i8>));
                t_8.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_9.p(), Lambda_99 { _empty: 0 });
                t_9.live()
            },
        );
    }
    {
        rt::temp!(t_10, basic_string<i8>);
        rt::temp!(t_11, basic_string<i8>);
        rt::temp!(t_12, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_10.p(), c"aaabbaa".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_10.live(),
            {
                <basic_string<i8>>::ctor_0(t_11.p(), c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
                t_11.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_12.p(), Lambda_99 { _empty: 0 });
                t_12.live()
            },
        );
    }
    {
        rt::temp!(t_13, basic_string<i8>);
        rt::temp!(t_14, basic_string<i8>);
        rt::temp!(t_15, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_13.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_13.live(),
            {
                <basic_string<i8>>::ctor_0(t_14.p(), c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
                t_14.live()
            },
            regex_parser_status::kNotMatched,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_15.p(), Lambda_99 { _empty: 0 });
                t_15.live()
            },
        );
    }
    {
        rt::temp!(t_16, basic_string<i8>);
        rt::temp!(t_17, basic_string<i8>);
        rt::temp!(t_18, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_16.p(), c"(aaa)".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_16.live(),
            {
                <basic_string<i8>>::ctor_0(t_17.p(), c"\\(a+\\)".as_ptr(), rt::zeroed!(allocator<i8>));
                t_17.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_18.p(), Lambda_99 { _empty: 0 });
                t_18.live()
            },
        );
    }
    {
        rt::temp!(t_19, basic_string<i8>);
        rt::temp!(t_20, basic_string<i8>);
        rt::temp!(t_21, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_19.p(), c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_19.live(),
            {
                <basic_string<i8>>::ctor_0(t_20.p(), c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_20.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_cc568(t_21.p(), TestRegexParserSingleLines_Lambda_146 { _empty: 0 });
                t_21.live()
            },
        );
    }
    {
        rt::temp!(t_22, basic_string<i8>);
        rt::temp!(t_23, basic_string<i8>);
        rt::temp!(t_24, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_22.p(), c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_22.live(),
            {
                <basic_string<i8>>::ctor_0(t_23.p(), c"r<<Def:[a-z]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_23.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_74410(t_24.p(), TestRegexParserSingleLines_Lambda_153 { _empty: 0 });
                t_24.live()
            },
        );
    }
    // Backreference/submatch groups are forbidden.
    {
        rt::temp!(t_25, basic_string<i8>);
        rt::temp!(t_26, basic_string<i8>);
        rt::temp!(t_27, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_25.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_25.live(),
            {
                <basic_string<i8>>::ctor_0(t_26.p(), c"((aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
                t_26.live()
            },
            regex_parser_status::kWrongPattern,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_27.p(), Lambda_99 { _empty: 0 });
                t_27.live()
            },
        );
    }
    // Using passive groups.
    {
        rt::temp!(t_28, basic_string<i8>);
        rt::temp!(t_29, basic_string<i8>);
        rt::temp!(t_30, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_28.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_28.live(),
            {
                <basic_string<i8>>::ctor_0(t_29.p(), c"(?:(?:aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
                t_29.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_40097(t_30.p(), Lambda_99 { _empty: 0 });
                t_30.live()
            },
        );
    }
    //
    // Symbol definitions.
    //
    {
        rt::temp!(t_31, basic_string<i8>);
        rt::temp!(t_32, basic_string<i8>);
        rt::temp!(t_33, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_31.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_31.live(),
            {
                <basic_string<i8>>::ctor_0(t_32.p(), c"r<<Def:19>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_32.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_2abee(t_33.p(), TestRegexParserSingleLines_Lambda_173 { _empty: 0 });
                t_33.live()
            },
        );
    }
    {
        rt::temp!(t_34, basic_string<i8>);
        rt::temp!(t_35, basic_string<i8>);
        rt::temp!(t_36, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_34.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_34.live(),
            {
                <basic_string<i8>>::ctor_0(t_35.p(), c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_35.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_aa656(t_36.p(), TestRegexParserSingleLines_Lambda_180 { _empty: 0 });
                t_36.live()
            },
        );
    }
    {
        rt::temp!(t_37, basic_string<i8>);
        rt::temp!(t_38, basic_string<i8>);
        rt::temp!(t_39, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_37.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_37.live(),
            {
                <basic_string<i8>>::ctor_0(
                    t_38.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_38.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_2784f(t_39.p(), TestRegexParserSingleLines_Lambda_187 { _empty: 0 });
                t_39.live()
            },
        );
    }
    {
        rt::temp!(t_40, basic_string<i8>);
        rt::temp!(t_41, basic_string<i8>);
        rt::temp!(t_42, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_40.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_40.live(),
            {
                <basic_string<i8>>::ctor_0(t_41.p(), c"r<<Def0:[0-9]+>>.*?r[0-9]".as_ptr(), rt::zeroed!(allocator<i8>));
                t_41.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_c2f67(t_42.p(), TestRegexParserSingleLines_Lambda_195 { _empty: 0 });
                t_42.live()
            },
        );
    }
    // Checks that definitions are not committed unless the pattern is matched.
    {
        rt::temp!(t_43, basic_string<i8>);
        rt::temp!(t_44, basic_string<i8>);
        rt::temp!(t_45, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_43.p(), c"r19".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_43.live(),
            {
                <basic_string<i8>>::ctor_0(
                    t_44.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_44.live()
            },
            regex_parser_status::kNotMatched,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_906bb(t_45.p(), TestRegexParserSingleLines_Lambda_203 { _empty: 0 });
                t_45.live()
            },
        );
    }
    {
        rt::temp!(t_46, basic_string<i8>);
        rt::temp!(t_47, basic_string<i8>);
        rt::temp!(t_48, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_46.p(), c"r19 r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_46.live(),
            {
                <basic_string<i8>>::ctor_0(
                    t_47.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def0:[0-9]+>> r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_47.live()
            },
            regex_parser_status::kRedefinition,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_e6f6f(t_48.p(), TestRegexParserSingleLines_Lambda_211 { _empty: 0 });
                t_48.live()
            },
        );
    }
    {
        rt::temp!(t_49, basic_string<i8>);
        rt::temp!(t_50, basic_string<i8>);
        rt::temp!(t_51, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_49.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_49.live(),
            {
                <basic_string<i8>>::ctor_0(t_50.p(), c"r<<Def0:[0-9]+>> (r1)".as_ptr(), rt::zeroed!(allocator<i8>));
                t_50.live()
            },
            regex_parser_status::kWrongPattern,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_301d2(t_51.p(), TestRegexParserSingleLines_Lambda_219 { _empty: 0 });
                t_51.live()
            },
        );
    }
    //
    // Undefined symbol references.
    //
    {
        rt::temp!(t_52, basic_string<i8>);
        rt::temp!(t_53, basic_string<i8>);
        rt::temp!(t_54, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_52.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_52.live(),
            {
                <basic_string<i8>>::ctor_0(t_53.p(), c"r[0-9].*?r<<Undef>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_53.live()
            },
            regex_parser_status::kDefNotFound,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_3b201(t_54.p(), TestRegexParserSingleLines_Lambda_229 { _empty: 0 });
                t_54.live()
            },
        );
    }
    {
        rt::temp!(t_55, basic_string<i8>);
        rt::temp!(t_56, basic_string<i8>);
        rt::temp!(t_57, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_55.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_55.live(),
            {
                <basic_string<i8>>::ctor_0(
                    t_56.p(),
                    c"r<<Def0:[0-9]+>>.*?<<Undef>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_56.live()
            },
            regex_parser_status::kDefNotFound,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_a8471(t_57.p(), TestRegexParserSingleLines_Lambda_236 { _empty: 0 });
                t_57.live()
            },
        );
    }
    {
        rt::temp!(t_58, basic_string<i8>);
        rt::temp!(t_59, basic_string<i8>);
        rt::temp!(t_60, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::ctor_0(t_58.p(), c"r19 r19".as_ptr(), rt::zeroed!(allocator<i8>));
        RegexCheckOne(
            t_58.live(),
            {
                <basic_string<i8>>::ctor_0(
                    t_59.p(),
                    c"r<<Def0:[0-9]+>>.*?<<Def0>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_59.live()
            },
            regex_parser_status::kDefNotFound,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_16367(t_60.p(), TestRegexParserSingleLines_Lambda_244 { _empty: 0 });
                t_60.live()
            },
        );
    }
}

pub static register_test_RegexParserSingleLines: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegexParserSingleLines() {
    CcTest::ctor(
        register_test_RegexParserSingleLines.p(),
        Some(TestRegexParserSingleLines),
        c"../../test/cctest/test-disasm-regex-helper.cc".as_ptr(),
        c"RegexParserSingleLines".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegexParserSingleLines.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_146 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_146 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_153 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_153 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"ty".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_173 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_173 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_180 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_180 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_187 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_187 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_3.live(),
                {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_195 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_195 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_203 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_203 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        rt::check!(
            !{
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_2.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def1\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_211 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_211 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        rt::check!(
            !{
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_2.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def1\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_219 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_219 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_229 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_229 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Undef".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Undef\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_236 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_236 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Undef".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Undef\")"
        );
        rt::check!(
            !{
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_2.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLines_Lambda_244 {
    pub _empty: u8,
}

impl TestRegexParserSingleLines_Lambda_244 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                RegexParser::IsSymbolDefined(p, t_1.live())
            },
            V8_Fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

pub unsafe fn TestRegexParserMultiLines() {
    {
        rt::temp!(t_2, [basic_string<i8>; 2]);
        rt::temp!(t_1, vector_string);
        rt::temp!(t_5, [basic_string<i8>; 2]);
        rt::temp!(t_4, vector_string);
        rt::temp!(t_7, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_1.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_3 = t_2.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_3, c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_3.add(1), c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RegexCheck(
            t_1.live(),
            {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_6 = t_5.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(a_6, c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::ctor_0(a_6.add(1), c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_5.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                t_4.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_a36d1(t_7.p(), Lambda_72 { _empty: 0 });
                t_7.live()
            },
        );
    }
    {
        rt::temp!(t_9, [basic_string<i8>; 2]);
        rt::temp!(t_8, vector_string);
        rt::temp!(t_12, [basic_string<i8>; 2]);
        rt::temp!(t_11, vector_string);
        rt::temp!(t_14, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_8.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_10 = t_9.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_10, c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_10.add(1), c"r17 = r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_9.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RegexCheck(
            t_8.live(),
            {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_11.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_13 = t_12.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_13,
                                c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_13.add(1),
                                c"[0-9]+ = <<Def>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_12.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                t_11.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_c5b8b(t_14.p(), TestRegexParserMultiLines_Lambda_261 { _empty: 0 });
                t_14.live()
            },
        );
    }
    {
        rt::temp!(t_16, [basic_string<i8>; 3]);
        rt::temp!(t_15, vector_string);
        rt::temp!(t_19, [basic_string<i8>; 3]);
        rt::temp!(t_18, vector_string);
        rt::temp!(t_21, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_15.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_17 = t_16.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_17, c"r16 = r15 + r13".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_17.add(1), c"r17 = r16 + r14".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_17.add(2), c"r19 = r14".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_16.live()
                } as *const basic_string<i8>,
                __size_: 3,
            },
        );
        RegexCheck(
            t_15.live(),
            {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_18.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_20 = t_19.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_20,
                                c"<<Def0:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_20.add(1),
                                c"<<Def1:r[0-9]+>> = <<Def0>> \\+ <<Def2:r[0-9]+>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_20.add(2),
                                c"<<Def3:r[0-9]+>> = <<Def2>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_19.live()
                        } as *const basic_string<i8>,
                        __size_: 3,
                    },
                );
                t_18.live()
            },
            regex_parser_status::kSuccess,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_cf093(t_21.p(), TestRegexParserMultiLines_Lambda_272 { _empty: 0 });
                t_21.live()
            },
        );
    }
    // Constraint is not met for Def (r19 != r16).
    {
        rt::temp!(t_23, [basic_string<i8>; 2]);
        rt::temp!(t_22, vector_string);
        rt::temp!(t_26, [basic_string<i8>; 2]);
        rt::temp!(t_25, vector_string);
        rt::temp!(t_28, __Cr_function_703b7<*const __policy_storage, *const RegexParser>);
        vector_string::__Cr_ctor_initializer_list_string_a6bf0(
            t_22.p(),
            initializer_list::<basic_string<i8>> {
                __begin_: {
                    let a_24 = t_23.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::ctor_0(a_24, c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::ctor_0(a_24.add(1), c"r17 = r19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_23.live()
                } as *const basic_string<i8>,
                __size_: 2,
            },
        );
        RegexCheck(
            t_22.live(),
            {
                vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                    t_25.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin_: {
                            let a_27 = t_26.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::ctor_0(
                                a_27,
                                c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::ctor_0(
                                a_27.add(1),
                                c"[0-9]+ = <<Def>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_26.live()
                        } as *const basic_string<i8>,
                        __size_: 2,
                    },
                );
                t_25.live()
            },
            regex_parser_status::kNotMatched,
            {
                __Cr_function_703b7::<*const __policy_storage, *const RegexParser>::__Cr_ctor_Lambda_void_Lambda_647_4ea5a(t_28.p(), TestRegexParserMultiLines_Lambda_285 { _empty: 0 });
                t_28.live()
            },
        );
    }
}

pub static register_test_RegexParserMultiLines: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_RegexParserMultiLines() {
    CcTest::ctor(
        register_test_RegexParserMultiLines.p(),
        Some(TestRegexParserMultiLines),
        c"../../test/cctest/test-disasm-regex-helper.cc".as_ptr(),
        c"RegexParserMultiLines".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_RegexParserMultiLines.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLines_Lambda_261 {
    pub _empty: u8,
}

impl TestRegexParserMultiLines_Lambda_261 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLines_Lambda_272 {
    pub _empty: u8,
}

impl TestRegexParserMultiLines_Lambda_272 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_3.live(),
                {
                    <basic_string<i8>>::ctor_0(t_4.p(), c"r17".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                p,
            );
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_5.p(), c"Def2".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_5.live(),
                {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"r14".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
                p,
            );
        }
        {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_7.p(), c"Def3".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_7.live(),
                {
                    <basic_string<i8>>::ctor_0(t_8.p(), c"r19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_8.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLines_Lambda_285 {
    pub _empty: u8,
}

impl TestRegexParserMultiLines_Lambda_285 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            TestSymbolValue(
                t_1.live(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

/// This class provides methods for regular expression matching with an extra
/// feature of user defined named capture groups which are alive across
/// regex search calls.
///
/// The main use case for the class is to test multiple-line assembly
/// output with an ability to express dataflow or dependencies by allowing single
/// definition / multiple use symbols. When processing output lines and trying to
/// match them against the set of patterns a user can define a named group - a
/// symbol - and a regex for matching it. If the regex with the definitions is
/// matched then whenever this symbol appears again (no redefinitions though) in
/// the following patterns the parser will replace the symbol reference in the
/// pattern by an actual literal value matched during processing symbol
/// definition. This effectively checks that all of the output lines have
/// the same literal for the described symbol. To track the symbols this class
/// implements a simple single-definition symbol table.
///
/// Example: Lets consider a case when we want to test that the assembly
/// output consists of two instructions - a load and a store; we also want
/// to check that the loaded value is used as store value for the store,
/// like here:
///
///    ldr x3, [x4]
///    str x3, [x5]
///
/// Using special syntax for symbol definitions and uses one could write the
/// following regex making sure that the load register is used by the store:
///
///    'ldr <<NamedReg:x[0-9]+>>, [x[0-9]+]'
///    'str <<NamedReg>>, [x[0-9]+]'
///
/// See 'ProcessPattern' for more details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexParser {
    pub symbol_ref_regex_: regex,
    pub map_: map_string_SymbolInfo,
}

impl rt::Destroy for RegexParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser) { RegexParser::dtor(this) }
}

impl RegexParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_SymbolInfo::__Cr_dtor_676ba(&raw mut (*this).map_);
        regex::dtor(&raw mut (*this).symbol_ref_regex_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        regex::ctor_i8_ptr(
            &raw mut (*this).symbol_ref_regex_,
            c"<<([a-zA-Z_][a-zA-Z0-9_]*)(?::(.*?))?>>".as_ptr(),
            ECMAScript,
        );
        map_string_SymbolInfo::ctor(&raw mut (*this).map_);
    }
}

/// Status codes used for return values and error diagnostics.
pub type RegexParser_Status = i32;
pub mod regex_parser_status {
    pub const kSuccess: i32 = 0;
    pub const kNotMatched: i32 = 1;
    pub const kWrongPattern: i32 = 2;
    pub const kDefNotFound: i32 = 3;
    pub const kRedefinition: i32 = 4;
}

/// This class holds info on a symbol definition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexParser_SymbolInfo {
    pub matched_value_: basic_string<i8>,
}

impl rt::Destroy for RegexParser_SymbolInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser_SymbolInfo) { RegexParser_SymbolInfo::dtor(this) }
}

impl RegexParser_SymbolInfo {
    #[inline]
    pub unsafe fn ctor_SymbolInfo_ref(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).matched_value_, &raw mut (*p1).matched_value_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).matched_value_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, matched_value: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).matched_value_, matched_value);
    }

    /// Returns an actual matched value for the symbol.
    #[inline]
    pub unsafe fn matched_value(this: *const Self) -> *const basic_string<i8> { &raw const (*this).matched_value_ }
}

/// This class holds temporary info on a symbol while processing an input line.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexParser_SymbolVectorElem {
    pub is_def_: bool,
    pub symbol_name_: basic_string<i8>,
}

impl rt::Destroy for RegexParser_SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser_SymbolVectorElem) { RegexParser_SymbolVectorElem::dtor(this) }
}

impl RegexParser_SymbolVectorElem {
    #[inline]
    pub unsafe fn internal_ctor_SymbolVectorElem_ref_06ba6(this: *mut Self, p1: *const Self) {
        (*this).is_def_ = (*p1).is_def_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).symbol_name_, &raw const (*p1).symbol_name_);
    }

    #[inline]
    pub unsafe fn internal_ctor_SymbolVectorElem_ref_d6041(this: *mut Self, p1: *mut Self) {
        (*this).is_def_ = (*p1).is_def_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).symbol_name_, &raw mut (*p1).symbol_name_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).symbol_name_); }

    #[inline]
    pub unsafe fn ctor_bool(this: *mut Self, is_def: bool, symbol_name: *const basic_string<i8>) {
        (*this).is_def_ = is_def;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).symbol_name_, symbol_name);
    }

    #[inline]
    pub unsafe fn is_def(this: *const Self) -> bool { (*this).is_def_ }

    #[inline]
    pub unsafe fn symbol_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).symbol_name_ }
}

impl RegexParser {
    /// Tries to match (actually search, similar to std::regex_serach) the line
    /// against the pattern (possibly containing symbols references) and if
    /// matched commits symbols definitions from the pattern to the symbol table.
    ///
    /// Returns: status of the matching attempt.
    ///
    /// Important: the format of pattern regexs is based on std::ECMAScript syntax
    /// (http://www.cplusplus.com/reference/regex/ECMAScript/) with a few extra
    /// restrictions:
    ///   * no backreference (or submatch) groups
    ///     - when a group (e.g. "(a|b)+") is needed use a passive group
    ///       (e.g. "(?:a|b)+").
    ///   * special syntax for symbol definitions: <<Name:regex>>
    ///     - 'Name' must be c-ctyle variable name ([a-zA-Z_][a-zA-Z0-9_]*).
    ///     - 'regex' - is a regex for the actual literal expected in the symbol
    ///       definition line. It must not contain any symbol references.
    ///   * special syntax for symbol uses <<Name>>
    ///
    /// Semantical restrictions on symbols references:
    ///   * symbols mustn't be referenced before they are defined.
    ///     - a pattern R1 which uses symbol 'A' mustn't be processed if a pattern
    ///       R2 with the symbol 'A' definition hasn't been yet matched (R1!=R2).
    ///     - A pattern mustn't define a symbol and use it inside the same regex.
    ///   * symbols mustn't be redefined.
    ///     - if a line has been matched against a pattern R1 with symbol 'A'
    ///       then other patterns mustn't define symbol 'A'.
    ///   * symbols defininitions are only committed and registered if the whole
    ///     pattern is successfully matched.
    ///
    /// Notes:
    ///   * A pattern may contain uses of the same or different symbols and
    ///     definitions of different symbols however if a symbol is defined in the
    ///     pattern it can't be used in the same pattern.
    ///
    /// Pattern example: "<<A:[0-9]+>> <<B>>, <<B> <<C:[a-z]+>>" (assuming 'B' is
    /// defined and matched).
    #[inline]
    pub unsafe fn ProcessPattern(
        this: *mut Self,
        line: *const basic_string<i8>,
        pattern: *const basic_string<i8>,
    ) -> RegexParser_Status {
        // Processed pattern which is going to be used for std::regex_search; symbol
        // references are replaced accordingly to the reference type - def or use.
        rt::local!(final_pattern, basic_string<i8>);
        <basic_string<i8>>::ctor(final_pattern);
        let _final_pattern = rt::guard(final_pattern);
        // A vector of records for symbols references in the pattern. The format is
        // {is_definition, symbol_name}.
        let mut symbols_refs = vector_SymbolVectorElem::new();
        let _symbols_refs = rt::guard(&raw mut symbols_refs);
        let mut status = Self::ParseSymbolsInPattern(this, pattern, final_pattern, &raw mut symbols_refs);
        if status != regex_parser_status::kSuccess {
            return status;
        }
        let mut match_ = match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e();
        let _match = rt::guard(&raw mut match_);
        if {
            rt::temp!(t_1, regex);
            regex::ctor_char_traits_i8_allocator_i8(t_1.p(), final_pattern, ECMAScript);
            !regex_search_char_traits_i8_a955(line, &raw mut match_, t_1.live(), match_default)
        } {
            return regex_parser_status::kNotMatched;
        }
        // This checks that no backreference groups were used in the pattern except
        // for those added by ParseSymbolsInPattern.
        if vector_SymbolVectorElem::size(&raw const symbols_refs)
            != match_results::<__wrap_iter<*const i8>>::size(&raw const match_).wrapping_sub(1)
        {
            return regex_parser_status::kWrongPattern;
        }
        status = Self::CheckSymbolsMatchedValues(this, &raw const symbols_refs, &raw const match_);
        if status != regex_parser_status::kSuccess {
            return status;
        }
        Self::CommitSymbolsDefinitions(this, &raw const symbols_refs, &raw const match_);
        regex_parser_status::kSuccess
    }

    /// Returns whether a symbol is defined in the symbol name.
    #[inline]
    pub unsafe fn IsSymbolDefined(this: *const Self, symbol_name: *const basic_string<i8>) -> bool {
        let symbol_map_iter =
            map_string_SymbolInfo::__Cr_find_string_ref_const_053df(&raw const (*this).map_, symbol_name);
        __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            RegexParser_SymbolInfo,
            __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
        >(symbol_map_iter, end_map_string_SymbolInfo(&raw const (*this).map_))
    }

    /// Returns the matched value for a symbol.
    #[inline]
    pub unsafe fn GetSymbolMatchedValue(
        ret: *mut basic_string<i8>,
        this: *const Self,
        symbol_name: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
            ret,
            RegexParser_SymbolInfo::matched_value(
                &raw const (*__map_const_iterator::<__tree_const_iterator_b076>::__Cr_op_arrow_const_d574b(
                    &map_string_SymbolInfo::__Cr_find_string_ref_const_053df(&raw const (*this).map_, symbol_name),
                ))
                .second,
            ),
        );
    }

    /// Prints the symbol table.
    #[inline]
    pub unsafe fn PrintSymbols(this: *const Self, os: *mut ostream) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(os, c"Printing symbol table...".as_ptr()),
            Some(endl_i8_char_traits_i8),
        );
        let mut begin_1 = map_string_SymbolInfo::begin_const::<
            __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
        >(&raw const (*this).map_);
        let end_1 = map_string_SymbolInfo::end_const::<
            __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
        >(&raw const (*this).map_);
        while __Cr_op_ne_T_T_02a41::<
            basic_string<i8>,
            RegexParser_SymbolInfo,
            __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
        >(begin_1, end_1)
        {
            let t = __map_const_iterator::<__tree_const_iterator_b076>::__Cr_op_deref_const_ff0ab(&raw const begin_1);
            let sym_name = &raw const (*t).first;
            let sym_info = &raw const (*t).second;
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_i8_char_traits_i8_allocator_i8(
                                op_shl_char_traits_i8_i8_ptr(os, c"<<".as_ptr()),
                                sym_name,
                            ),
                            c">>: \"".as_ptr(),
                        ),
                        RegexParser_SymbolInfo::matched_value(sym_info),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            __map_const_iterator::<__tree_const_iterator_b076>::op_inc(&raw mut begin_1);
        }
    }
}

/// Fixed layout for the symbol reference match.
pub type RegexParser_SymbolMatchIndex = u32;
impl RegexParser {
    pub const kFullSubmatch: RegexParser_SymbolMatchIndex = 0;
    pub const kName: RegexParser_SymbolMatchIndex = 1;
    pub const kDefRegex: RegexParser_SymbolMatchIndex = 2;
    pub const kSize: RegexParser_SymbolMatchIndex = (Self::kDefRegex as i32 + 1) as u32;

    /// Processes a symbol reference: for definitions it adds the symbol regex, for
    /// uses it adds actual literal from a previously matched definition. Also
    /// fills the symbol references vector.
    #[inline]
    pub unsafe fn ProcessSymbol(
        this: *const Self,
        match_: *const match_results<__wrap_iter<*const i8>>,
        symbols_refs: *mut vector_SymbolVectorElem,
        new_pattern: *mut basic_string<i8>,
    ) -> RegexParser_Status {
        let is_def = sub_match::<__wrap_iter<*const i8>>::length(match_results::<__wrap_iter<*const i8>>::op_index(
            match_,
            Self::kDefRegex as usize,
        )) != 0;
        let mut symbol_name = rt::room!(basic_string<i8>);
        sub_match::<__wrap_iter<*const i8>>::to_string(
            &raw mut symbol_name,
            match_results::<__wrap_iter<*const i8>>::op_index(match_, Self::kName as usize),
        );
        let _symbol_name = rt::guard(&raw mut symbol_name);
        if is_def {
            // Make sure the symbol isn't already defined.
            let symbol_iter: __wrap_iter<*mut RegexParser_SymbolVectorElem> = {
                rt::temp!(t_1, RegexParser_ProcessSymbol_Lambda);
                find_if_d616(
                    vector_SymbolVectorElem::begin(symbols_refs),
                    vector_SymbolVectorElem::end(symbols_refs),
                    {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                            &raw mut (*t_1.p()).symbol_name,
                            &raw const symbol_name,
                        );
                        t_1.live()
                    },
                )
            };
            if !__Cr_op_eq_T_T_bc68b::<RegexParser_SymbolVectorElem>(
                symbol_iter,
                __Cr_end_T_50_592b3::<RegexParser_SymbolVectorElem>(symbols_refs),
            ) {
                return regex_parser_status::kRedefinition;
            }
            vector_SymbolVectorElem::emplace_back_bool_string_ref(symbols_refs, &mut true, &raw const symbol_name);
            <basic_string<i8>>::append(new_pattern, c"(".as_ptr());
            {
                rt::temp!(t_3, basic_string<i8>);
                sub_match::<__wrap_iter<*const i8>>::to_string(
                    t_3.p(),
                    match_results::<__wrap_iter<*const i8>>::op_index(match_, Self::kDefRegex as usize),
                );
                <basic_string<i8>>::append_string_ref(new_pattern, t_3.live());
            }
            <basic_string<i8>>::append(new_pattern, c")".as_ptr());
        } else {
            let symbol_map_iter = map_string_SymbolInfo::__Cr_find_string_ref_const_053df(
                &raw const (*this).map_,
                &raw const symbol_name,
            );
            if __Cr_op_eq_T_T_70eaf::<
                basic_string<i8>,
                RegexParser_SymbolInfo,
                __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
            >(symbol_map_iter, end_map_string_SymbolInfo(&raw const (*this).map_))
            {
                return regex_parser_status::kDefNotFound;
            }
            let sym_info = &raw const (*__map_const_iterator::<__tree_const_iterator_b076>::__Cr_op_arrow_const_d574b(
                &raw const symbol_map_iter,
            ))
            .second;
            <basic_string<i8>>::append(new_pattern, c"(".as_ptr());
            <basic_string<i8>>::append_string_ref(new_pattern, RegexParser_SymbolInfo::matched_value(sym_info));
            <basic_string<i8>>::append(new_pattern, c")".as_ptr());
            vector_SymbolVectorElem::emplace_back_bool_string_ref(symbols_refs, &mut false, &raw const symbol_name);
        }
        regex_parser_status::kSuccess
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexParser_ProcessSymbol_Lambda {
    pub symbol_name: basic_string<i8>,
}

impl rt::Destroy for RegexParser_ProcessSymbol_Lambda {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser_ProcessSymbol_Lambda) { RegexParser_ProcessSymbol_Lambda::dtor(this) }
}

impl RegexParser_ProcessSymbol_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, ref_: *const RegexParser_SymbolVectorElem) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(
            RegexParser_SymbolVectorElem::symbol_name(ref_),
            &raw const (*this).symbol_name,
        )
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).symbol_name); }
}

impl RegexParser {
    /// Parses the input pattern regex, processes symbols defs and uses inside
    /// it, fills a raw pattern used for std::regex_search.
    #[inline]
    pub unsafe fn ParseSymbolsInPattern(
        this: *const Self,
        pattern: *const basic_string<i8>,
        raw_pattern: *mut basic_string<i8>,
        symbols_refs: *mut vector_SymbolVectorElem,
    ) -> RegexParser_Status {
        let mut low = <basic_string<i8>>::cbegin(pattern);
        let high = <basic_string<i8>>::cend(pattern);
        let mut match_ = match_results::<__wrap_iter<*const i8>>::__Cr_new_34e7e();
        let _match = rt::guard(&raw mut match_);
        while !__Cr_op_eq_T_T_1f82b::<i8>(low, high) {
            // Search for a symbol reference.
            if !regex_search_const_i8_ptr_6653(
                low,
                high,
                &raw mut match_,
                &raw const (*this).symbol_ref_regex_,
                match_default,
            ) {
                <basic_string<i8>>::append___wrap_iter_const_i8_ptr_0(raw_pattern, low, high);
                break;
            }
            if match_results::<__wrap_iter<*const i8>>::size(&raw const match_) != Self::kSize as usize {
                return regex_parser_status::kWrongPattern;
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                sub_match::<__wrap_iter<*const i8>>::to_string(
                    t_1.p(),
                    match_results::<__wrap_iter<*const i8>>::prefix(&raw const match_),
                );
                <basic_string<i8>>::append_string_ref(raw_pattern, t_1.live());
            }
            let status = Self::ProcessSymbol(this, &raw const match_, symbols_refs, raw_pattern);
            if status != regex_parser_status::kSuccess {
                return status;
            }
            low = (*match_results::<__wrap_iter<*const i8>>::op_index(&raw const match_, Self::kFullSubmatch as usize))
                .base
                .second;
        }
        regex_parser_status::kSuccess
    }

    /// Checks that there are no symbol redefinitions and the symbols uses matched
    /// literal values are equal to corresponding matched definitions.
    #[inline]
    pub unsafe fn CheckSymbolsMatchedValues(
        this: *const Self,
        symbols_refs: *const vector_SymbolVectorElem,
        match_: *const match_results<__wrap_iter<*const i8>>,
    ) -> RegexParser_Status {
        // There is a one-to-one correspondence between matched subexpressions and
        // symbols refences in the vector (by construction).
        let mut vec_pos: usize = 0;
        let size = vector_SymbolVectorElem::size(symbols_refs);
        while vec_pos < size {
            {
                rt::local!(elem, RegexParser_SymbolVectorElem);
                RegexParser_SymbolVectorElem::internal_ctor_SymbolVectorElem_ref_06ba6(
                    elem,
                    vector_SymbolVectorElem::op_index_const(symbols_refs, vec_pos),
                );
                let _elem = rt::guard(elem);
                let map_iter = map_string_SymbolInfo::__Cr_find_string_ref_const_053df(
                    &raw const (*this).map_,
                    RegexParser_SymbolVectorElem::symbol_name(elem),
                );
                if RegexParser_SymbolVectorElem::is_def(elem) {
                    if __Cr_op_ne_T_T_02a41::<
                        basic_string<i8>,
                        RegexParser_SymbolInfo,
                        __Cr___tree_node_c55ed<__value_type_string_SymbolInfo, pair_const_string_SymbolInfo>,
                    >(map_iter, end_map_string_SymbolInfo(&raw const (*this).map_))
                    {
                        return regex_parser_status::kRedefinition;
                    }
                } else {
                    // We replaced use with matched definition value literal.
                }
            }
            vec_pos = vec_pos.wrapping_add(1);
        }
        regex_parser_status::kSuccess
    }

    /// Commits symbols definitions and their matched values to the symbol table.
    #[inline]
    pub unsafe fn CommitSymbolsDefinitions(
        this: *mut Self,
        groups_vector: *const vector_SymbolVectorElem,
        match_: *const match_results<__wrap_iter<*const i8>>,
    ) {
        let mut vec_pos: usize = 0;
        let size = vector_SymbolVectorElem::size(groups_vector);
        while vec_pos < size {
            {
                let match_pos = vec_pos.wrapping_add(1);
                rt::local!(elem, RegexParser_SymbolVectorElem);
                RegexParser_SymbolVectorElem::internal_ctor_SymbolVectorElem_ref_06ba6(
                    elem,
                    vector_SymbolVectorElem::op_index_const(groups_vector, vec_pos),
                );
                let _elem = rt::guard(elem);
                if RegexParser_SymbolVectorElem::is_def(elem) {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_1, RegexParser_SymbolInfo);
                        map_string_SymbolInfo::emplace_string_ref_SymbolInfo(
                            &raw mut (*this).map_,
                            RegexParser_SymbolVectorElem::symbol_name(elem),
                            {
                                RegexParser_SymbolInfo::ctor(t_1.p(), {
                                    sub_match::<__wrap_iter<*const i8>>::to_string(
                                        t_2.p(),
                                        match_results::<__wrap_iter<*const i8>>::op_index(match_, match_pos),
                                    );
                                    t_2.live()
                                });
                                t_1.live()
                            },
                        );
                    }
                    // Silence warning about unused variable.
                }
            }
            vec_pos = vec_pos.wrapping_add(1);
        }
    }
}
