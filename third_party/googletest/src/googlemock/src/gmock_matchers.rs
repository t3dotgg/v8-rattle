// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/src/gmock-matchers.cc

use crate::imports::rand;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, string};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorUsizePairUsize, vector};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatchMatrix, UnorderedElementsAreMatcherImplBase, UnorderedMatcherRequire,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::{
    convert_identifier_name_to_words, join_as_key_value_tuple,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatchResultListener;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTestLog, GTestLogSeverity};
use crate::third_party::googletest::src::googletest::src::gtest::is_true;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn format_matcher_description(
    ret: Ptr<string>,
    negation: bool,
    matcher_name: Ptr<i8>,
    param_names: Ptr<vector<Ptr<i8>, allocator<Ptr<i8>>>>,
    param_values: Ptr<vector<string, allocator<string>>>,
) {
    rt::object!(string, result = convert_identifier_name_to_words(matcher_name));
    if !param_values.empty() {
        rt::object!(string, t = join_as_key_value_tuple(param_names, param_values));
        rt::object!(string, t_2 = add_str(c" ".p(), t));
        result.add_assign(t_2);
    }
    if negation {
        rt::object!(string, t = add_str_copy(c"not (".p(), result));
        add_string(ret, t, c")".p());
    } else {
        *ret.m() = string::new_copy(result);
    }
}

/// find_max_bipartite_matching and its helper class.
///
/// Uses the well-known Ford-Fulkerson max flow method to find a maximum
/// bipartite matching. Flow is considered to be from left to right.
/// There is an implicit source node that is connected to all of the left
/// nodes, and an implicit sink node that is connected to all of the
/// right nodes. All edges have unit capacity.
///
/// Neither the flow graph nor the residual flow graph are represented
/// explicitly. Instead, they are implied by the information in 'graph' and
/// a vector<int> called 'left_' whose elements are initialized to the
/// value UNUSED. This represents the initial state of the algorithm,
/// where the flow graph is empty, and the residual flow graph has the
/// following edges:
///   - An edge from source to each left node
///   - An edge from each right node to sink
///   - An edge from each left node to each right node, if the
///     corresponding edge exists in 'graph'.
///
/// When the try_augment() method adds a flow, it sets left[l] = r for some
/// nodes l and r. This induces the following changes:
///   - The edges (source, l), (l, r), and (r, sink) are added to the
///     flow graph.
///   - The same three edges are removed from the residual flow graph.
///   - The reverse edges (l, source), (r, l), and (sink, r) are added
///     to the residual flow graph, which is a directional graph
///     representing unused flow capacity.
///
/// When the method augments a flow (moving left[l] from some r1 to some
/// other r2), this can be thought of as "undoing" the above steps with
/// respect to r1 and "redoing" them with respect to r2.
///
/// It bears repeating that the flow graph and residual flow graph are
/// never represented explicitly, but can be derived by looking at the
/// information in 'graph' and in left.
///
/// As an optimization, there is a second vector<int> called right which
/// does not provide any new information. Instead, it enables more
/// efficient queries about edges entering or leaving the right-side nodes
/// of the flow or residual flow graphs. The following invariants are
/// maintained:
///
/// left[l] == UNUSED or right[left[l]] == l
/// right[r] == UNUSED or left[right[r]] == r
///
/// . [ source ]                                        .
/// .   |||                                             .
/// .   |||                                             .
/// .   ||\--> left[0]=1  ---\    right[0]=-1 ----\     .
/// .   ||                   |                    |     .
/// .   |\---> left[1]=-1    \--> right[1]=0  ---\|     .
/// .   |                                        ||     .
/// .   \----> left[2]=2  ------> right[2]=2  --\||     .
/// .                                           |||     .
/// .         elements           matchers       vvv     .
/// .                                         [ sink ]  .
///
/// See Also:
///   [1] Cormen, et al (2001). "Section 26.2: The Ford-Fulkerson method".
///       "Introduction to Algorithms (Second ed.)", pp. 651-664.
///   [2] "Ford-Fulkerson algorithm", Wikipedia,
///       'https://en.wikipedia.org/wiki/Ford%E2%80%93Fulkerson_algorithm'
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaxBipartiteMatchState {
    /// not owned
    pub graph: Ptr<MatchMatrix>,
    /// Each element of the left vector represents a left hand side node
    /// (i.e. an element) and each element of right is a right hand side
    /// node (i.e. a matcher). The values in the left vector indicate
    /// outflow from that node to a node on the right side. The values
    /// in the right indicate inflow, and specify which left node is
    /// feeding that right node, if any. For example, left[3] == 1 means
    /// there's a flow from element #3 to matcher #1. Such a flow would also
    /// be redundantly represented in the right vector as right[1] == 3.
    /// Elements of left and right are either UNUSED or mutually
    /// referent. Mutually referent means that left[right[i]] = i and
    /// right[left[i]] = i.
    pub left: vector<usize, allocator<usize>>,
    pub right: vector<usize, allocator<usize>>,
}

impl MaxBipartiteMatchState {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.right.destroy();
        self.left.destroy();
    }

    #[inline]
    pub unsafe fn new(graph: Ptr<MatchMatrix>) -> Self {
        let mut this = Self {
            graph,
            left: rt::room!(vector<usize, allocator<usize>>),
            right: rt::room!(vector<usize, allocator<usize>>),
        };
        this.left = vector::<usize, allocator<usize>>::with_n_and_value_2(this.graph.lhs_size(), UNUSED_STATIC.p());
        this.right = vector::<usize, allocator<usize>>::with_n_and_value_2(this.graph.rhs_size(), UNUSED_STATIC.p());
        this
    }

    /// Returns the edges of a maximal match, each in the form {left, right}.
    #[inline]
    pub unsafe fn compute(&self, ret: Ptr<VectorUsizePairUsize>) {
        // 'seen' is used for path finding { 0: unseen, 1: seen }.
        rt::scoped!(vector<i8, allocator<i8>>, seen = vector::<i8, allocator<i8>>::new());
        // Searches the residual flow graph for a path from each left node to
        // the sink in the residual flow graph, and if one is found, add flow
        // to the graph. It's okay to search through the left nodes once. The
        // edge from the implicit source node to each previously-visited left
        // node will have flow if that left node has any path to the sink
        // whatsoever. Subsequent augmentations can only add flow to the
        // network, and cannot take away that previous flow unit from the source.
        // Since the source-to-left edge can only carry one flow unit (or,
        // each element can be matched to only one matcher), there is no need
        // to visit the left nodes more than once looking for augmented paths.
        // The flow is known to be possible or impossible by looking at the
        // node once.
        let mut ilhs: usize = 0;
        while ilhs < self.graph.lhs_size() {
            // Reset the path-marking vector and try to find a path from
            // source to sink starting at the left[ilhs] node.
            if !is_true(*self.left.index_mut(ilhs) == Self::UNUSED) {
                rt::object!(
                    t = GTestLog::construct(
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googlemock/src/gmock-matchers.cc".p(),
                        150
                    )
                );
                print_str(
                    print_str(
                        print_str(t.get_stream(), c"Condition left_[ilhs] == kUnused failed. ".p()),
                        c"ilhs: ".p(),
                    )
                    .shl_usize(ilhs),
                    c", left_[ilhs]: ".p(),
                )
                .shl_usize(*self.left.index_mut(ilhs));
            }
            // 'seen' initialized to 'graph_->rhs_size()' copies of 0.
            seen.assign_usize(self.graph.rhs_size(), Ptr::to(&mut 0));
            self.try_augment(ilhs, seen.p());
            ilhs += 1;
        }
        *ret.m() = VectorUsizePairUsize::new();
        let _result = rt::guard(ret);
        let mut ilhs: usize = 0;
        while ilhs < self.left.size() {
            'next: {
                let irhs = *self.left.index_mut(ilhs);
                if irhs == Self::UNUSED {
                    break 'next;
                }
                ret.push_back_move(pair::with_u1(ilhs, irhs));
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_result);
    }

    pub const UNUSED: usize = usize::MAX;
}

pub static UNUSED_STATIC: rt::Const<usize> = rt::Const::new(MaxBipartiteMatchState::UNUSED);

impl MaxBipartiteMatchState {
    /// Perform a depth-first search from left node ilhs to the sink.  If a
    /// path is found, flow is added to the network by linking the left and
    /// right vector elements corresponding each segment of the path.
    /// Returns true if a path to sink was found, which means that a unit of
    /// flow was added to the network. The 'seen' vector elements correspond
    /// to right nodes and are marked to eliminate cycles from the search.
    ///
    /// Left nodes will only be explored at most once because they
    /// are accessible from at most one right node in the residual flow
    /// graph.
    ///
    /// Note that left[ilhs] is the only element of left that try_augment will
    /// potentially transition from UNUSED to another value. Any other
    /// left element holding UNUSED before try_augment will be holding it
    /// when try_augment returns.
    #[inline]
    pub unsafe fn try_augment(&self, ilhs: usize, seen: Ptr<vector<i8, allocator<i8>>>) -> bool {
        let mut irhs: usize = 0;
        while irhs < self.graph.rhs_size() {
            'next: {
                if *seen.index_mut(irhs) != 0 {
                    break 'next;
                }
                if !self.graph.has_edge(ilhs, irhs) {
                    break 'next;
                }
                // There's an available edge from ilhs to irhs.
                *seen.index_mut(irhs).m() = 1;
                // Next a search is performed to determine whether
                // this edge is a dead end or leads to the sink.
                //
                // right[irhs] == UNUSED means that there is residual flow from
                // right node irhs to the sink, so we can use that to finish this
                // flow path and return success.
                //
                // Otherwise there is residual flow to some ilhs. We push flow
                // along that path and call ourselves recursively to see if this
                // ultimately leads to sink.
                if *self.right.index_mut(irhs) == Self::UNUSED || self.try_augment(*self.right.index_mut(irhs), seen) {
                    // Add flow from left[ilhs] to right[irhs].
                    *self.left.index_mut(ilhs).m() = irhs;
                    *self.right.index_mut(irhs).m() = ilhs;
                    return true;
                }
            }
            irhs += 1;
        }
        false
    }
}

impl rt::Destroy for MaxBipartiteMatchState {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaxBipartiteMatchState) { MaxBipartiteMatchState::destroy(&*this) }
}

pub unsafe fn find_max_bipartite_matching(ret: Ptr<VectorUsizePairUsize>, g: Ptr<MatchMatrix>) {
    Ptr::to(&mut rt::scoped(MaxBipartiteMatchState::new(g)).0).compute(ret);
}

pub unsafe fn log_element_matcher_pair_vec(pairs: Ptr<VectorUsizePairUsize>, stream: Ptr<ostream>) {
    let os = stream;
    print_str(os, c"{".p());
    let mut sep = Ptr::new(rt::EMPTY.as_ptr());
    let it = pairs.begin();
    while !eq_wrap_iter(it, pairs.end()) {
        print_str(
            print_str(
                print_str(
                    print_str(print_str(print_str(os, sep), c"\n  (".p()), c"element #".p()).shl_usize(it.first),
                    c", ".p(),
                ),
                c"matcher #".p(),
            )
            .shl_usize(it.second),
            c")".p(),
        );
        sep = c",".p();
        it.inc();
    }
    print_str(os, c"\n}".p());
}

impl MatchMatrix {
    /// Treating the connectivity matrix as a (lhs_size()*rhs_size())-bit number,
    /// adds 1 to that number; returns false if incrementing the graph left it
    /// empty.
    pub unsafe fn next_graph(&self) -> bool {
        let mut ilhs: usize = 0;
        while ilhs < self.lhs_size() {
            let mut irhs: usize = 0;
            while irhs < self.rhs_size() {
                let b = self.matched.index_mut(self.space_index(ilhs, irhs));
                if *b == 0 {
                    *b.m() = 1;
                    return true;
                }
                *b.m() = 0;
                irhs += 1;
            }
            ilhs += 1;
        }
        false
    }

    pub unsafe fn randomize(&self) {
        let mut ilhs: usize = 0;
        while ilhs < self.lhs_size() {
            let mut irhs: usize = 0;
            while irhs < self.rhs_size() {
                let b = self.matched.index_mut(self.space_index(ilhs, irhs));
                *b.m() = (rand() & 1) as i8; // NOLINT
                irhs += 1;
            }
            ilhs += 1;
        }
    }

    pub unsafe fn debug_string(&self, ret: Ptr<string>) {
        rt::object!(ss = stringstream::construct());
        let mut sep = Ptr::new(rt::EMPTY.as_ptr());
        let mut i: usize = 0;
        while i < self.lhs_size() {
            print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), sep);
            let mut j: usize = 0;
            while j < self.rhs_size() {
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast::<ostream>().shl_bool(self.has_edge(i, j));
                j += 1;
            }
            sep = c";".p();
            i += 1;
        }
        ss.str(ret);
    }
}

impl UnorderedElementsAreMatcherImplBase {
    /// Describes this unordered_elements_are matcher.
    pub unsafe fn describe_to_impl(&self, os: Ptr<ostream>) {
        match self.match_flags() {
            UnorderedMatcherRequire::EXACT_MATCH => {
                if self.matcher_describers.empty() {
                    print_str(os, c"is empty".p());
                    return;
                }
                if self.matcher_describers.size() == 1 {
                    {
                        let a = print_str(os, c"has ".p());
                        rt::object!(Message, t = Self::elements(1));
                        print_str(print_message(a, t), c" and that element ".p());
                    }
                    (*self.matcher_describers.index(0)).describe_to(os);
                    return;
                }
                let a = print_str(os, c"has ".p());
                rt::object!(Message, t = Self::elements(self.matcher_describers.size()));
                print_str(print_message(a, t), c" and there exists some permutation of elements such that:\n".p());
            }
            UnorderedMatcherRequire::SUPERSET => {
                print_str(os, c"a surjection from elements to requirements exists such that:\n".p());
            }
            UnorderedMatcherRequire::SUBSET => {
                print_str(os, c"an injection from elements to requirements exists such that:\n".p());
            }
            _ => {}
        }
        let mut sep = Ptr::new(rt::EMPTY.as_ptr());
        let mut i: usize = 0;
        while i != self.matcher_describers.size() {
            print_str(os, sep);
            if self.match_flags() == UnorderedMatcherRequire::EXACT_MATCH {
                print_str(print_str(os, c" - element #".p()).shl_usize(i), c" ".p());
            } else {
                print_str(os, c" - an element ".p());
            }
            (*self.matcher_describers.index(i)).describe_to(os);
            if self.match_flags() == UnorderedMatcherRequire::EXACT_MATCH {
                sep = c", and\n".p();
            } else {
                sep = c"\n".p();
            }
            i = i.wrapping_add(1);
        }
    }

    /// Describes the negation of this unordered_elements_are matcher.
    pub unsafe fn describe_negation_to_impl(&self, os: Ptr<ostream>) {
        match self.match_flags() {
            UnorderedMatcherRequire::EXACT_MATCH => {
                if self.matcher_describers.empty() {
                    print_str(os, c"isn't empty".p());
                    return;
                }
                if self.matcher_describers.size() == 1 {
                    {
                        let a = print_str(os, c"doesn't have ".p());
                        rt::object!(Message, t = Self::elements(1));
                        let a_2 = print_str(print_message(a, t), c", or has ".p());
                        rt::object!(Message, t_2 = Self::elements(1));
                        print_str(print_message(a_2, t_2), c" that ".p());
                    }
                    (*self.matcher_describers.index(0)).dyn_describe_negation_to(os);
                    return;
                }
                let a = print_str(os, c"doesn't have ".p());
                rt::object!(Message, t = Self::elements(self.matcher_describers.size()));
                print_str(print_message(a, t), c", or there exists no permutation of elements such that:\n".p());
            }
            UnorderedMatcherRequire::SUPERSET => {
                print_str(os, c"no surjection from elements to requirements exists such that:\n".p());
            }
            UnorderedMatcherRequire::SUBSET => {
                print_str(os, c"no injection from elements to requirements exists such that:\n".p());
            }
            _ => {}
        }
        let mut sep = Ptr::new(rt::EMPTY.as_ptr());
        let mut i: usize = 0;
        while i != self.matcher_describers.size() {
            print_str(os, sep);
            if self.match_flags() == UnorderedMatcherRequire::EXACT_MATCH {
                print_str(print_str(os, c" - element #".p()).shl_usize(i), c" ".p());
            } else {
                print_str(os, c" - an element ".p());
            }
            (*self.matcher_describers.index(i)).describe_to(os);
            if self.match_flags() == UnorderedMatcherRequire::EXACT_MATCH {
                sep = c", and\n".p();
            } else {
                sep = c"\n".p();
            }
            i = i.wrapping_add(1);
        }
    }

    /// Checks that all matchers match at least one element, and that all
    /// elements match at least one matcher. This enables faster matching
    /// and better error reporting.
    /// Returns false, writing an explanation to 'listener', if and only
    /// if the success criteria are not met.
    pub unsafe fn verify_match_matrix(
        &self,
        element_printouts: Ptr<vector<string, allocator<string>>>,
        matrix: Ptr<MatchMatrix>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        if matrix.lhs_size() == 0 && matrix.rhs_size() == 0 {
            return true;
        }
        let is_exact_match_with_size_discrepency =
            self.match_flags() == UnorderedMatcherRequire::EXACT_MATCH && matrix.lhs_size() != matrix.rhs_size();
        if is_exact_match_with_size_discrepency {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container. Otherwise we just need to show
            // how many elements there actually are.
            if matrix.lhs_size() != 0 && listener.is_interested() {
                rt::temp!(t, Message);
                listener
                    .shl_i8::<11>(Ptr::new(rt::literal(b"which has \0")))
                    .shl_2::<Message>({
                        Self::elements(t.p(), matrix.lhs_size());
                        t.live()
                    })
                    .shl_i8::<2>(Ptr::new(rt::literal(b"\n\0")));
            }
        }
        let mut result = !is_exact_match_with_size_discrepency;
        rt::scoped!(vector<i8, allocator<i8>>, element_matched = vector::<i8, allocator<i8>>::with_n_and_value_2(matrix.lhs_size(), Ptr::to(&mut 0)));
        rt::scoped!(vector<i8, allocator<i8>>, matcher_matched = vector::<i8, allocator<i8>>::with_n_and_value_2(matrix.rhs_size(), Ptr::to(&mut 0)));
        let mut ilhs: usize = 0;
        while ilhs < matrix.lhs_size() {
            let mut irhs: usize = 0;
            while irhs < matrix.rhs_size() {
                let matched = matrix.has_edge(ilhs, irhs) as i8;
                *element_matched.index_mut(ilhs).m() |= matched;
                *matcher_matched.index_mut(irhs).m() |= matched;
                irhs += 1;
            }
            ilhs += 1;
        }
        if (self.match_flags() & UnorderedMatcherRequire::SUPERSET) as i32 != 0 {
            let mut sep = c"where the following matchers don't match any elements:\n".p();
            let mut mi: usize = 0;
            while mi < matcher_matched.size() {
                'next: {
                    if *matcher_matched.index_mut(mi) != 0 {
                        break 'next;
                    }
                    result = false;
                    if listener.is_interested() {
                        listener
                            .shl_3(sep.p())
                            .shl_i8::<10>(Ptr::new(rt::literal(b"matcher #\0")))
                            .shl(mi.p())
                            .shl_i8::<3>(Ptr::new(rt::literal(b": \0")));
                        (*self.matcher_describers.index(mi)).describe_to(listener.stream());
                        sep = c",\n".p();
                    }
                }
                mi = mi.wrapping_add(1);
            }
        }
        if (self.match_flags() & UnorderedMatcherRequire::SUBSET) as i32 != 0 {
            let mut sep = c"where the following elements don't match any matchers:\n".p();
            let mut outer_sep = Ptr::new(rt::EMPTY.as_ptr());
            if !result {
                outer_sep = c"\nand ".p();
            }
            let mut ei: usize = 0;
            while ei < element_matched.size() {
                'next: {
                    if *element_matched.index_mut(ei) != 0 {
                        break 'next;
                    }
                    result = false;
                    if listener.is_interested() {
                        listener
                            .shl_3(outer_sep.p())
                            .shl_3(sep.p())
                            .shl_i8::<10>(Ptr::new(rt::literal(b"element #\0")))
                            .shl(ei.p())
                            .shl_i8::<3>(Ptr::new(rt::literal(b": \0")))
                            .shl_string(element_printouts.index(ei));
                        sep = c",\n".p();
                        outer_sep = Ptr::new(rt::EMPTY.as_ptr());
                    }
                }
                ei = ei.wrapping_add(1);
            }
        }
        result
    }

    pub unsafe fn find_pairing(&self, matrix: Ptr<MatchMatrix>, listener: Ptr<MatchResultListener>) -> bool {
        rt::object!(VectorUsizePairUsize, matches = find_max_bipartite_matching(matrix));
        let max_flow = matches.size();
        if (self.match_flags() & UnorderedMatcherRequire::SUPERSET) as i32 != 0 && max_flow < matrix.rhs_size() {
            if listener.is_interested() {
                listener
                    .shl_i8::<89>(Ptr::new(rt::literal(
                        b"where no permutation of the elements can satisfy all matchers, and the closest match is \0",
                    )))
                    .shl(max_flow.p())
                    .shl_i8::<5>(Ptr::new(rt::literal(b" of \0")))
                    .shl(Ptr::to(&mut matrix.rhs_size()))
                    .shl_i8::<30>(Ptr::new(rt::literal(b" matchers with the pairings:\n\0")));
                log_element_matcher_pair_vec(matches, listener.stream());
            }
            return false;
        }
        if (self.match_flags() & UnorderedMatcherRequire::SUBSET) as i32 != 0 && max_flow < matrix.lhs_size() {
            if listener.is_interested() {
                listener
                    .shl_i8::<65>(Ptr::new(rt::literal(
                        b"where not all elements can be matched, and the closest match is \0",
                    )))
                    .shl(max_flow.p())
                    .shl_i8::<5>(Ptr::new(rt::literal(b" of \0")))
                    .shl(Ptr::to(&mut matrix.rhs_size()))
                    .shl_i8::<30>(Ptr::new(rt::literal(b" matchers with the pairings:\n\0")));
                log_element_matcher_pair_vec(matches, listener.stream());
            }
            return false;
        }
        if matches.size() > 1 {
            if listener.is_interested() {
                let mut sep = c"where:\n".p();
                let mut mi: usize = 0;
                while mi < matches.size() {
                    listener
                        .shl_3(sep.p())
                        .shl_i8::<13>(Ptr::new(rt::literal(b" - element #\0")))
                        .shl(matches.index_mut(mi).first.p())
                        .shl_i8::<25>(Ptr::new(rt::literal(b" is matched by matcher #\0")))
                        .shl(matches.index_mut(mi).second.p());
                    sep = c",\n".p();
                    mi += 1;
                }
            }
        }
        true
    }
}
