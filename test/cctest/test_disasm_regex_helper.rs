// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-disasm-regex-helper.cc, test/cctest/test-disasm-regex-helper.h

use crate::copies::lib::istream::{getline, istream};
use crate::imports::cout;
use crate::include::v8_function::Function;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use crate::lib::algorithm::find_if_ptr___wrap_iter;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{__wrap_iter, end_2, end_mut, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapConstIteratorSymbolInfo, MapSymbolInfo, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, regex, smatch, ssub_match};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq, string};
use crate::lib::tree::TreeNodeSymbolInfo;
use crate::lib::type_traits::{CallWithArgs, CallWithPrefix};
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_i32, v8_fatal};
use crate::src::codegen::code_reference::CodeReference;
use crate::src::copies::lib::ostream::endl;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle, New};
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
    pub symbol_ref_regex: regex,
    pub map: MapSymbolInfo,
}

impl RegexParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapSymbolInfo::destroy_5(&raw mut (*this).map);
        regex::destroy(&raw mut (*this).symbol_ref_regex);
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
    pub matched_value: string,
}

impl SymbolInfo {
    #[inline]
    pub unsafe fn new(matched_value: *const string) -> Self { Self { matched_value: string::new_copy(matched_value) } }

    /// Returns an actual matched value for the symbol.
    #[inline]
    pub unsafe fn matched_value(this: *const Self) -> *const string { &raw const (*this).matched_value }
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
    pub symbol_name: string,
}

impl SymbolVectorElem {
    #[inline]
    pub unsafe fn new(is_def: bool, symbol_name: *const string) -> Self {
        Self { is_def, symbol_name: string::new_copy(symbol_name) }
    }

    #[inline]
    pub unsafe fn is_def(this: *const Self) -> bool { (*this).is_def }

    #[inline]
    pub unsafe fn symbol_name(this: *const Self) -> *const string { &raw const (*this).symbol_name }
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
        regex::construct_with_p(
            &raw mut (*this).symbol_ref_regex,
            c"<<([a-zA-Z_][a-zA-Z0-9_]*)(?::(.*?))?>>".as_ptr(),
            ECMA_SCRIPT,
        );
        MapSymbolInfo::construct(&raw mut (*this).map);
    }
}

impl SymbolInfo {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { matched_value: string::new_move(&raw mut (*other).matched_value) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).matched_value); }
}

impl SymbolVectorElem {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { is_def: (*other).is_def, symbol_name: string::new_copy(&raw const (*other).symbol_name) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { is_def: (*other).is_def, symbol_name: string::new_move(&raw mut (*other).symbol_name) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).symbol_name); }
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
    pub unsafe fn process_pattern(this: *mut Self, line: *const string, pattern: *const string) -> RegexParserStatus {
        // Processed pattern which is going to be used for std::regex_search; symbol
        // references are replaced accordingly to the reference type - def or use.
        rt::scoped!(string, final_pattern = string::new());
        // A vector of records for symbols references in the pattern. The format is
        // {is_definition, symbol_name}.
        rt::scoped!(vector<SymbolVectorElem, allocator<SymbolVectorElem>>, symbols_refs = vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::new());
        let mut status = Self::parse_symbols_in_pattern(this, pattern, &raw mut final_pattern, &raw mut symbols_refs);
        if !matches!(status, RegexParserStatus::Success) {
            return status;
        }
        rt::scoped!(smatch, match_ = smatch::new());
        if {
            rt::temp!(t, regex);
            regex::construct_with_p_string(t.p(), &raw const final_pattern, ECMA_SCRIPT);
            !regex_search(line, &raw mut match_, t.live(), MATCH_DEFAULT)
        } {
            return RegexParserStatus::NotMatched;
        }
        // This checks that no backreference groups were used in the pattern except
        // for those added by parse_symbols_in_pattern.
        if vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::size(&raw const symbols_refs)
            != smatch::size(&raw const match_).wrapping_sub(1)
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
    pub unsafe fn is_symbol_defined(this: *const Self, symbol_name: *const string) -> bool {
        let symbol_map_iter = MapSymbolInfo::find(&raw const (*this).map, symbol_name);
        ne_tree_const_iterator::<string, SymbolInfo, TreeNodeSymbolInfo>(
            symbol_map_iter,
            end_2::<MapSymbolInfo, MapConstIteratorSymbolInfo>(&raw const (*this).map),
        )
    }

    /// Returns the matched value for a symbol.
    #[inline]
    pub unsafe fn get_symbol_matched_value(ret: *mut string, this: *const Self, symbol_name: *const string) {
        *ret = string::new_copy(SymbolInfo::matched_value(
            &raw const (*MapConstIteratorSymbolInfo::arrow(&MapSymbolInfo::find(&raw const (*this).map, symbol_name)))
                .second,
        ));
    }

    /// Prints the symbol table.
    #[inline]
    pub unsafe fn print_symbols(this: *const Self, os: *mut ostream) {
        ostream::shl(print_str(os, c"Printing symbol table...".as_ptr()), Some(endl));
        let mut begin = MapSymbolInfo::begin(&raw const (*this).map);
        let end = MapSymbolInfo::end(&raw const (*this).map);
        while ne_tree_const_iterator::<string, SymbolInfo, TreeNodeSymbolInfo>(begin, end) {
            let t = MapConstIteratorSymbolInfo::deref(&raw const begin);
            let sym_name = &raw const (*t).first;
            let sym_info = &raw const (*t).second;
            ostream::shl(
                print_str(
                    print_string(
                        print_str(print_string(print_str(os, c"<<".as_ptr()), sym_name), c">>: \"".as_ptr()),
                        SymbolInfo::matched_value(sym_info),
                    ),
                    c"\"".as_ptr(),
                ),
                Some(endl),
            );
            MapConstIteratorSymbolInfo::inc(&raw mut begin);
        }
    }

    /// Processes a symbol reference: for definitions it adds the symbol regex, for
    /// uses it adds actual literal from a previously matched definition. Also
    /// fills the symbol references vector.
    #[inline]
    pub unsafe fn process_symbol(
        this: *const Self,
        match_: *const smatch,
        symbols_refs: *mut vector<SymbolVectorElem, allocator<SymbolVectorElem>>,
        new_pattern: *mut string,
    ) -> RegexParserStatus {
        let is_def = ssub_match::length(smatch::index(match_, SymbolMatchIndex::DefRegex as usize)) != 0;
        let mut symbol_name = rt::room!(string);
        ssub_match::to_string(&raw mut symbol_name, smatch::index(match_, SymbolMatchIndex::Name as usize));
        let _symbol_name = rt::guard(&raw mut symbol_name);
        if is_def {
            // Make sure the symbol isn't already defined.
            let symbol_iter = find_if_ptr___wrap_iter::<SymbolVectorElem, ProcessSymbolClosure>(
                vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::begin_mut(symbols_refs),
                vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::end_mut(symbols_refs),
                &mut rt::scoped(ProcessSymbolClosure { symbol_name: string::new_copy(&raw const symbol_name) }).0,
            );
            if !eq_wrap_iter::<SymbolVectorElem>(
                symbol_iter,
                end_mut::<vector<SymbolVectorElem, allocator<SymbolVectorElem>>, __wrap_iter<*mut SymbolVectorElem>>(
                    symbols_refs,
                ),
            ) {
                return RegexParserStatus::Redefinition;
            }
            vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::emplace_back_8::<
                bool,
                *const string,
                bool,
                *const string,
            >(symbols_refs, &mut true, &raw const symbol_name);
            string::append_i8(new_pattern, c"(".as_ptr());
            {
                rt::temp!(t, string);
                ssub_match::to_string(t.p(), smatch::index(match_, SymbolMatchIndex::DefRegex as usize));
                string::append(new_pattern, t.live());
            }
            string::append_i8(new_pattern, c")".as_ptr());
        } else {
            let symbol_map_iter = MapSymbolInfo::find(&raw const (*this).map, &raw const symbol_name);
            if eq_tree_const_iterator::<string, SymbolInfo, TreeNodeSymbolInfo>(
                symbol_map_iter,
                end_2::<MapSymbolInfo, MapConstIteratorSymbolInfo>(&raw const (*this).map),
            ) {
                return RegexParserStatus::DefNotFound;
            }
            let sym_info = &raw const (*MapConstIteratorSymbolInfo::arrow(&raw const symbol_map_iter)).second;
            string::append_i8(new_pattern, c"(".as_ptr());
            string::append(new_pattern, SymbolInfo::matched_value(sym_info));
            string::append_i8(new_pattern, c")".as_ptr());
            vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::emplace_back_8::<
                bool,
                *const string,
                bool,
                *const string,
            >(symbols_refs, &mut false, &raw const symbol_name);
        }
        RegexParserStatus::Success
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProcessSymbolClosure {
    pub symbol_name: string,
}

impl ProcessSymbolClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, ref_: *const SymbolVectorElem) -> bool {
        eq(SymbolVectorElem::symbol_name(ref_), &raw const (*this).symbol_name)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).symbol_name); }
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
        pattern: *const string,
        raw_pattern: *mut string,
        symbols_refs: *mut vector<SymbolVectorElem, allocator<SymbolVectorElem>>,
    ) -> RegexParserStatus {
        let mut low = string::cbegin(pattern);
        let high = string::cend(pattern);
        rt::scoped!(smatch, match_ = smatch::new());
        while !eq_wrap_iter_wrap_iter::<i8>(low, high) {
            // Search for a symbol reference.
            if !crate::lib::regex::regex_search(
                low,
                high,
                &raw mut match_,
                &raw const (*this).symbol_ref_regex,
                MATCH_DEFAULT,
            ) {
                string::append_with_last_str_wrap_iter(raw_pattern, low, high);
                break;
            }
            if smatch::size(&raw const match_) != SymbolMatchIndex::Size as usize {
                return RegexParserStatus::WrongPattern;
            }
            {
                rt::temp!(t, string);
                ssub_match::to_string(t.p(), smatch::prefix(&raw const match_));
                string::append(raw_pattern, t.live());
            }
            let status = Self::process_symbol(this, &raw const match_, symbols_refs, raw_pattern);
            if !matches!(status, RegexParserStatus::Success) {
                return status;
            }
            low = (*smatch::index(&raw const match_, SymbolMatchIndex::FullSubmatch as usize)).base.second;
        }
        RegexParserStatus::Success
    }

    /// Checks that there are no symbol redefinitions and the symbols uses matched
    /// literal values are equal to corresponding matched definitions.
    #[inline]
    pub unsafe fn check_symbols_matched_values(
        this: *const Self,
        symbols_refs: *const vector<SymbolVectorElem, allocator<SymbolVectorElem>>,
        match_: *const smatch,
    ) -> RegexParserStatus {
        // There is a one-to-one correspondence between matched subexpressions and
        // symbols refences in the vector (by construction).
        let mut vec_pos: usize = 0;
        let size = vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::size(symbols_refs);
        while vec_pos < size {
            {
                rt::scoped!(
                    SymbolVectorElem,
                    elem = SymbolVectorElem::new_copy(vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::index(
                        symbols_refs,
                        vec_pos
                    ))
                );
                let map_iter =
                    MapSymbolInfo::find(&raw const (*this).map, SymbolVectorElem::symbol_name(&raw const elem));
                if SymbolVectorElem::is_def(&raw const elem) {
                    if ne_tree_const_iterator::<string, SymbolInfo, TreeNodeSymbolInfo>(
                        map_iter,
                        end_2::<MapSymbolInfo, MapConstIteratorSymbolInfo>(&raw const (*this).map),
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
        groups_vector: *const vector<SymbolVectorElem, allocator<SymbolVectorElem>>,
        match_: *const smatch,
    ) {
        let mut vec_pos: usize = 0;
        let size = vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::size(groups_vector);
        while vec_pos < size {
            {
                let match_pos = vec_pos + 1;
                rt::scoped!(
                    SymbolVectorElem,
                    elem = SymbolVectorElem::new_copy(vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::index(
                        groups_vector,
                        vec_pos
                    ))
                );
                if SymbolVectorElem::is_def(&raw const elem) {
                    {
                        rt::temp!(t, string);
                        rt::temp!(t_2, SymbolInfo);
                        MapSymbolInfo::emplace_symbol_info(
                            &raw mut (*this).map,
                            SymbolVectorElem::symbol_name(&raw const elem),
                            {
                                ssub_match::to_string(t.p(), smatch::index(match_, match_pos));
                                *t_2.p() = SymbolInfo::new(t.live());
                                t_2.live()
                            },
                        );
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

rt::forward!(SymbolInfo as NewWithZone<*mut SymbolInfo, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(SymbolInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(SymbolVectorElem as NewWithZone<*mut SymbolVectorElem, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(SymbolVectorElem as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);
rt::forward!(SymbolVectorElem as New<bool, *const string>: new(is_def: bool, symbol_name: *const string) -> Self = Self::new);
rt::forward!(ProcessSymbolClosure as CallWithPrefix<SymbolVectorElem>: call(this: *const Self, ref_: *const SymbolVectorElem) -> bool = Self::call);

pub unsafe fn disassemble_function(ret: *mut string, function: *const i8) {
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
    rt::object!(os = ostringstream::construct());
    Disassembler::decode(
        isolate,
        os as *mut ostream,
        begin as *mut u8,
        end as *mut u8,
        CodeReference::with_code(code),
        NULL_ADDRESS,
        0,
    );
    ostringstream::str(ret, os);
}

pub unsafe fn check_disassembly_regex_patterns(
    function_name: *const i8,
    patterns_array: *const vector<string, allocator<string>>,
) -> bool {
    rt::local!(reader, istringstream);
    {
        rt::temp!(t, string);
        disassemble_function(t.p(), function_name);
        istringstream::construct(reader, t.live(), ios_base::IN);
    }
    let _reader = rt::guard(reader);
    let size = vector::<string, allocator<string>>::size(patterns_array);
    let _match_ = rt::scoped(smatch::new());
    rt::scoped!(string, line = string::new());
    rt::object!(parser = RegexParser::construct());
    let first_pattern = vector::<string, allocator<string>>::index(patterns_array, 0);
    while ios::to_bool(rt::virtual_base_const::<istream, ios>(getline(reader as *mut istream, &raw mut line), -3)) {
        let mut status = RegexParser::process_pattern(parser, &raw const line, first_pattern);
        if matches!(status, RegexParserStatus::Success) {
            rt::check!(
                !ios::not(rt::virtual_base_const::<istream, ios>(getline(reader as *mut istream, &raw mut line), -3)),
                v8_fatal,
                c"std::getline(reader, line)"
            );
            for i in 1..size {
                let pattern = vector::<string, allocator<string>>::index(patterns_array, i);
                status = RegexParser::process_pattern(parser, &raw const line, pattern);
                if !matches!(status, RegexParserStatus::Success) {
                    ostream::shl(
                        print_str(
                            print_string(print_str(cout.p(), c"Pattern \"".as_ptr()), pattern),
                            c"\" not found".as_ptr(),
                        ),
                        Some(endl),
                    );
                    ostream::shl(
                        print_str(
                            print_string(print_str(cout.p(), c"Line: \"".as_ptr()), &raw const line),
                            c"\":".as_ptr(),
                        ),
                        Some(endl),
                    );
                    RegexParser::print_symbols(parser, cout.p());
                    return false;
                }
                rt::check!(
                    !ios::not(rt::virtual_base_const::<istream, ios>(
                        getline(reader as *mut istream, &raw mut line),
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
    inputs: *const vector<string, allocator<string>>,
    patterns: *const vector<string, allocator<string>>,
    expected_status: RegexParserStatus,
    func: *mut function<*const __policy_storage, *const RegexParser>,
) {
    let size = vector::<string, allocator<string>>::size(patterns);
    check_eq_3!(size, vector::<string, allocator<string>>::size(inputs), c"size == inputs.size()");
    rt::object!(parser = RegexParser::construct());
    let mut status = RegexParserStatus::Success;
    let mut i: usize = 0;
    while i < size.wrapping_sub(1) {
        let line = vector::<string, allocator<string>>::index(inputs, i);
        let pattern = vector::<string, allocator<string>>::index(patterns, i);
        status = RegexParser::process_pattern(parser, line, pattern);
        let _cmp = cmp_eq_impl_regex_parser_status(status, RegexParserStatus::Success);
        rt::check!(_cmp, v8_fatal, c"status == RegexParser::Status::kSuccess");
        i += 1;
    }
    let line = vector::<string, allocator<string>>::index(inputs, i);
    let pattern = vector::<string, allocator<string>>::index(patterns, i);
    status = RegexParser::process_pattern(parser, line, pattern);
    if status != expected_status {
        RegexParser::print_symbols(parser, cout.p());
    }
    let _cmp = cmp_eq_impl_regex_parser_status(status, expected_status);
    rt::check!(_cmp, v8_fatal, c"status == expected_status");
    function::<*const __policy_storage, *const RegexParser>::call_2(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

/// Check a line against a pattern.
pub unsafe fn regex_check_one(
    line: *const string,
    pattern: *const string,
    expected_status: RegexParserStatus,
    func: *mut function<*const __policy_storage, *const RegexParser>,
) {
    rt::object!(parser = RegexParser::construct());
    let status = RegexParser::process_pattern(parser, line, pattern);
    let _cmp = cmp_eq_impl_regex_parser_status(status, expected_status);
    rt::check!(_cmp, v8_fatal, c"status == expected_status");
    function::<*const __policy_storage, *const RegexParser>::call_2(func, parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

pub unsafe fn test_symbol_value(sym_name: *const string, value: *const string, p: *const RegexParser) {
    check!(RegexParser::is_symbol_defined(p, sym_name), c"p.IsSymbolDefined(sym_name)");
    let _cmp: bool = {
        rt::temp!(t, string);
        RegexParser::get_symbol_matched_value(t.p(), p, sym_name);
        cmp_eq_impl_i32(string::compare(t.live(), value), 0)
    };
    rt::check!(_cmp, v8_fatal, c"p.GetSymbolMatchedValue(sym_name).compare(value) == 0");
}

/// clang-format off
pub unsafe fn test_regex_parser_single_lines() {
    //
    // Simple one-liners for found/not found.
    //
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c" a b a bc a".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"a b c".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"aaabbaaa".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"ab.*?a".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"aaabbaa".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"^(?:aa+|b)+$".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"(aaa)".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"\\(a+\\)".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 qwerty".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def:[a-z]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"((aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"aaabba".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"(?:(?:aa+)|b)+?".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def:19>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r20".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>>.*?r[0-9]".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>> (r1)".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r[0-9].*?r<<Undef>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r1".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>>.*?<<Undef>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, function<*const __policy_storage, *const RegexParser>);
        *t.p() = string::with_s(c"r19 r19".as_ptr(), rt::zeroed!(allocator<i8>));
        regex_check_one(
            t.live(),
            {
                *t_2.p() = string::with_s(c"r<<Def0:[0-9]+>>.*?<<Def0>>".as_ptr(), rt::zeroed!(allocator<i8>));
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"ty".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"20".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def1".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
            c"!p.IsSymbolDefined(\"Def0\")"
        );
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def1".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Undef".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Undef".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
            c"!p.IsSymbolDefined(\"Undef\")"
        );
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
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
        check!(
            !RegexParser::is_symbol_defined(
                p,
                &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0
            ),
            c"!p.IsSymbolDefined(\"Def0\")"
        );
    }
}

rt::forward!(TestRegexParserSingleLinesClosure as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_2 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_3 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_4 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_5 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_6 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_7 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_8 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_9 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_10 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_11 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserSingleLinesClosure_12 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);

pub unsafe fn test_regex_parser_multi_lines() {
    {
        rt::temp!(t, [string; 2]);
        rt::temp!(t_2, vector<string, allocator<string>>);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_4, vector<string, allocator<string>>);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        *t.p() = [
            string::with_s(c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>)),
            string::with_s(c" a b a b c a".as_ptr(), rt::zeroed!(allocator<i8>)),
        ];
        *t_2.p() =
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(t.live()),
            );
        regex_check(
            t_2.live(),
            {
                *t_3.p() = [
                    string::with_s(c"a b c".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"a b c".as_ptr(), rt::zeroed!(allocator<i8>)),
                ];
                *t_4.p() =
                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
                        string,
                    >::of(
                        t_3.live()
                    ));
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
        rt::temp!(t, [string; 2]);
        rt::temp!(t_2, vector<string, allocator<string>>);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_4, vector<string, allocator<string>>);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        *t.p() = [
            string::with_s(c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>)),
            string::with_s(c"r17 = r16".as_ptr(), rt::zeroed!(allocator<i8>)),
        ];
        *t_2.p() =
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(t.live()),
            );
        regex_check(
            t_2.live(),
            {
                *t_3.p() = [
                    string::with_s(c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"[0-9]+ = <<Def>>".as_ptr(), rt::zeroed!(allocator<i8>)),
                ];
                *t_4.p() =
                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
                        string,
                    >::of(
                        t_3.live()
                    ));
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
        rt::temp!(t, [string; 3]);
        rt::temp!(t_2, vector<string, allocator<string>>);
        rt::temp!(t_3, [string; 3]);
        rt::temp!(t_4, vector<string, allocator<string>>);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        *t.p() = [
            string::with_s(c"r16 = r15 + r13".as_ptr(), rt::zeroed!(allocator<i8>)),
            string::with_s(c"r17 = r16 + r14".as_ptr(), rt::zeroed!(allocator<i8>)),
            string::with_s(c"r19 = r14".as_ptr(), rt::zeroed!(allocator<i8>)),
        ];
        *t_2.p() =
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(t.live()),
            );
        regex_check(
            t_2.live(),
            {
                *t_3.p() = [
                    string::with_s(c"<<Def0:r[0-9]+>> = r[0-9]+".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(
                        c"<<Def1:r[0-9]+>> = <<Def0>> \\+ <<Def2:r[0-9]+>>".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    ),
                    string::with_s(c"<<Def3:r[0-9]+>> = <<Def2>>".as_ptr(), rt::zeroed!(allocator<i8>)),
                ];
                *t_4.p() =
                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
                        string,
                    >::of(
                        t_3.live()
                    ));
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
        rt::temp!(t, [string; 2]);
        rt::temp!(t_2, vector<string, allocator<string>>);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_4, vector<string, allocator<string>>);
        rt::temp!(t_5, function<*const __policy_storage, *const RegexParser>);
        *t.p() = [
            string::with_s(c"r16 = r15".as_ptr(), rt::zeroed!(allocator<i8>)),
            string::with_s(c"r17 = r19".as_ptr(), rt::zeroed!(allocator<i8>)),
        ];
        *t_2.p() =
            vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(
                initializer_list::<string>::of(t.live()),
            );
        regex_check(
            t_2.live(),
            {
                *t_3.p() = [
                    string::with_s(c"<<Def:r[0-9]+>> = r[0-9]+".as_ptr(), rt::zeroed!(allocator<i8>)),
                    string::with_s(c"[0-9]+ = <<Def>>".as_ptr(), rt::zeroed!(allocator<i8>)),
                ];
                *t_4.p() =
                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_2(initializer_list::<
                        string,
                    >::of(
                        t_3.live()
                    ));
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r16".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def0".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r16".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def1".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r17".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def2".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r14".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def3".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r19".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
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
        test_symbol_value(
            &rt::scoped(string::with_s(c"Def".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &rt::scoped(string::with_s(c"r16".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            p,
        );
    }
}

rt::forward!(TestRegexParserMultiLinesClosure as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserMultiLinesClosure_2 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
rt::forward!(TestRegexParserMultiLinesClosure_3 as CallWithArgs<*const RegexParser, ()>: call(this: *const Self, p: *const RegexParser) = Self::call);
