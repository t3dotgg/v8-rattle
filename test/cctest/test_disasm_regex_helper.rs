// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-disasm-regex-helper.cc, test/cctest/test-disasm-regex-helper.h

use crate::copies::lib::istream::{basic_istream, getline};
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder::Call;
use crate::imports::cout;
use crate::include::v8_function::Function;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use crate::lib::regex;
use crate::lib::algorithm::find_if_ptr___wrap_iter_2;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{basic_ios, ios_base};
use crate::lib::iterator::{__wrap_iter, end_2, end_ref, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapSymbolInfo, __map_const_iterator, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeSymbolInfo, allocator};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, basic_regex, match_results, sub_match};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{basic_string, eq};
use crate::lib::tree::{TreeConstIteratorStringValueTypeSymbolInfo, __tree_node};
use crate::lib::utility::PairStringBasicStringConstSymbolInfo;
use crate::lib::vector::{VectorStringAllocator, VectorSymbolVectorElem};
use crate::opaque::ValueTypeSymbolInfo;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_i32, v8_fatal};
use crate::src::builtins::builtins_array_gen;
use crate::src::codegen::code_reference::CodeReference;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::sstream::basic_istringstream;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::cctest::cctest::{CcTest, v8_str};
use crate::test_::cctest::copies::lib::regex::regex_search;
use crate::test_::cctest::copies::src::base::logging::cmp_eq_impl_regex_parser_status;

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
    pub symbol_ref_regex: basic_regex,
    pub map: MapSymbolInfo,
}

impl RegexParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapSymbolInfo::destroy_3(&raw mut (*this).map);
        basic_regex::destroy(&raw mut (*this).symbol_ref_regex);
    }
}

/// Status codes used for return values and error diagnostics.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegexParserStatus {
    Success = 0,
    NotMatched,
    WrongPattern,
    DefNotFound,
    Redefinition,
}

/// This class holds info on a symbol definition.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolInfo {
    pub matched_value: basic_string<i8>,
}

impl SymbolInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self, matched_value: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).matched_value, matched_value);
    }

    /// Returns an actual matched value for the symbol.
    #[inline]
    pub unsafe fn matched_value(this: *const Self) -> *const basic_string<i8> { &raw const (*this).matched_value }
}

impl rt::Destroy for SymbolInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolInfo) { SymbolInfo::destroy(this) }
}

/// This class holds temporary info on a symbol while processing an input line.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SymbolVectorElem {
    pub is_def: bool,
    pub symbol_name: basic_string<i8>,
}

impl SymbolVectorElem {
    #[inline]
    pub unsafe fn construct(this: *mut Self, is_def: bool, symbol_name: *const basic_string<i8>) {
        (*this).is_def = is_def;
        <basic_string<i8>>::construct_copy(&raw mut (*this).symbol_name, symbol_name);
    }

    #[inline]
    pub unsafe fn is_def(this: *const Self) -> bool { (*this).is_def }

    #[inline]
    pub unsafe fn symbol_name(this: *const Self) -> *const basic_string<i8> { &raw const (*this).symbol_name }
}

impl rt::Destroy for SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolVectorElem) { SymbolVectorElem::destroy(this) }
}

/// Fixed layout for the symbol reference match.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SymbolMatchIndex {
    FullSubmatch = 0,
    Name = 1,
    DefRegex = 2,
    Size,
}

impl RegexParser {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        basic_regex::construct_with_p(
            &raw mut (*this).symbol_ref_regex,
            c"<<([a-zA-Z_][a-zA-Z0-9_]*)(?::(.*?))?>>".as_ptr(),
            ECMA_SCRIPT,
        );
        MapSymbolInfo::construct(&raw mut (*this).map);
    }
}

impl SymbolInfo {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).matched_value, &raw mut (*p1).matched_value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).matched_value); }
}

impl SymbolVectorElem {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).is_def = (*p1).is_def;
        <basic_string<i8>>::construct_copy(&raw mut (*this).symbol_name, &raw const (*p1).symbol_name);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).is_def = (*p1).is_def;
        <basic_string<i8>>::construct_move(&raw mut (*this).symbol_name, &raw mut (*p1).symbol_name);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).symbol_name); }
}

impl RegexParser {
    /// Tries to match (actually search, similar to std::regex_serach) the line
    /// against the pattern (possibly containing symbols references) and if
    /// matched commits symbols definitions from the pattern to the symbol table.
    ///
    /// Returns: status of the matching attempt.
    ///
    /// Important: the format of pattern regexs is based on std::ECMA_SCRIPT syntax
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
    pub unsafe fn process_pattern(
        this: *mut Self,
        line: *const basic_string<i8>,
        pattern: *const basic_string<i8>,
    ) -> RegexParserStatus {
        // Processed pattern which is going to be used for std::regex_search; symbol
        // references are replaced accordingly to the reference type - def or use.
        rt::object!(basic_string<i8>, final_pattern = <basic_string<i8>>::construct());
        // A vector of records for symbols references in the pattern. The format is
        // {is_definition, symbol_name}.
        rt::scoped!(VectorSymbolVectorElem, symbols_refs = VectorSymbolVectorElem::new());
        let mut status = Self::parse_symbols_in_pattern(this, pattern, final_pattern, &raw mut symbols_refs);
        if !matches!(status, RegexParserStatus::Success) {
            return status;
        }
        rt::scoped!(match_results<__wrap_iter<*const i8>>, match_ = match_results::<__wrap_iter<*const i8>>::new());
        if {
            rt::temp!(t, basic_regex);
            basic_regex::construct_with_p_string(t.p(), final_pattern, ECMA_SCRIPT);
            !regex_search(line, &raw mut match_, t.live(), MATCH_DEFAULT)
        } {
            return RegexParserStatus::NotMatched;
        }
        // This checks that no backreference groups were used in the pattern except
        // for those added by parse_symbols_in_pattern.
        if VectorSymbolVectorElem::size(&raw const symbols_refs)
            != match_results::<__wrap_iter<*const i8>>::size(&raw const match_).wrapping_sub(1)
        {
            return RegexParserStatus::WrongPattern;
        }
        status = Self::check_symbols_matched_values(this, &raw const symbols_refs, &raw const match_);
        if !matches!(status, RegexParserStatus::Success) {
            return status;
        }
        Self::commit_symbols_definitions(this, &raw const symbols_refs, &raw const match_);
        RegexParserStatus::Success
    }

    /// Returns whether a symbol is defined in the symbol name.
    #[inline]
    pub unsafe fn is_symbol_defined(this: *const Self, symbol_name: *const basic_string<i8>) -> bool {
        let symbol_map_iter = MapSymbolInfo::find_const(&raw const (*this).map, symbol_name);
        ne_tree_const_iterator::<
            basic_string<i8>,
            SymbolInfo,
            __tree_node<ValueTypeSymbolInfo, PairStringBasicStringConstSymbolInfo>,
        >(
            symbol_map_iter,
            end_2::<MapSymbolInfo, __map_const_iterator<TreeConstIteratorStringValueTypeSymbolInfo>>(
                &raw const (*this).map,
            ),
        )
    }

    /// Returns the matched value for a symbol.
    #[inline]
    pub unsafe fn get_symbol_matched_value(
        ret: *mut basic_string<i8>,
        this: *const Self,
        symbol_name: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::construct_copy(
            ret,
            SymbolInfo::matched_value(
                &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeSymbolInfo>::arrow(
                    &MapSymbolInfo::find_const(&raw const (*this).map, symbol_name),
                ))
                .second,
            ),
        );
    }

    /// Prints the symbol table.
    #[inline]
    pub unsafe fn print_symbols(this: *const Self, os: *mut basic_ostream) {
        basic_ostream::shl(print_str(os, c"Printing symbol table...".as_ptr()), Some(endl));
        let mut begin = MapSymbolInfo::begin_const(&raw const (*this).map);
        let end = MapSymbolInfo::end_const(&raw const (*this).map);
        while ne_tree_const_iterator::<
            basic_string<i8>,
            SymbolInfo,
            __tree_node<ValueTypeSymbolInfo, PairStringBasicStringConstSymbolInfo>,
        >(begin, end)
        {
            let t = __map_const_iterator::<TreeConstIteratorStringValueTypeSymbolInfo>::deref(&raw const begin);
            let sym_name = &raw const (*t).first;
            let sym_info = &raw const (*t).second;
            basic_ostream::shl(
                print_str(
                    print_string(
                        print_str(print_string(print_str(os, c"<<".as_ptr()), sym_name), c">>: \"".as_ptr()),
                        SymbolInfo::matched_value(sym_info),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(endl),
            );
            __map_const_iterator::<TreeConstIteratorStringValueTypeSymbolInfo>::inc(&raw mut begin);
        }
    }

    /// Processes a symbol reference: for definitions it adds the symbol regex, for
    /// uses it adds actual literal from a previously matched definition. Also
    /// fills the symbol references vector.
    #[inline]
    pub unsafe fn process_symbol(
        this: *const Self,
        match_: *const match_results<__wrap_iter<*const i8>>,
        symbols_refs: *mut VectorSymbolVectorElem,
        new_pattern: *mut basic_string<i8>,
    ) -> RegexParserStatus {
        let is_def = sub_match::<__wrap_iter<*const i8>>::length(match_results::<__wrap_iter<*const i8>>::index(
            match_,
            SymbolMatchIndex::DefRegex as usize,
        )) != 0;
        let mut symbol_name = rt::room!(basic_string<i8>);
        sub_match::<__wrap_iter<*const i8>>::to_string(
            &raw mut symbol_name,
            match_results::<__wrap_iter<*const i8>>::index(match_, SymbolMatchIndex::Name as usize),
        );
        let _symbol_name = rt::guard(&raw mut symbol_name);
        if is_def {
            // Make sure the symbol isn't already defined.
            let symbol_iter: __wrap_iter<*mut SymbolVectorElem> = {
                rt::temp!(t, ProcessSymbolClosure);
                find_if_ptr___wrap_iter_2::<SymbolVectorElem, ProcessSymbolClosure>(
                    VectorSymbolVectorElem::begin(symbols_refs),
                    VectorSymbolVectorElem::end(symbols_refs),
                    {
                        <basic_string<i8>>::construct_copy(&raw mut (*t.p()).symbol_name, &raw const symbol_name);
                        t.live()
                    },
                )
            };
            if !eq_wrap_iter::<SymbolVectorElem>(
                symbol_iter,
                end_ref::<VectorSymbolVectorElem, __wrap_iter<*mut SymbolVectorElem>>(symbols_refs),
            ) {
                return RegexParserStatus::Redefinition;
            }
            VectorSymbolVectorElem::emplace_back_24::<bool, *const basic_string<i8>, bool, *const basic_string<i8>>(
                symbols_refs,
                &mut true,
                &raw const symbol_name,
            );
            <basic_string<i8>>::append_i8(new_pattern, c"(".as_ptr());
            {
                rt::temp!(t, basic_string<i8>);
                sub_match::<__wrap_iter<*const i8>>::to_string(
                    t.p(),
                    match_results::<__wrap_iter<*const i8>>::index(match_, SymbolMatchIndex::DefRegex as usize),
                );
                <basic_string<i8>>::append(new_pattern, t.live());
            }
            <basic_string<i8>>::append_i8(new_pattern, c")".as_ptr());
        } else {
            let symbol_map_iter = MapSymbolInfo::find_const(&raw const (*this).map, &raw const symbol_name);
            if eq_tree_const_iterator::<
                basic_string<i8>,
                SymbolInfo,
                __tree_node<ValueTypeSymbolInfo, PairStringBasicStringConstSymbolInfo>,
            >(
                symbol_map_iter,
                end_2::<MapSymbolInfo, __map_const_iterator<TreeConstIteratorStringValueTypeSymbolInfo>>(
                    &raw const (*this).map,
                ),
            ) {
                return RegexParserStatus::DefNotFound;
            }
            let sym_info = &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeSymbolInfo>::arrow(
                &raw const symbol_map_iter,
            ))
            .second;
            <basic_string<i8>>::append_i8(new_pattern, c"(".as_ptr());
            <basic_string<i8>>::append(new_pattern, SymbolInfo::matched_value(sym_info));
            <basic_string<i8>>::append_i8(new_pattern, c")".as_ptr());
            VectorSymbolVectorElem::emplace_back_24::<bool, *const basic_string<i8>, bool, *const basic_string<i8>>(
                symbols_refs,
                &mut false,
                &raw const symbol_name,
            );
        }
        RegexParserStatus::Success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessSymbolClosure {
    pub symbol_name: basic_string<i8>,
}

impl ProcessSymbolClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ref_: *const SymbolVectorElem) -> bool {
        eq(SymbolVectorElem::symbol_name(ref_), &raw const (*this).symbol_name)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).symbol_name); }
}

impl rt::Destroy for ProcessSymbolClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessSymbolClosure) { ProcessSymbolClosure::destroy(this) }
}

impl RegexParser {
    /// Parses the input pattern regex, processes symbols defs and uses inside
    /// it, fills a raw pattern used for std::regex_search.
    #[inline]
    pub unsafe fn parse_symbols_in_pattern(
        this: *const Self,
        pattern: *const basic_string<i8>,
        raw_pattern: *mut basic_string<i8>,
        symbols_refs: *mut VectorSymbolVectorElem,
    ) -> RegexParserStatus {
        let mut low = <basic_string<i8>>::cbegin(pattern);
        let high = <basic_string<i8>>::cend(pattern);
        rt::scoped!(match_results<__wrap_iter<*const i8>>, match_ = match_results::<__wrap_iter<*const i8>>::new());
        while !eq_wrap_iter_wrap_iter::<i8>(low, high) {
            // Search for a symbol reference.
            if !regex::regex_search(low, high, &raw mut match_, &raw const (*this).symbol_ref_regex, MATCH_DEFAULT) {
                <basic_string<i8>>::append_with_last_str___wrap_iter(raw_pattern, low, high);
                break;
            }
            if match_results::<__wrap_iter<*const i8>>::size(&raw const match_) != SymbolMatchIndex::Size as usize {
                return RegexParserStatus::WrongPattern;
            }
            {
                rt::temp!(t, basic_string<i8>);
                sub_match::<__wrap_iter<*const i8>>::to_string(
                    t.p(),
                    match_results::<__wrap_iter<*const i8>>::prefix(&raw const match_),
                );
                <basic_string<i8>>::append(raw_pattern, t.live());
            }
            let status = Self::process_symbol(this, &raw const match_, symbols_refs, raw_pattern);
            if !matches!(status, RegexParserStatus::Success) {
                return status;
            }
            low = (*match_results::<__wrap_iter<*const i8>>::index(
                &raw const match_,
                SymbolMatchIndex::FullSubmatch as usize,
            ))
            .base
            .second;
        }
        RegexParserStatus::Success
    }

    /// Checks that there are no symbol redefinitions and the symbols uses matched
    /// literal values are equal to corresponding matched definitions.
    #[inline]
    pub unsafe fn check_symbols_matched_values(
        this: *const Self,
        symbols_refs: *const VectorSymbolVectorElem,
        match_: *const match_results<__wrap_iter<*const i8>>,
    ) -> RegexParserStatus {
        // There is a one-to-one correspondence between matched subexpressions and
        // symbols refences in the vector (by construction).
        let mut vec_pos: usize = 0;
        let size = VectorSymbolVectorElem::size(symbols_refs);
        while vec_pos < size {
            {
                rt::object!(
                    elem = SymbolVectorElem::construct_copy(VectorSymbolVectorElem::index_const(symbols_refs, vec_pos))
                );
                let map_iter = MapSymbolInfo::find_const(&raw const (*this).map, SymbolVectorElem::symbol_name(elem));
                if SymbolVectorElem::is_def(elem) {
                    if ne_tree_const_iterator::<
                        basic_string<i8>,
                        SymbolInfo,
                        __tree_node<ValueTypeSymbolInfo, PairStringBasicStringConstSymbolInfo>,
                    >(
                        map_iter,
                        end_2::<MapSymbolInfo, __map_const_iterator<TreeConstIteratorStringValueTypeSymbolInfo>>(
                            &raw const (*this).map,
                        ),
                    ) {
                        return RegexParserStatus::Redefinition;
                    }
                } else {
                    // We replaced use with matched definition value literal.
                }
            }
            vec_pos += 1;
        }
        RegexParserStatus::Success
    }

    /// Commits symbols definitions and their matched values to the symbol table.
    #[inline]
    pub unsafe fn commit_symbols_definitions(
        this: *mut Self,
        groups_vector: *const VectorSymbolVectorElem,
        match_: *const match_results<__wrap_iter<*const i8>>,
    ) {
        let mut vec_pos: usize = 0;
        let size = VectorSymbolVectorElem::size(groups_vector);
        while vec_pos < size {
            {
                let match_pos = vec_pos + 1;
                rt::object!(
                    elem =
                        SymbolVectorElem::construct_copy(VectorSymbolVectorElem::index_const(groups_vector, vec_pos))
                );
                if SymbolVectorElem::is_def(elem) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        rt::temp!(t_2, SymbolInfo);
                        MapSymbolInfo::emplace::<
                            *const basic_string<i8>,
                            *mut SymbolInfo,
                            __tree_node<ValueTypeSymbolInfo, PairStringBasicStringConstSymbolInfo>,
                            *const basic_string<i8>,
                            SymbolInfo,
                            (),
                            (),
                            UniquePtrStringValueTypeTreeNodeSymbolInfo,
                        >(&raw mut (*this).map, SymbolVectorElem::symbol_name(elem), {
                            SymbolInfo::construct(t_2.p(), {
                                sub_match::<__wrap_iter<*const i8>>::to_string(
                                    t.p(),
                                    match_results::<__wrap_iter<*const i8>>::index(match_, match_pos),
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                    }
                    // Silence warning about unused variable.
                }
            }
            vec_pos += 1;
        }
    }
}

impl rt::Destroy for RegexParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser) { RegexParser::destroy(this) }
}

impl ConstructCopy<*mut SymbolInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for SymbolInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SymbolInfo::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SymbolInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SymbolInfo::destroy(this) }
}

impl ConstructCopy<*mut SymbolVectorElem, 0, (), (), (), (), (), (), (), (), (), (), 0> for SymbolVectorElem {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { SymbolVectorElem::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SymbolVectorElem::destroy(this) }
}

impl Call<SymbolVectorElem> for ProcessSymbolClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, ref_: *const SymbolVectorElem) -> bool { ProcessSymbolClosure::call(this, ref_) }
}

pub unsafe fn disassemble_function(ret: *mut basic_string<i8>, function: *const i8) {
    let context = Isolate::get_current_context(CcTest::isolate());
    let f = cast::<DirectHandle<JSReceiver>, DirectHandle<JSFunction>, JSFunction, JSReceiver>(
        Utils::open_direct_handle_function(Local::<Function>::deref(&Local::<Function>::cast(
            MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&CcTest::global()),
                context,
                Local::<Value>::from_local(v8_str(function)),
            )),
        ))),
    );
    let isolate = CcTest::i_isolate();
    let code = Handle::<Code>::with_object(
        JSFunction::code(f.arrow().arrow().arrow(), IsolateForSandbox::new::<isolate::Isolate>(isolate)),
        isolate,
    );
    let begin = Code::instruction_start(code.arrow().arrow());
    let end = Code::instruction_end(code.arrow().arrow());
    rt::object!(os = basic_ostringstream::construct());
    Disassembler::decode(
        isolate,
        os as *mut basic_ostream,
        begin as *mut u8,
        end as *mut u8,
        CodeReference::with_code(code),
        NULL_ADDRESS,
        0,
    );
    basic_ostringstream::str(ret, os);
}

pub unsafe fn check_disassembly_regex_patterns(
    function_name: *const i8,
    patterns_array: *const VectorStringAllocator,
) -> bool {
    rt::local!(reader, basic_istringstream);
    {
        rt::temp!(t, basic_string<i8>);
        disassemble_function(t.p(), function_name);
        basic_istringstream::construct_move(reader, t.live(), ios_base::IN);
    }
    let _reader = rt::guard(reader);
    let size = VectorStringAllocator::size(patterns_array);
    let _match_ = rt::scoped(match_results::<__wrap_iter<*const i8>>::new());
    rt::object!(basic_string<i8>, line = <basic_string<i8>>::construct());
    rt::object!(parser = RegexParser::construct());
    let first_pattern = VectorStringAllocator::index_const(patterns_array, 0);
    while basic_ios::to_bool(rt::virtual_base_const::<basic_istream, basic_ios>(
        getline(reader as *mut basic_istream, line),
        -3,
    )) {
        let mut status = RegexParser::process_pattern(parser, line, first_pattern);
        if matches!(status, RegexParserStatus::Success) {
            rt::check!(
                !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                    getline(reader as *mut basic_istream, line),
                    -3
                )),
                v8_fatal,
                c"std::getline(reader, line)"
            );
            for i in 1..size {
                let pattern = VectorStringAllocator::index_const(patterns_array, i);
                status = RegexParser::process_pattern(parser, line, pattern);
                if !matches!(status, RegexParserStatus::Success) {
                    basic_ostream::shl(
                        print_str(
                            print_string(print_str(cout.p(), c"Pattern \"".as_ptr()), pattern),
                            c"\" not found".as_ptr(),
                        ),
                        Some(endl),
                    );
                    basic_ostream::shl(
                        print_str(print_string(print_str(cout.p(), c"Line: \"".as_ptr()), line), c"\":".as_ptr()),
                        Some(endl),
                    );
                    RegexParser::print_symbols(parser, cout.p());
                    return false;
                }
                rt::check!(
                    !basic_ios::not(rt::virtual_base_const::<basic_istream, basic_ios>(
                        getline(reader as *mut basic_istream, line),
                        -3
                    )),
                    v8_fatal,
                    c"std::getline(reader, line)"
                );
            }
            return true;
        }
    }
    false
}

pub unsafe fn regex_check(
    inputs: *const VectorStringAllocator,
    patterns: *const VectorStringAllocator,
    expected_status: RegexParserStatus,
    func: *mut function<*const __policy_storage, *const RegexParser>,
) {
    let size = VectorStringAllocator::size(patterns);
    check_eq_3!(size, VectorStringAllocator::size(inputs), c"size == inputs.size()");
    rt::object!(parser = RegexParser::construct());
    let mut status = RegexParserStatus::Success;
    let mut i: usize = 0;
    while i < size.wrapping_sub(1) {
        let line = VectorStringAllocator::index_const(inputs, i);
        let pattern = VectorStringAllocator::index_const(patterns, i);
        status = RegexParser::process_pattern(parser, line, pattern);
        let _cmp = cmp_eq_impl_regex_parser_status(status, RegexParserStatus::Success);
        rt::check!(_cmp, v8_fatal, c"status == RegexParser::Status::kSuccess");
        i += 1;
    }
    let line = VectorStringAllocator::index_const(inputs, i);
    let pattern = VectorStringAllocator::index_const(patterns, i);
    status = RegexParser::process_pattern(parser, line, pattern);
    if status != expected_status {
        RegexParser::print_symbols(parser, cout.p());
    }
    let _cmp = cmp_eq_impl_regex_parser_status(status, expected_status);
    rt::check!(_cmp, v8_fatal, c"status == expected_status");
    function::<*const __policy_storage, *const RegexParser>::call_3(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

/// Check a line against a pattern.
pub unsafe fn regex_check_one(
    line: *const basic_string<i8>,
    pattern: *const basic_string<i8>,
    expected_status: RegexParserStatus,
    func: *mut function<*const __policy_storage, *const RegexParser>,
) {
    rt::object!(parser = RegexParser::construct());
    let status = RegexParser::process_pattern(parser, line, pattern);
    let _cmp = cmp_eq_impl_regex_parser_status(status, expected_status);
    rt::check!(_cmp, v8_fatal, c"status == expected_status");
    function::<*const __policy_storage, *const RegexParser>::call_3(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

pub unsafe fn test_symbol_value(
    sym_name: *const basic_string<i8>,
    value: *const basic_string<i8>,
    p: *const RegexParser,
) {
    check!(RegexParser::is_symbol_defined(p, sym_name), c"p.IsSymbolDefined(sym_name)");
    let _cmp: bool = {
        rt::temp!(t, basic_string<i8>);
        RegexParser::get_symbol_matched_value(t.p(), p, sym_name);
        cmp_eq_impl_i32(<basic_string<i8>>::compare(t.live(), value), 0)
    };
    rt::check!(_cmp, v8_fatal, c"p.GetSymbolMatchedValue(sym_name).compare(value) == 0");
}

/// clang-format off
pub unsafe fn test_regex_parser_single_lines() {
    //
    // Simple one-liners for found/not found.
    //
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c" a b a bc a".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::NotMatched,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"aaabbaaa".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"ab.*?a".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"aaabbaa".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::NotMatched,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"(aaa)".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"\\(a+\\)".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"r<<Def:[a-z]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_2>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_2 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    // Backreference/submatch groups are forbidden.
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"((aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::WrongPattern,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    // Using passive groups.
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"(?:(?:aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(
                    t_3.p(),
                    Closure { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    //
    // Symbol definitions.
    //
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"r<<Def:19>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_3>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_3 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(t_2.p(), c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_4>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_4 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_5>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_5 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?r[0-9]".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_6>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_6 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    // Checks that definitions are not committed unless the pattern is matched.
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::NotMatched,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_7>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_7 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?r<<Def0:[0-9]+>> r<<Def1:[0-9]+>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::Redefinition,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_8>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_8 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>> (r1)".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::WrongPattern,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserSingleLinesClosure_9>(
                    t_3.p(),
                    TestRegexParserSingleLinesClosure_9 { _empty: 0 },
                );
                t_3.live()
            },
        );
    }
    //
    // Undefined symbol references.
    //
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r[0-9].*?r<<Undef>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::DefNotFound,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<
                    TestRegexParserSingleLinesClosure_10,
                >(t_3.p(), TestRegexParserSingleLinesClosure_10 { _empty: 0 });
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?<<Undef>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::DefNotFound,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<
                    TestRegexParserSingleLinesClosure_11,
                >(t_3.p(), TestRegexParserSingleLinesClosure_11 { _empty: 0 });
                t_3.live()
            },
        );
    }
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        <basic_string<i8>>::construct_with_s(t.p(), c"r19 r19".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    c"r<<Def0:[0-9]+>>.*?<<Def0>>".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            },
            RegexParserStatus::DefNotFound,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<
                    TestRegexParserSingleLinesClosure_12,
                >(t_3.p(), TestRegexParserSingleLinesClosure_12 { _empty: 0 });
                t_3.live()
            },
        );
    }
}

pub static REGISTER_TEST_REGEX_PARSER_SINGLE_LINES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regex_parser_single_lines() {
    CcTest::construct(
        REGISTER_TEST_REGEX_PARSER_SINGLE_LINES.p(),
        Some(test_regex_parser_single_lines),
        c"../../test/cctest/test-disasm-regex-helper.cc".as_ptr(),
        c"RegexParserSingleLines".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEX_PARSER_SINGLE_LINES.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_2 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"ty".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_3 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_4 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_5 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"20".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_6 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_7 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_7 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def1\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_8 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_8 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def1\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_9 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_9 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_10 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_10 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Undef".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Undef\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_11 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_11 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Undef".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Undef\")"
        );
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserSingleLinesClosure_12 {
    pub _empty: u8,
}

impl TestRegexParserSingleLinesClosure_12 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        rt::check!(
            !{
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
                !!RegexParser::is_symbol_defined(p, t.live())
            },
            v8_fatal,
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_2::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_3::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_4::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_5 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_5::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_6 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_6::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_7 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_7::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_8 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_8::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_9 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_9::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_10 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_10::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_11 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_11::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserSingleLinesClosure_12 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserSingleLinesClosure_12::call(this, p) }
}

pub unsafe fn test_regex_parser_multi_lines() {
    {
        rt::temp!(t, [basic_string<i8>; 2]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, VectorStringAllocator);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            t_2.p(),
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(
                        a.add(1),
                        c" a b a b c a".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                } as *const basic_string<i8>,
                __size: 2,
            },
        );
        regex_check(
            t_2.live(),
            {
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(a, c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"a b c".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                t_4.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<Closure_2>(
                    t_5.p(),
                    Closure_2 { _empty: 0 },
                );
                t_5.live()
            },
        );
    }
    {
        rt::temp!(t, [basic_string<i8>; 2]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, VectorStringAllocator);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            t_2.p(),
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(a.add(1), c"r17 = r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                } as *const basic_string<i8>,
                __size: 2,
            },
        );
        regex_check(
            t_2.live(),
            {
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a,
                                c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"[0-9]+ = <<Def>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                t_4.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserMultiLinesClosure>(
                    t_5.p(),
                    TestRegexParserMultiLinesClosure { _empty: 0 },
                );
                t_5.live()
            },
        );
    }
    {
        rt::temp!(t, [basic_string<i8>; 3]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, [basic_string<i8>; 3]);
        rt::temp!(t_4, VectorStringAllocator);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            t_2.p(),
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c"r16 = r15 + r13".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(
                        a.add(1),
                        c"r17 = r16 + r14".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    <basic_string<i8>>::construct_with_s(a.add(2), c"r19 = r14".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                } as *const basic_string<i8>,
                __size: 3,
            },
        );
        regex_check(
            t_2.live(),
            {
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a,
                                c"<<Def0:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"<<Def1:r[0-9]+>> = <<Def0>> \\+ <<Def2:r[0-9]+>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a.add(2),
                                c"<<Def3:r[0-9]+>> = <<Def2>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                );
                t_4.live()
            },
            RegexParserStatus::Success,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserMultiLinesClosure_2>(
                    t_5.p(),
                    TestRegexParserMultiLinesClosure_2 { _empty: 0 },
                );
                t_5.live()
            },
        );
    }
    // Constraint is not met for Def (r19 != r16).
    {
        rt::temp!(t, [basic_string<i8>; 2]);
        rt::temp!(t_2, VectorStringAllocator);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, VectorStringAllocator);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        VectorStringAllocator::construct_from_initializer_list_string_basic_string(
            t_2.p(),
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(a, c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>));
                    <basic_string<i8>>::construct_with_s(a.add(1), c"r17 = r19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                } as *const basic_string<i8>,
                __size: 2,
            },
        );
        regex_check(
            t_2.live(),
            {
                VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a,
                                c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            <basic_string<i8>>::construct_with_s(
                                a.add(1),
                                c"[0-9]+ = <<Def>>".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                );
                t_4.live()
            },
            RegexParserStatus::NotMatched,
            {
                function::<*const __policy_storage, *const RegexParser>::construct::<TestRegexParserMultiLinesClosure_3>(
                    t_5.p(),
                    TestRegexParserMultiLinesClosure_3 { _empty: 0 },
                );
                t_5.live()
            },
        );
    }
}

pub static REGISTER_TEST_REGEX_PARSER_MULTI_LINES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regex_parser_multi_lines() {
    CcTest::construct(
        REGISTER_TEST_REGEX_PARSER_MULTI_LINES.p(),
        Some(test_regex_parser_multi_lines),
        c"../../test/cctest/test-disasm-regex-helper.cc".as_ptr(),
        c"RegexParserMultiLines".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEX_PARSER_MULTI_LINES.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLinesClosure {
    pub _empty: u8,
}

impl TestRegexParserMultiLinesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLinesClosure_2 {
    pub _empty: u8,
}

impl TestRegexParserMultiLinesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def0".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def1".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r17".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def2".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r14".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def3".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r19".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestRegexParserMultiLinesClosure_3 {
    pub _empty: u8,
}

impl TestRegexParserMultiLinesClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, p: *const RegexParser) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Def".as_ptr(), rt::zeroed!(allocator<i8>));
            test_symbol_value(
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"r16".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                p,
            );
        }
    }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserMultiLinesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserMultiLinesClosure::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserMultiLinesClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserMultiLinesClosure_2::call(this, p) }
}

impl builtins_array_gen::Call<*const RegexParser, ()> for TestRegexParserMultiLinesClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, p: *const RegexParser) { TestRegexParserMultiLinesClosure_3::call(this, p) }
}
