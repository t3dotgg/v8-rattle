// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-disasm-regex-helper.cc, test/cctest/test-disasm-regex-helper.h

use crate::copies::lib::istream::{getline, istream};
use crate::imports::cout;
use crate::include::v8_function::Function;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::find_if_2;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::initializer_list::initializer_list;
use crate::lib::ios::{ios, ios_base};
use crate::lib::iterator::{end_mut, eq_wrap_iter};
use crate::lib::map::{MapSymbolInfo, eq_tree_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, regex, smatch};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq, string};
use crate::lib::tree::TreeNodeSymbolInfo;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::small_vector::NewWithObject;
use crate::src::codegen::code_reference::CodeReference;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::copies::lib::sstream::istringstream;
use crate::src::diagnostics::disassembler::Disassembler;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::cctest::cctest::{CcTest, v8_str};
use crate::test_::cctest::copies::lib::iterator::end;
use crate::test_::cctest::copies::lib::regex::regex_search;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) {
        self.map.destroy();
        self.symbol_ref_regex.destroy();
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
    pub unsafe fn new(matched_value: Ptr<string>) -> Self { Self { matched_value: string::new_copy(matched_value) } }

    /// Returns an actual matched value for the symbol.
    #[inline]
    pub unsafe fn matched_value(&self) -> Ptr<string> { self.matched_value.p() }
}

impl rt::Destroy for SymbolInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolInfo) { SymbolInfo::destroy(&*this) }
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
    pub unsafe fn new(is_def: bool, symbol_name: Ptr<string>) -> Self {
        Self { is_def, symbol_name: string::new_copy(symbol_name) }
    }

    #[inline]
    pub unsafe fn is_def(&self) -> bool { self.is_def }

    #[inline]
    pub unsafe fn symbol_name(&self) -> Ptr<string> { self.symbol_name.p() }
}

impl rt::Destroy for SymbolVectorElem {
    #[inline(always)]
    unsafe fn destroy(this: *mut SymbolVectorElem) { SymbolVectorElem::destroy(&*this) }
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
    pub unsafe fn construct(&self) {
        self.symbol_ref_regex.construct_with_c_str(c"<<([a-zA-Z_][a-zA-Z0-9_]*)(?::(.*?))?>>".p(), ECMA_SCRIPT);
        self.map.construct();
    }
}

impl SymbolInfo {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { matched_value: string::new_move(other.matched_value.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.matched_value.destroy(); }
}

impl SymbolVectorElem {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { is_def: other.is_def, symbol_name: string::new_copy(other.symbol_name.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { is_def: other.is_def, symbol_name: string::new_move(other.symbol_name.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.symbol_name.destroy(); }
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
    pub unsafe fn process_pattern(&self, line: Ptr<string>, pattern: Ptr<string>) -> RegexParserStatus {
        // Processed pattern which is going to be used for std::regex_search; symbol
        // references are replaced accordingly to the reference type - def or use.
        rt::scoped!(string, final_pattern = string::new());
        // A vector of records for symbols references in the pattern. The format is
        // {is_definition, symbol_name}.
        rt::scoped!(vector<SymbolVectorElem, allocator<SymbolVectorElem>>, symbols_refs = vector::<SymbolVectorElem, allocator<SymbolVectorElem>>::new());
        let mut status = self.parse_symbols_in_pattern(pattern, final_pattern.p(), symbols_refs.p());
        if !matches!(status, RegexParserStatus::Success) {
            return status;
        }
        rt::scoped!(smatch, match_ = smatch::new());
        if {
            rt::object!(t = regex::construct_with_string(final_pattern.p(), ECMA_SCRIPT));
            !regex_search(line, match_.p(), t, MATCH_DEFAULT)
        } {
            return RegexParserStatus::NotMatched;
        }
        // This checks that no backreference groups were used in the pattern except
        // for those added by parse_symbols_in_pattern.
        if symbols_refs.size() != match_.size().wrapping_sub(1) {
            return RegexParserStatus::WrongPattern;
        }
        status = self.check_symbols_matched_values(symbols_refs.p(), match_.p());
        if !matches!(status, RegexParserStatus::Success) {
            return status;
        }
        self.commit_symbols_definitions(symbols_refs.p(), match_.p());
        RegexParserStatus::Success
    }

    /// Returns whether a symbol is defined in the symbol name.
    #[inline]
    pub unsafe fn is_symbol_defined(&self, symbol_name: Ptr<string>) -> bool {
        let symbol_map_iter = self.map.find(symbol_name);
        ne_tree_const_iterator(symbol_map_iter, end(self.map.p()))
    }

    /// Returns the matched value for a symbol.
    #[inline]
    pub unsafe fn get_symbol_matched_value(&self, ret: Ptr<string>, symbol_name: Ptr<string>) {
        rt::dcheck!(self.is_symbol_defined(symbol_name));
        *ret.m() = string::new_copy(self.map.find(symbol_name).arrow().second.matched_value());
    }

    /// Prints the symbol table.
    #[inline]
    pub unsafe fn print_symbols(&self, os: Ptr<ostream>) {
        print_str(os, c"Printing symbol table...".p()).shl(Some(endl_plain));
        let begin = self.map.begin();
        let end = self.map.end();
        while ne_tree_const_iterator(begin, end) {
            let t = begin.deref();
            let sym_name = t.first.p();
            let sym_info = t.second.p();
            print_str(
                print_string(
                    print_str(print_string(print_str(os, c"<<".p()), sym_name), c">>: \"".p()),
                    sym_info.matched_value(),
                ),
                c"\"".p(),
            )
            .shl(Some(endl_plain));
            begin.inc();
        }
    }

    /// Processes a symbol reference: for definitions it adds the symbol regex, for
    /// uses it adds actual literal from a previously matched definition. Also
    /// fills the symbol references vector.
    #[inline]
    pub unsafe fn process_symbol(
        &self,
        match_: Ptr<smatch>,
        symbols_refs: Ptr<vector<SymbolVectorElem, allocator<SymbolVectorElem>>>,
        new_pattern: Ptr<string>,
    ) -> RegexParserStatus {
        let is_def = match_.index(SymbolMatchIndex::DefRegex as usize).length() != 0;
        rt::object!(string, mut symbol_name = match_.index(SymbolMatchIndex::Name as usize).to_string_type());
        if is_def {
            // Make sure the symbol isn't already defined.
            let symbol_iter = find_if_2(
                symbols_refs.begin_mut(),
                symbols_refs.end_mut(),
                Ptr::to(&mut rt::scoped(ProcessSymbolClosure { symbol_name: string::new_copy(symbol_name.p()) }).0),
            );
            if !eq_wrap_iter(symbol_iter, end_mut(symbols_refs)) {
                return RegexParserStatus::Redefinition;
            }
            symbols_refs.emplace_back_with_2_args_4::<bool, string>(Ptr::to(&mut true), symbol_name.p());
            new_pattern.append_i8(c"(".p());
            {
                rt::object!(string, t = match_.index(SymbolMatchIndex::DefRegex as usize).to_string_type());
                new_pattern.append(t);
            }
            new_pattern.append_i8(c")".p());
        } else {
            let symbol_map_iter = self.map.find(symbol_name.p());
            if eq_tree_const_iterator(symbol_map_iter, end(self.map.p())) {
                return RegexParserStatus::DefNotFound;
            }
            let sym_info = symbol_map_iter.arrow().second.p();
            new_pattern.append_i8(c"(".p());
            new_pattern.append(sym_info.matched_value());
            new_pattern.append_i8(c")".p());
            symbols_refs.emplace_back_with_2_args_4::<bool, string>(Ptr::to(&mut false), symbol_name.p());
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
    pub unsafe fn call(&self, ref_: Ptr<SymbolVectorElem>) -> bool { eq(ref_.symbol_name(), self.symbol_name.p()) }

    #[inline]
    pub unsafe fn destroy(&self) { self.symbol_name.destroy(); }
}

impl rt::Destroy for ProcessSymbolClosure {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProcessSymbolClosure) { ProcessSymbolClosure::destroy(&*this) }
}

impl RegexParser {
    /// Parses the input pattern regex, processes symbols defs and uses inside
    /// it, fills a raw pattern used for std::regex_search.
    #[inline]
    pub unsafe fn parse_symbols_in_pattern(
        &self,
        pattern: Ptr<string>,
        raw_pattern: Ptr<string>,
        symbols_refs: Ptr<vector<SymbolVectorElem, allocator<SymbolVectorElem>>>,
    ) -> RegexParserStatus {
        let mut low = pattern.cbegin();
        let high = pattern.cend();
        rt::scoped!(smatch, match_ = smatch::new());
        while !eq_wrap_iter(low, high) {
            // Search for a symbol reference.
            if !crate::lib::regex::regex_search(low, high, match_.p(), self.symbol_ref_regex.p(), MATCH_DEFAULT) {
                raw_pattern.append_with_last_str_wrap_iter(low, high);
                break;
            }
            if match_.size() != SymbolMatchIndex::Size as usize {
                return RegexParserStatus::WrongPattern;
            }
            {
                rt::object!(string, t = match_.prefix().to_string_type());
                raw_pattern.append(t);
            }
            let status = self.process_symbol(match_.p(), symbols_refs, raw_pattern);
            if !matches!(status, RegexParserStatus::Success) {
                return status;
            }
            low = match_.index(SymbolMatchIndex::FullSubmatch as usize).second;
        }
        RegexParserStatus::Success
    }

    /// Checks that there are no symbol redefinitions and the symbols uses matched
    /// literal values are equal to corresponding matched definitions.
    #[inline]
    pub unsafe fn check_symbols_matched_values(
        &self,
        symbols_refs: Ptr<vector<SymbolVectorElem, allocator<SymbolVectorElem>>>,
        match_: Ptr<smatch>,
    ) -> RegexParserStatus {
        // There is a one-to-one correspondence between matched subexpressions and
        // symbols refences in the vector (by construction).
        let mut vec_pos: usize = 0;
        let size = symbols_refs.size();
        while vec_pos < size {
            {
                rt::scoped!(SymbolVectorElem, elem = SymbolVectorElem::new_copy(symbols_refs.index(vec_pos)));
                let map_iter = self.map.find(elem.symbol_name());
                if elem.is_def() {
                    if ne_tree_const_iterator(map_iter, end(self.map.p())) {
                        return RegexParserStatus::Redefinition;
                    }
                } else {
                    // DCHECK(map_iter != std::end(map));
                    // We replaced use with matched definition value literal.
                    // DCHECK_EQ(map_iter->second.matched_value().compare(match[vec_pos + 1]), 0);
                }
            }
            vec_pos += 1;
        }
        RegexParserStatus::Success
    }

    /// Commits symbols definitions and their matched values to the symbol table.
    #[inline]
    pub unsafe fn commit_symbols_definitions(
        &self,
        groups_vector: Ptr<vector<SymbolVectorElem, allocator<SymbolVectorElem>>>,
        match_: Ptr<smatch>,
    ) {
        let mut vec_pos: usize = 0;
        let size = groups_vector.size();
        while vec_pos < size {
            {
                let match_pos = vec_pos + 1;
                rt::scoped!(SymbolVectorElem, elem = SymbolVectorElem::new_copy(groups_vector.index(vec_pos)));
                if elem.is_def() {
                    {
                        let a = elem.symbol_name();
                        rt::object!(string, t = match_.index(match_pos).to_string_type());
                        rt::scoped!(SymbolInfo, t_2 = SymbolInfo::new(t));
                        self.map
                            .emplace::<Ptr<string>, SymbolInfo, _, TreeNodeSymbolInfo, allocator<TreeNodeSymbolInfo>>(
                                a,
                                t_2.p(),
                            );
                    }
                    // Silence warning about unused variable.
                    // DCHECK(emplace_res.second == true);
                }
            }
            vec_pos += 1;
        }
    }
}

impl rt::Destroy for RegexParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexParser) { RegexParser::destroy(&*this) }
}

rt::forward!(SymbolInfo as NewWithZone<Ptr<SymbolInfo>, false, (), (), (), false>: new(other: Ptr<SymbolInfo>) -> Self = Self::new_move);
rt::forward!(SymbolVectorElem as NewWithZone<Ptr<SymbolVectorElem>, false, (), (), (), false>: new(other: Ptr<SymbolVectorElem>) -> Self = Self::new_move);
rt::forward!(SymbolVectorElem as NewWithObject<bool, Ptr<string>>: new(is_def: bool, symbol_name: Ptr<string>) -> Self = Self::new);

pub unsafe fn disassemble_function(ret: Ptr<string>, function: Ptr<i8>) {
    let context = CcTest::isolate().get_current_context();
    let f = cast::<JSFunction, JSReceiver, _, DirectHandle<JSFunction>>(Utils::open_direct_handle_function(
        Local::<Function>::cast(
            Ptr::to(&mut CcTest::global().get(context, Local::from_local(v8_str(function)))).to_local_checked(),
        )
        .deref(),
    ));
    let isolate = CcTest::i_isolate();
    let code = Handle_2::with_object(f.code(IsolateForSandbox::from_isolate(isolate)), isolate);
    let begin = code.instruction_start();
    let end = code.instruction_end();
    rt::object!(os = ostringstream::construct());
    Disassembler::decode(
        isolate,
        os.cast(),
        Ptr::new(begin as *mut u8),
        Ptr::new(end as *mut u8),
        CodeReference::with_code(code),
        NULL_ADDRESS,
        0,
    );
    os.str(ret);
}

pub unsafe fn check_disassembly_regex_patterns(
    function_name: Ptr<i8>,
    patterns_array: Ptr<vector<string, allocator<string>>>,
) -> bool {
    rt::local!(reader, istringstream);
    {
        rt::object!(string, t = disassemble_function(function_name));
        reader.construct(t, ios_base::IN);
    }
    let _reader = rt::guard(reader);
    let size = patterns_array.size();
    rt::dcheck!(size > 0);
    let _match_ = rt::scoped(smatch::new());
    rt::scoped!(string, line = string::new());
    rt::object!(parser = RegexParser::construct());
    let first_pattern = patterns_array.index(0);
    while rt::virtual_base::<istream, ios>(getline(reader.cast(), line.p()), -3).to_bool() {
        let mut status = parser.process_pattern(line.p(), first_pattern);
        if matches!(status, RegexParserStatus::Success) {
            rt::check!(
                !rt::virtual_base::<istream, ios>(getline(reader.cast(), line.p()), -3).not(),
                v8_fatal,
                c"std::getline(reader, line)"
            );
            for i in 1..size {
                let pattern = patterns_array.index(i);
                status = parser.process_pattern(line.p(), pattern);
                if !matches!(status, RegexParserStatus::Success) {
                    print_str(print_string(print_str(cout.p(), c"Pattern \"".p()), pattern), c"\" not found".p())
                        .shl(Some(endl_plain));
                    print_str(print_string(print_str(cout.p(), c"Line: \"".p()), line.p()), c"\":".p())
                        .shl(Some(endl_plain));
                    parser.print_symbols(cout.p());
                    return false;
                }
                rt::check!(
                    !rt::virtual_base::<istream, ios>(getline(reader.cast(), line.p()), -3).not(),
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
    inputs: Ptr<vector<string, allocator<string>>>,
    patterns: Ptr<vector<string, allocator<string>>>,
    expected_status: RegexParserStatus,
    func: Ptr<function<*const __policy_storage, *const RegexParser>>,
) {
    let size = patterns.size();
    check_eq!(size, inputs.size(), c"size == inputs.size()");
    rt::object!(parser = RegexParser::construct());
    let mut status = RegexParserStatus::Success;
    let mut i: usize = 0;
    while i < size.wrapping_sub(1) {
        let line = inputs.index(i);
        let pattern = patterns.index(i);
        status = parser.process_pattern(line, pattern);
        let _cmp = matches!(status, RegexParserStatus::Success);
        rt::check!(_cmp, v8_fatal, c"status == RegexParser::Status::kSuccess");
        i += 1;
    }
    let line = inputs.index(i);
    let pattern = patterns.index(i);
    status = parser.process_pattern(line, pattern);
    if status != expected_status {
        parser.print_symbols(cout.p());
    }
    check_eq!(status, expected_status, c"status == expected_status");
    func.call(parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

/// Check a line against a pattern.
pub unsafe fn regex_check_one(
    line: Ptr<string>,
    pattern: Ptr<string>,
    expected_status: RegexParserStatus,
    func: Ptr<function<*const __policy_storage, *const RegexParser>>,
) {
    rt::object!(parser = RegexParser::construct());
    let status = parser.process_pattern(line, pattern);
    check_eq!(status, expected_status, c"status == expected_status");
    func.call(parser);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure {
    pub _empty: u8,
}

pub unsafe fn test_symbol_value(sym_name: Ptr<string>, value: Ptr<string>, p: Ptr<RegexParser>) {
    check!(p.is_symbol_defined(sym_name), c"p.IsSymbolDefined(sym_name)");
    let _cmp: bool = {
        rt::temp!(t, string);
        p.get_symbol_matched_value(t.p(), sym_name);
        t.live().compare(value) == 0
    };
    rt::check!(_cmp, v8_fatal, c"p.GetSymbolMatchedValue(sym_name).compare(value) == 0");
}

/// clang-format off
pub unsafe fn test_regex_parser_single_lines() {
    //
    // Simple one-liners for found/not found.
    //
    {
        rt::scoped!(string, t = string::with_value(c" a b a b c a".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"a b c".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::Success, t_3);
    }
    {
        rt::scoped!(string, t = string::with_value(c" a b a bc a".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"a b c".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::NotMatched, t_3);
    }
    {
        rt::scoped!(string, t = string::with_value(c"aaabbaaa".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"ab.*?a".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::Success, t_3);
    }
    {
        rt::scoped!(string, t = string::with_value(c"aaabbaa".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"^(?:aa+|b)+$".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::Success, t_3);
    }
    {
        rt::scoped!(string, t = string::with_value(c"aaabba".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"^(?:aa+|b)+$".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::NotMatched, t_3);
    }
    {
        rt::scoped!(string, t = string::with_value(c"(aaa)".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"\\(a+\\)".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::Success, t_3);
    }
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 qwerty".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def:[0-9]+>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 qwerty".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def:[a-z]+>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"ty".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    // Backreference/submatch groups are forbidden.
    {
        rt::scoped!(string, t = string::with_value(c"aaabba".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"((aa+)|b)+?".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::WrongPattern, t_3);
    }
    // Using passive groups.
    {
        rt::scoped!(string, t = string::with_value(c"aaabba".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, t_2 = string::with_value(c"(?:(?:aa+)|b)+?".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_3 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure>(Closure { _empty: 0 })
        );
        regex_check_one(t.p(), t_2.p(), RegexParserStatus::Success, t_3);
    }
    //
    // Symbol definitions.
    //
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r20".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def:19>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r20".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def:[0-9]+>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r20".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(
            &mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".p(), rt::zeroed!(allocator<i8>)))
                .0,
        ),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def1".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"20".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r20".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>>.*?r[0-9]".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    // Checks that definitions are not committed unless the pattern is matched.
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(
            &mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>>.*?r<<Def1:[0-9]+>>".p(), rt::zeroed!(allocator<i8>)))
                .0,
        ),
        RegexParserStatus::NotMatched,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def0\")"
                );
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def1".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def1\")"
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r19 r1".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(
            &mut rt::scoped(string::with_value(
                c"r<<Def0:[0-9]+>>.*?r<<Def0:[0-9]+>> r<<Def1:[0-9]+>>".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ),
        RegexParserStatus::Redefinition,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def0\")"
                );
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def1".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def1\")"
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r1".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>> (r1)".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::WrongPattern,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def0\")"
                );
            }))
            .0,
        ),
    );
    //
    // Undefined symbol references.
    //
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r1".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r[0-9].*?r<<Undef>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::DefNotFound,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Undef".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Undef\")"
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r1".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>>.*?<<Undef>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::DefNotFound,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Undef".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Undef\")"
                );
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def0\")"
                );
            }))
            .0,
        ),
    );
    regex_check_one(
        Ptr::to(&mut rt::scoped(string::with_value(c"r19 r19".p(), rt::zeroed!(allocator<i8>))).0),
        Ptr::to(&mut rt::scoped(string::with_value(c"r<<Def0:[0-9]+>>.*?<<Def0>>".p(), rt::zeroed!(allocator<i8>))).0),
        RegexParserStatus::DefNotFound,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                check!(
                    !p.is_symbol_defined(Ptr::to(
                        &mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0
                    )),
                    c"!p.IsSymbolDefined(\"Def0\")"
                );
            }))
            .0,
        ),
    );
}

pub static REGISTER_TEST_REGEX_PARSER_SINGLE_LINES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regex_parser_single_lines() {
    REGISTER_TEST_REGEX_PARSER_SINGLE_LINES.p().construct(
        Some(test_regex_parser_single_lines),
        c"../../test/cctest/test-disasm-regex-helper.cc".p(),
        c"RegexParserSingleLines".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEX_PARSER_SINGLE_LINES.p());
}

pub unsafe fn test_regex_parser_multi_lines() {
    {
        rt::scoped!(
            [string; 2],
            t = [
                string::with_value(c" a b a b c a".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c" a b a b c a".p(), rt::zeroed!(allocator<i8>))
            ]
        );
        rt::scoped!(vector<string, allocator<string>>, t_2 = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.p().raw())));
        rt::scoped!(
            [string; 2],
            t_3 = [
                string::with_value(c"a b c".p(), rt::zeroed!(allocator<i8>)),
                string::with_value(c"a b c".p(), rt::zeroed!(allocator<i8>))
            ]
        );
        rt::scoped!(vector<string, allocator<string>>, t_4 = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t_3.p().raw())));
        rt::object!(
            function<*const __policy_storage, *const RegexParser>,
            t_5 = function::<*const __policy_storage, *const RegexParser>::construct::<Closure_2>(Closure_2 {
                _empty: 0
            })
        );
        regex_check(t_2.p(), t_4.p(), RegexParserStatus::Success, t_5);
    }
    regex_check(
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"r16 = r15".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"r17 = r16".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"<<Def:r[0-9]+>> = r[0-9]+".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"[0-9]+ = <<Def>>".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r16".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    regex_check(
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"r16 = r15 + r13".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"r17 = r16 + r14".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"r19 = r14".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"<<Def0:r[0-9]+>> = r[0-9]+".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(
                        c"<<Def1:r[0-9]+>> = <<Def0>> \\+ <<Def2:r[0-9]+>>".p(),
                        rt::zeroed!(allocator<i8>),
                    ),
                    string::with_value(c"<<Def3:r[0-9]+>> = <<Def2>>".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        RegexParserStatus::Success,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def0".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r16".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def1".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r17".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def2".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r14".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def3".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r19".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
    // Constraint is not met for Def (r19 != r16).
    regex_check(
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"r16 = r15".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"r17 = r19".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                &rt::scoped([
                    string::with_value(c"<<Def:r[0-9]+>> = r[0-9]+".p(), rt::zeroed!(allocator<i8>)),
                    string::with_value(c"[0-9]+ = <<Def>>".p(), rt::zeroed!(allocator<i8>)),
                ])
                .0,
            )))
            .0,
        ),
        RegexParserStatus::NotMatched,
        Ptr::to(
            &mut rt::scoped::<function<*const __policy_storage, *const RegexParser>>(rt::function!(|p: Ptr<
                RegexParser,
            >| {
                test_symbol_value(
                    Ptr::to(&mut rt::scoped(string::with_value(c"Def".p(), rt::zeroed!(allocator<i8>))).0),
                    Ptr::to(&mut rt::scoped(string::with_value(c"r16".p(), rt::zeroed!(allocator<i8>))).0),
                    p,
                );
            }))
            .0,
        ),
    );
}

pub static REGISTER_TEST_REGEX_PARSER_MULTI_LINES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regex_parser_multi_lines() {
    REGISTER_TEST_REGEX_PARSER_MULTI_LINES.p().construct(
        Some(test_regex_parser_multi_lines),
        c"../../test/cctest/test-disasm-regex-helper.cc".p(),
        c"RegexParserMultiLines".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGEX_PARSER_MULTI_LINES.p());
}
